//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_ranges`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecb54ebbf5f83ea4(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: i64;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v135: u32;
	v3 = k;
	v14 = 0i64;
	v20 = fla((cx.fp as u64).wrapping_add(3584), 280);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 280), l64(a2), &v3, 280);
	(v23, v24, v25, v26) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v38 = add64(v20, splat64(12u64 as u64));
				v40 = mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v41 = add64(v38, v40);
				v42 = lda_u32(v41, v23);
				v44 = cge_r(v24, v42);
				v45 = and_r(v23, v44);
				v46 = any(&v45);
				if v46 {
					v49 = lda_u32(v41, v45);
					v52 = lda_u32(add64(add64(v20, splat64(24u64 as u64)), v40), v45);
					v55 = bsl_r(v45, add_r(v26, mul_r(v49, v52)), v26);
					v56 = lda_u32(v41, v45);
					v58 = bsl_r(v45, sub_r(v24, v56), v24);
					v60 = bsl_r(v45, add_r(v25, splat(1u32 as u32)), v25);
					(v23, v24, v25, v26) = (v45, v58, v60, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v29 = add64(v20, splat64(24u64 as u64));
		v31 = mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v32 = add64(v29, v31);
		v33 = lda_u32(v32, v3);
		v35 = add_r(v26, mul_r(v24, v33));
		v36 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v63, v64, v65, v66, v67, v68) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v36 as u64), splat64(v14 as u64));
		'l7: loop {
			'b12: {
				v69 = any(&v63);
				if v69 {
					v96 = lda_u32(v32, v63);
					v98 = clt_r(splat(v64 as u32), v96);
					v99 = and_r(v63, v98);
					v100 = any(&v99);
					if v100 {
						v103 = lda_u64(a1, v99);
						v104 = add64(a1, splat64(16u64 as u64));
						v105 = lda_u32(v104, v99);
						v107 = mul_r(splat(16u32 as u32), add_r(v35, splat(v64 as u32)));
						v111 = lda_u64(add64(v103, cat_w(add_r(v105, v107), R([vdupq_n_u32(0); 1]))), v99);
						v112 = lda_u64(a1, v99);
						v113 = lda_u32(v104, v99);
						v118 = lda_u64(add64(v112, cat_w(add_r(add_r(v113, v107), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v99);
						v120 = lt64s(v111, v65);
						v121 = and_r(v99, v120);
						v122 = bic_r(v99, v120);
						v124 = bsl_w(v122, v65, bsl_w(v121, v111, v66));
						v125 = bsl_w(v99, v124, v65);
						v127 = lt64s(v67, v118);
						v128 = and_r(v99, v127);
						v129 = bic_r(v99, v127);
						v131 = bsl_w(v129, v67, bsl_w(v128, v118, v68));
						v132 = bsl_w(v99, v131, v67);
						if v100 {
							v135 = v64.wrapping_add(1u32);
							(v63, v64, v65, v66, v67, v68) = (v99, v135, v125, v124, v132, v131);
							continue 'l7;
						} else {
							(v71, v72) = (v125, v132);
							break 'b12;
						}
					} else {
						(v71, v72) = (v65, v67);
						break 'b12;
					}
				} else {
					(v71, v72) = (v65, v67);
					break 'b12;
				}
			}
			v74 = lda_u32(add64(v20, v31), v3);
			v75 = add_r(v74, splat(120u32 as u32));
			v78 = cat_w(and_r(v75, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v81 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v75), 1);
			v85 = lo::<1, 2>(add64(v78, mul64(sx64(v81), splat64((8i64 as i64) as u64))));
			v87 = add_r(v85, mul_r(splat(16u32 as u32), v24));
			{ let i = words1(v87); stj_u64(v3, v71, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v91 = add_r(v87, splat(8u32 as u32));
			{ let i = words1(v91); stj_u64(v3, v72, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	}
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecdd20cadc0bcf6d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i53c6e0c68fea14e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied48f7764783e1a4(cx: Cx) {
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
	i4e60b681e8a898e7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied70de76645f2cf9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v40: R<1>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v126: R<1>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: u32;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v154: R<1>;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v155: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v307: u64;
	let mut v308: u32;
	let mut v309: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v324: u32;
	let mut v325: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v340: u32;
	let mut v341: u64;
	let mut v344: u32;
	let mut v345: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v352: u32;
	let mut v353: u64;
	let mut v356: u32;
	let mut v357: u64;
	let mut v360: u32;
	let mut v361: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v368: u32;
	let mut v369: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v380: u32;
	let mut v381: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: u32;
	let mut v393: u64;
	let mut v396: u32;
	let mut v397: u64;
	let mut v400: u32;
	let mut v401: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v412: u32;
	let mut v413: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v424: u32;
	let mut v425: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v432: u32;
	let mut v433: u64;
	let mut v436: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v441: u64;
	let mut v445: u32;
	let mut v450: u64;
	let mut v451: u32;
	let mut v452: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v459: u32;
	let mut v460: u64;
	let mut v463: u32;
	let mut v464: u64;
	let mut v467: u32;
	let mut v468: u64;
	let mut v471: u32;
	let mut v472: u64;
	let mut v475: u32;
	let mut v476: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v483: u32;
	let mut v484: u64;
	let mut v487: u32;
	let mut v488: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v495: u32;
	let mut v496: u64;
	let mut v499: u32;
	let mut v500: u64;
	let mut v503: u32;
	let mut v504: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v515: u32;
	let mut v516: u64;
	let mut v519: u32;
	let mut v520: u64;
	let mut v523: u32;
	let mut v524: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v535: u32;
	let mut v536: u64;
	let mut v539: u32;
	let mut v540: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v547: u32;
	let mut v548: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v555: u32;
	let mut v556: u64;
	let mut v559: u32;
	let mut v560: u64;
	let mut v563: u32;
	let mut v564: u64;
	let mut v567: u32;
	let mut v568: u64;
	let mut v571: u32;
	let mut v572: u64;
	let mut v575: u32;
	let mut v576: u64;
	let mut v579: u32;
	let mut v580: u64;
	let mut v581: u32;
	let mut v582: u64;
	let mut v584: u64;
	let mut v588: u32;
	let mut v593: u64;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: u32;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v606: u32;
	let mut v607: u64;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u64;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: u32;
	let mut v631: u64;
	let mut v634: u32;
	let mut v635: u64;
	let mut v638: u32;
	let mut v639: u64;
	let mut v642: u32;
	let mut v643: u64;
	let mut v646: u32;
	let mut v647: u64;
	let mut v650: u32;
	let mut v651: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v658: u32;
	let mut v659: u64;
	let mut v662: u32;
	let mut v663: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v674: u32;
	let mut v675: u64;
	let mut v678: u32;
	let mut v679: u64;
	let mut v682: u32;
	let mut v683: u64;
	let mut v686: u32;
	let mut v687: u64;
	let mut v690: u32;
	let mut v691: u64;
	let mut v694: u32;
	let mut v695: u64;
	let mut v698: u32;
	let mut v699: u64;
	let mut v702: u32;
	let mut v703: u64;
	let mut v706: u32;
	let mut v707: u64;
	let mut v710: u32;
	let mut v711: u64;
	let mut v714: u32;
	let mut v715: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v722: u32;
	let mut v723: u64;
	let mut v724: u32;
	let mut v725: u64;
	let mut v727: u64;
	let mut v731: u32;
	let mut v736: u64;
	let mut v737: u32;
	let mut v738: u64;
	let mut v741: u32;
	let mut v742: u64;
	let mut v745: u32;
	let mut v746: u64;
	let mut v749: u32;
	let mut v750: u64;
	let mut v753: u32;
	let mut v754: u64;
	let mut v757: u32;
	let mut v758: u64;
	let mut v761: u32;
	let mut v762: u64;
	let mut v765: u32;
	let mut v766: u64;
	let mut v769: u32;
	let mut v770: u64;
	let mut v773: u32;
	let mut v774: u64;
	let mut v777: u32;
	let mut v778: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v785: u32;
	let mut v786: u64;
	let mut v789: u32;
	let mut v790: u64;
	let mut v793: u32;
	let mut v794: u64;
	let mut v797: u32;
	let mut v798: u64;
	let mut v801: u32;
	let mut v802: u64;
	let mut v805: u32;
	let mut v806: u64;
	let mut v809: u32;
	let mut v810: u64;
	let mut v813: u32;
	let mut v814: u64;
	let mut v817: u32;
	let mut v818: u64;
	let mut v821: u32;
	let mut v822: u64;
	let mut v825: u32;
	let mut v826: u64;
	let mut v829: u32;
	let mut v830: u64;
	let mut v833: u32;
	let mut v834: u64;
	let mut v837: u32;
	let mut v838: u64;
	let mut v841: u32;
	let mut v842: u64;
	let mut v845: u32;
	let mut v846: u64;
	let mut v849: u32;
	let mut v850: u64;
	let mut v853: u32;
	let mut v854: u64;
	let mut v857: u32;
	let mut v858: u64;
	let mut v861: u32;
	let mut v862: u64;
	let mut v865: u32;
	let mut v866: u64;
	let mut v867: u32;
	let mut v868: u64;
	let mut v870: u64;
	let mut v874: u32;
	let mut v879: u64;
	let mut v880: u32;
	let mut v881: u64;
	let mut v884: u32;
	let mut v885: u64;
	let mut v888: u32;
	let mut v889: u64;
	let mut v892: u32;
	let mut v893: u64;
	let mut v896: u32;
	let mut v897: u64;
	let mut v900: u32;
	let mut v901: u64;
	let mut v904: u32;
	let mut v905: u64;
	let mut v908: u32;
	let mut v909: u64;
	let mut v912: u32;
	let mut v913: u64;
	let mut v916: u32;
	let mut v917: u64;
	let mut v920: u32;
	let mut v921: u64;
	let mut v924: u32;
	let mut v925: u64;
	let mut v928: u32;
	let mut v929: u64;
	let mut v932: u32;
	let mut v933: u64;
	let mut v936: u32;
	let mut v937: u64;
	let mut v940: u32;
	let mut v941: u64;
	let mut v944: u32;
	let mut v945: u64;
	let mut v948: u32;
	let mut v949: u64;
	let mut v952: u32;
	let mut v953: u64;
	let mut v956: u32;
	let mut v957: u64;
	let mut v960: u32;
	let mut v961: u64;
	let mut v964: u32;
	let mut v965: u64;
	let mut v968: u32;
	let mut v969: u64;
	let mut v972: u32;
	let mut v973: u64;
	let mut v976: u32;
	let mut v977: u64;
	let mut v980: u32;
	let mut v981: u64;
	let mut v984: u32;
	let mut v985: u64;
	let mut v988: u32;
	let mut v989: u64;
	let mut v992: u32;
	let mut v993: u64;
	let mut v996: u32;
	let mut v997: u64;
	let mut v1000: u32;
	let mut v1001: u64;
	let mut v1004: u32;
	let mut v1005: u64;
	let mut v1008: u32;
	let mut v1009: u64;
	let mut v1010: u32;
	let mut v1011: u64;
	let mut v1013: u64;
	let mut v1017: u32;
	let mut v1022: u64;
	let mut v1023: u32;
	let mut v1024: u64;
	let mut v1027: u32;
	let mut v1028: u64;
	let mut v1031: u32;
	let mut v1032: u64;
	let mut v1035: u32;
	let mut v1036: u64;
	let mut v1039: u32;
	let mut v1040: u64;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1047: u32;
	let mut v1048: u64;
	let mut v1051: u32;
	let mut v1052: u64;
	let mut v1055: u32;
	let mut v1056: u64;
	let mut v1059: u32;
	let mut v1060: u64;
	let mut v1063: u32;
	let mut v1064: u64;
	let mut v1067: u32;
	let mut v1068: u64;
	let mut v1071: u32;
	let mut v1072: u64;
	let mut v1075: u32;
	let mut v1076: u64;
	let mut v1079: u32;
	let mut v1080: u64;
	let mut v1083: u32;
	let mut v1084: u64;
	let mut v1087: u32;
	let mut v1088: u64;
	let mut v1091: u32;
	let mut v1092: u64;
	let mut v1095: u32;
	let mut v1096: u64;
	let mut v1099: u32;
	let mut v1100: u64;
	let mut v1103: u32;
	let mut v1104: u64;
	let mut v1107: u32;
	let mut v1108: u64;
	let mut v1111: u32;
	let mut v1112: u64;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1119: u32;
	let mut v1120: u64;
	let mut v1123: u32;
	let mut v1124: u64;
	let mut v1127: u32;
	let mut v1128: u64;
	let mut v1131: u32;
	let mut v1132: u64;
	let mut v1135: u32;
	let mut v1136: u64;
	let mut v1139: u32;
	let mut v1140: u64;
	let mut v1143: u32;
	let mut v1144: u64;
	let mut v1147: u32;
	let mut v1148: u64;
	let mut v1151: u32;
	let mut v1152: u64;
	let mut v1153: u32;
	let mut v1154: u64;
	let mut v1156: u64;
	let mut v1160: u32;
	let mut v1165: u64;
	let mut v1166: u32;
	let mut v1167: u64;
	let mut v1170: u32;
	let mut v1171: u64;
	let mut v1174: u32;
	let mut v1175: u64;
	let mut v1178: u32;
	let mut v1179: u64;
	let mut v1182: u32;
	let mut v1183: u64;
	let mut v1186: u32;
	let mut v1187: u64;
	let mut v1190: u32;
	let mut v1191: u64;
	let mut v1194: u32;
	let mut v1195: u64;
	let mut v1198: u32;
	let mut v1199: u64;
	let mut v1202: u32;
	let mut v1203: u64;
	let mut v1206: u32;
	let mut v1207: u64;
	let mut v1210: u32;
	let mut v1211: u64;
	let mut v1214: u32;
	let mut v1215: u64;
	let mut v1218: u32;
	let mut v1219: u64;
	let mut v1222: u32;
	let mut v1223: u64;
	let mut v1226: u32;
	let mut v1227: u64;
	let mut v1230: u32;
	let mut v1231: u64;
	let mut v1234: u32;
	let mut v1235: u64;
	let mut v1238: u32;
	let mut v1239: u64;
	let mut v1242: u32;
	let mut v1243: u64;
	let mut v1246: u32;
	let mut v1247: u64;
	let mut v1250: u32;
	let mut v1251: u64;
	let mut v1254: u32;
	let mut v1255: u64;
	let mut v1258: u32;
	let mut v1259: u64;
	let mut v1262: u32;
	let mut v1263: u64;
	let mut v1266: u32;
	let mut v1267: u64;
	let mut v1270: u32;
	let mut v1271: u64;
	let mut v1274: u32;
	let mut v1275: u64;
	let mut v1278: u32;
	let mut v1279: u64;
	let mut v1282: u32;
	let mut v1283: u64;
	let mut v1286: u32;
	let mut v1287: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1294: u32;
	let mut v1295: u64;
	let mut v1296: u32;
	let mut v1297: u64;
	let mut v1299: u64;
	v40 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (cx.fp as u64).wrapping_add(7936);
	v97 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v99 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v103 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v104 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v104 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v108 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v104);
			v112 = a1.wrapping_add((((v104.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v115 = a2.wrapping_add(((v104.wrapping_mul(v94) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = a4.wrapping_add(v121);
			v123 = a5.wrapping_add(v121);
			v126 = add_r(splat(a27.wrapping_sub(v108).wrapping_mul(16u32) as u32), a28);
			v131 = (((v122.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v132 = cge_r(v126, splat(v131 as u32));
			v133 = v132;
			v134 = bic_r(v40, v133);
			v135 = any(&v134);
			if v135 {
				'b8: {
					v138 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v139 = (v138 != 0u32);
					if v139 {
						v154 = splat(if v139 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v150 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v152 = bsl_r(v134, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
						v154 = v152;
						break 'b8;
					}
				}
				v155 = bsl_r(v134, v154, v132);
				v142 = v155;
				break 'b7;
			} else {
				v142 = v132;
				break 'b7;
			}
		}
		v143 = v142;
		v144 = and_r(v40, v143);
		v145 = bic_r(v40, v144);
		v146 = any(&v145);
		if v146 {
			'b13: {
				v157 = v115.wrapping_add(16u64);
				v158 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v158.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v164 = v112.wrapping_add(16u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v165);
					(((v166.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v169 = (((v164 as u64)) as *const u32).read_unaligned();
					v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v169);
					(((v170.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v173 = (((v164 as u64)) as *const u32).read_unaligned();
					v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v173);
					(((v174.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v177 = (((v164 as u64)) as *const u32).read_unaligned();
					v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v177);
					(((v178.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v181 = (((v164 as u64)) as *const u32).read_unaligned();
					v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v181);
					(((v182.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v185 = (((v164 as u64)) as *const u32).read_unaligned();
					v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v185);
					(((v186.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v189 = (((v164 as u64)) as *const u32).read_unaligned();
					v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v189);
					(((v190.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v193 = (((v164 as u64)) as *const u32).read_unaligned();
					v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v193);
					(((v194.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v197 = (((v164 as u64)) as *const u32).read_unaligned();
					v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v197);
					(((v198.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v201 = (((v164 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v201);
					(((v202.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v205 = (((v164 as u64)) as *const u32).read_unaligned();
					v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v205);
					(((v206.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v209 = (((v164 as u64)) as *const u32).read_unaligned();
					v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v209);
					(((v210.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v213);
					(((v214.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v217 = (((v164 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v217);
					(((v218.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v221 = (((v164 as u64)) as *const u32).read_unaligned();
					v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v221);
					(((v222.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v225 = (((v164 as u64)) as *const u32).read_unaligned();
					v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v225);
					(((v226.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v229 = (((v164 as u64)) as *const u32).read_unaligned();
					v230 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v229);
					(((v230.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v233 = (((v164 as u64)) as *const u32).read_unaligned();
					v234 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v233);
					(((v234.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v237 = (((v164 as u64)) as *const u32).read_unaligned();
					v238 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v237);
					(((v238.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v241 = (((v164 as u64)) as *const u32).read_unaligned();
					v242 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v241);
					(((v242.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v245 = (((v164 as u64)) as *const u32).read_unaligned();
					v246 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v245);
					(((v246.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v249 = (((v164 as u64)) as *const u32).read_unaligned();
					v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v249);
					(((v250.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v253 = (((v164 as u64)) as *const u32).read_unaligned();
					v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v253);
					(((v254.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v257 = (((v164 as u64)) as *const u32).read_unaligned();
					v258 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v257);
					(((v258.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v261 = (((v164 as u64)) as *const u32).read_unaligned();
					v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v261);
					(((v262.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v265 = (((v164 as u64)) as *const u32).read_unaligned();
					v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v265);
					(((v266.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v269 = (((v164 as u64)) as *const u32).read_unaligned();
					v270 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v269);
					(((v270.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v273 = (((v164 as u64)) as *const u32).read_unaligned();
					v274 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v273);
					(((v274.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v277 = (((v164 as u64)) as *const u32).read_unaligned();
					v278 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v277);
					(((v278.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v281 = (((v164 as u64)) as *const u32).read_unaligned();
					v282 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v281);
					(((v282.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v285 = (((v164 as u64)) as *const u32).read_unaligned();
					v286 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v285);
					(((v286.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v289 = (((v164 as u64)) as *const u32).read_unaligned();
					v290 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v289);
					(((v290.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v293 = (((v164 as u64)) as *const u32).read_unaligned();
					v294 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v293);
					v295 = (((v164 as u64)) as *const u32).read_unaligned();
					v296 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v295);
					v298 = (((v296.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v294, v298);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v302 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v302.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v307 = v112.wrapping_add(20u64);
					v308 = (((v307 as u64)) as *const u32).read_unaligned();
					v309 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v308);
					(((v309.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v312 = (((v307 as u64)) as *const u32).read_unaligned();
					v313 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v312);
					(((v313.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v316 = (((v307 as u64)) as *const u32).read_unaligned();
					v317 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v316);
					(((v317.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v320 = (((v307 as u64)) as *const u32).read_unaligned();
					v321 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v320);
					(((v321.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v324 = (((v307 as u64)) as *const u32).read_unaligned();
					v325 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v324);
					(((v325.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v328 = (((v307 as u64)) as *const u32).read_unaligned();
					v329 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v328);
					(((v329.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v332 = (((v307 as u64)) as *const u32).read_unaligned();
					v333 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v332);
					(((v333.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v336 = (((v307 as u64)) as *const u32).read_unaligned();
					v337 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v336);
					(((v337.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v340 = (((v307 as u64)) as *const u32).read_unaligned();
					v341 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v340);
					(((v341.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v344 = (((v307 as u64)) as *const u32).read_unaligned();
					v345 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v344);
					(((v345.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v348 = (((v307 as u64)) as *const u32).read_unaligned();
					v349 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v348);
					(((v349.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v352 = (((v307 as u64)) as *const u32).read_unaligned();
					v353 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v352);
					(((v353.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v356 = (((v307 as u64)) as *const u32).read_unaligned();
					v357 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v356);
					(((v357.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v360 = (((v307 as u64)) as *const u32).read_unaligned();
					v361 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v360);
					(((v361.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v364 = (((v307 as u64)) as *const u32).read_unaligned();
					v365 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v364);
					(((v365.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v368 = (((v307 as u64)) as *const u32).read_unaligned();
					v369 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v368);
					(((v369.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v372 = (((v307 as u64)) as *const u32).read_unaligned();
					v373 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v372);
					(((v373.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v376 = (((v307 as u64)) as *const u32).read_unaligned();
					v377 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v376);
					(((v377.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v380 = (((v307 as u64)) as *const u32).read_unaligned();
					v381 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v380);
					(((v381.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v384 = (((v307 as u64)) as *const u32).read_unaligned();
					v385 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v384);
					(((v385.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v388 = (((v307 as u64)) as *const u32).read_unaligned();
					v389 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v388);
					(((v389.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v392 = (((v307 as u64)) as *const u32).read_unaligned();
					v393 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v392);
					(((v393.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v396 = (((v307 as u64)) as *const u32).read_unaligned();
					v397 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v396);
					(((v397.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v400 = (((v307 as u64)) as *const u32).read_unaligned();
					v401 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v400);
					(((v401.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v404 = (((v307 as u64)) as *const u32).read_unaligned();
					v405 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v404);
					(((v405.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v408 = (((v307 as u64)) as *const u32).read_unaligned();
					v409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v408);
					(((v409.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v412 = (((v307 as u64)) as *const u32).read_unaligned();
					v413 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v412);
					(((v413.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v416 = (((v307 as u64)) as *const u32).read_unaligned();
					v417 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v416);
					(((v417.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v420 = (((v307 as u64)) as *const u32).read_unaligned();
					v421 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v420);
					(((v421.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v424 = (((v307 as u64)) as *const u32).read_unaligned();
					v425 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v424);
					(((v425.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v428 = (((v307 as u64)) as *const u32).read_unaligned();
					v429 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v428);
					(((v429.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v432 = (((v307 as u64)) as *const u32).read_unaligned();
					v433 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v432);
					(((v433.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v436 = (((v307 as u64)) as *const u32).read_unaligned();
					v437 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v436);
					v438 = (((v307 as u64)) as *const u32).read_unaligned();
					v439 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v438);
					v441 = (((v439.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v437, v441);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v445 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v445.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v450 = v112.wrapping_add(24u64);
					v451 = (((v450 as u64)) as *const u32).read_unaligned();
					v452 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v451);
					(((v452.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v455 = (((v450 as u64)) as *const u32).read_unaligned();
					v456 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v455);
					(((v456.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v459 = (((v450 as u64)) as *const u32).read_unaligned();
					v460 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v459);
					(((v460.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v463 = (((v450 as u64)) as *const u32).read_unaligned();
					v464 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v463);
					(((v464.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v467 = (((v450 as u64)) as *const u32).read_unaligned();
					v468 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v467);
					(((v468.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v471 = (((v450 as u64)) as *const u32).read_unaligned();
					v472 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v471);
					(((v472.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v475 = (((v450 as u64)) as *const u32).read_unaligned();
					v476 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v475);
					(((v476.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v479 = (((v450 as u64)) as *const u32).read_unaligned();
					v480 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v479);
					(((v480.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v483 = (((v450 as u64)) as *const u32).read_unaligned();
					v484 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v483);
					(((v484.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v487 = (((v450 as u64)) as *const u32).read_unaligned();
					v488 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v487);
					(((v488.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v491 = (((v450 as u64)) as *const u32).read_unaligned();
					v492 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v491);
					(((v492.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v495 = (((v450 as u64)) as *const u32).read_unaligned();
					v496 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v495);
					(((v496.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v499 = (((v450 as u64)) as *const u32).read_unaligned();
					v500 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v499);
					(((v500.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v503 = (((v450 as u64)) as *const u32).read_unaligned();
					v504 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v503);
					(((v504.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v507 = (((v450 as u64)) as *const u32).read_unaligned();
					v508 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v507);
					(((v508.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v511 = (((v450 as u64)) as *const u32).read_unaligned();
					v512 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v511);
					(((v512.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v515 = (((v450 as u64)) as *const u32).read_unaligned();
					v516 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v515);
					(((v516.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v519 = (((v450 as u64)) as *const u32).read_unaligned();
					v520 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v519);
					(((v520.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v523 = (((v450 as u64)) as *const u32).read_unaligned();
					v524 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v523);
					(((v524.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v527 = (((v450 as u64)) as *const u32).read_unaligned();
					v528 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v527);
					(((v528.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v531 = (((v450 as u64)) as *const u32).read_unaligned();
					v532 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v531);
					(((v532.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v535 = (((v450 as u64)) as *const u32).read_unaligned();
					v536 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v535);
					(((v536.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v539 = (((v450 as u64)) as *const u32).read_unaligned();
					v540 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v539);
					(((v540.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v543 = (((v450 as u64)) as *const u32).read_unaligned();
					v544 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v543);
					(((v544.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v547 = (((v450 as u64)) as *const u32).read_unaligned();
					v548 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v547);
					(((v548.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v551 = (((v450 as u64)) as *const u32).read_unaligned();
					v552 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v551);
					(((v552.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v555 = (((v450 as u64)) as *const u32).read_unaligned();
					v556 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v555);
					(((v556.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v559 = (((v450 as u64)) as *const u32).read_unaligned();
					v560 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v559);
					(((v560.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v563 = (((v450 as u64)) as *const u32).read_unaligned();
					v564 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v563);
					(((v564.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v567 = (((v450 as u64)) as *const u32).read_unaligned();
					v568 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v567);
					(((v568.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v571 = (((v450 as u64)) as *const u32).read_unaligned();
					v572 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v571);
					(((v572.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v575 = (((v450 as u64)) as *const u32).read_unaligned();
					v576 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v575);
					(((v576.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v579 = (((v450 as u64)) as *const u32).read_unaligned();
					v580 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v579);
					v581 = (((v450 as u64)) as *const u32).read_unaligned();
					v582 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v581);
					v584 = (((v582.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v580, v584);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v588 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v588.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v593 = v112.wrapping_add(28u64);
					v594 = (((v593 as u64)) as *const u32).read_unaligned();
					v595 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v594);
					(((v595.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v598 = (((v593 as u64)) as *const u32).read_unaligned();
					v599 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v598);
					(((v599.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v602 = (((v593 as u64)) as *const u32).read_unaligned();
					v603 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v602);
					(((v603.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v606 = (((v593 as u64)) as *const u32).read_unaligned();
					v607 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v606);
					(((v607.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v610 = (((v593 as u64)) as *const u32).read_unaligned();
					v611 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v610);
					(((v611.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v614 = (((v593 as u64)) as *const u32).read_unaligned();
					v615 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v614);
					(((v615.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v618 = (((v593 as u64)) as *const u32).read_unaligned();
					v619 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v618);
					(((v619.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v622 = (((v593 as u64)) as *const u32).read_unaligned();
					v623 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v622);
					(((v623.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v626 = (((v593 as u64)) as *const u32).read_unaligned();
					v627 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v626);
					(((v627.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v630 = (((v593 as u64)) as *const u32).read_unaligned();
					v631 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v630);
					(((v631.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v634 = (((v593 as u64)) as *const u32).read_unaligned();
					v635 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v634);
					(((v635.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v638 = (((v593 as u64)) as *const u32).read_unaligned();
					v639 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v638);
					(((v639.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v642 = (((v593 as u64)) as *const u32).read_unaligned();
					v643 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v642);
					(((v643.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v646 = (((v593 as u64)) as *const u32).read_unaligned();
					v647 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v646);
					(((v647.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v650 = (((v593 as u64)) as *const u32).read_unaligned();
					v651 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v650);
					(((v651.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v654 = (((v593 as u64)) as *const u32).read_unaligned();
					v655 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v654);
					(((v655.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v658 = (((v593 as u64)) as *const u32).read_unaligned();
					v659 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v658);
					(((v659.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v662 = (((v593 as u64)) as *const u32).read_unaligned();
					v663 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v662);
					(((v663.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v666 = (((v593 as u64)) as *const u32).read_unaligned();
					v667 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v666);
					(((v667.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v670 = (((v593 as u64)) as *const u32).read_unaligned();
					v671 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v670);
					(((v671.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v674 = (((v593 as u64)) as *const u32).read_unaligned();
					v675 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v674);
					(((v675.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v678 = (((v593 as u64)) as *const u32).read_unaligned();
					v679 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v678);
					(((v679.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v682 = (((v593 as u64)) as *const u32).read_unaligned();
					v683 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v682);
					(((v683.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v686 = (((v593 as u64)) as *const u32).read_unaligned();
					v687 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v686);
					(((v687.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v690 = (((v593 as u64)) as *const u32).read_unaligned();
					v691 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v690);
					(((v691.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v694 = (((v593 as u64)) as *const u32).read_unaligned();
					v695 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v694);
					(((v695.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v698 = (((v593 as u64)) as *const u32).read_unaligned();
					v699 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v698);
					(((v699.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v702 = (((v593 as u64)) as *const u32).read_unaligned();
					v703 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v702);
					(((v703.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v706 = (((v593 as u64)) as *const u32).read_unaligned();
					v707 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v706);
					(((v707.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v710 = (((v593 as u64)) as *const u32).read_unaligned();
					v711 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v710);
					(((v711.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v714 = (((v593 as u64)) as *const u32).read_unaligned();
					v715 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v714);
					(((v715.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v718 = (((v593 as u64)) as *const u32).read_unaligned();
					v719 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v718);
					(((v719.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v722 = (((v593 as u64)) as *const u32).read_unaligned();
					v723 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v722);
					v724 = (((v593 as u64)) as *const u32).read_unaligned();
					v725 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v724);
					v727 = (((v725.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v723, v727);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v731 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v731.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v736 = v112.wrapping_add(32u64);
					v737 = (((v736 as u64)) as *const u32).read_unaligned();
					v738 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v737);
					(((v738.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v741 = (((v736 as u64)) as *const u32).read_unaligned();
					v742 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v741);
					(((v742.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v745 = (((v736 as u64)) as *const u32).read_unaligned();
					v746 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v745);
					(((v746.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v749 = (((v736 as u64)) as *const u32).read_unaligned();
					v750 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v749);
					(((v750.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v753 = (((v736 as u64)) as *const u32).read_unaligned();
					v754 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v753);
					(((v754.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v757 = (((v736 as u64)) as *const u32).read_unaligned();
					v758 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v757);
					(((v758.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v761 = (((v736 as u64)) as *const u32).read_unaligned();
					v762 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v761);
					(((v762.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v765 = (((v736 as u64)) as *const u32).read_unaligned();
					v766 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v765);
					(((v766.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v769 = (((v736 as u64)) as *const u32).read_unaligned();
					v770 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v769);
					(((v770.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v773 = (((v736 as u64)) as *const u32).read_unaligned();
					v774 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v773);
					(((v774.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v777 = (((v736 as u64)) as *const u32).read_unaligned();
					v778 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v777);
					(((v778.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v781 = (((v736 as u64)) as *const u32).read_unaligned();
					v782 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v781);
					(((v782.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v785 = (((v736 as u64)) as *const u32).read_unaligned();
					v786 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v785);
					(((v786.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v789 = (((v736 as u64)) as *const u32).read_unaligned();
					v790 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v789);
					(((v790.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v793 = (((v736 as u64)) as *const u32).read_unaligned();
					v794 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v793);
					(((v794.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v797 = (((v736 as u64)) as *const u32).read_unaligned();
					v798 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v797);
					(((v798.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v801 = (((v736 as u64)) as *const u32).read_unaligned();
					v802 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v801);
					(((v802.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v805 = (((v736 as u64)) as *const u32).read_unaligned();
					v806 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v805);
					(((v806.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v809 = (((v736 as u64)) as *const u32).read_unaligned();
					v810 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v809);
					(((v810.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v813 = (((v736 as u64)) as *const u32).read_unaligned();
					v814 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v813);
					(((v814.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v817 = (((v736 as u64)) as *const u32).read_unaligned();
					v818 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v817);
					(((v818.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v821 = (((v736 as u64)) as *const u32).read_unaligned();
					v822 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v821);
					(((v822.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v825 = (((v736 as u64)) as *const u32).read_unaligned();
					v826 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v825);
					(((v826.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v829 = (((v736 as u64)) as *const u32).read_unaligned();
					v830 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v829);
					(((v830.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v833 = (((v736 as u64)) as *const u32).read_unaligned();
					v834 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v833);
					(((v834.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v837 = (((v736 as u64)) as *const u32).read_unaligned();
					v838 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v837);
					(((v838.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v841 = (((v736 as u64)) as *const u32).read_unaligned();
					v842 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v841);
					(((v842.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v845 = (((v736 as u64)) as *const u32).read_unaligned();
					v846 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v845);
					(((v846.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v849 = (((v736 as u64)) as *const u32).read_unaligned();
					v850 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v849);
					(((v850.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v853 = (((v736 as u64)) as *const u32).read_unaligned();
					v854 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v853);
					(((v854.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v857 = (((v736 as u64)) as *const u32).read_unaligned();
					v858 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v857);
					(((v858.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v861 = (((v736 as u64)) as *const u32).read_unaligned();
					v862 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v861);
					(((v862.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v865 = (((v736 as u64)) as *const u32).read_unaligned();
					v866 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v865);
					v867 = (((v736 as u64)) as *const u32).read_unaligned();
					v868 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v867);
					v870 = (((v868.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v866, v870);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v874 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v874.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v879 = v112.wrapping_add(36u64);
					v880 = (((v879 as u64)) as *const u32).read_unaligned();
					v881 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v880);
					(((v881.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v884 = (((v879 as u64)) as *const u32).read_unaligned();
					v885 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v884);
					(((v885.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v888 = (((v879 as u64)) as *const u32).read_unaligned();
					v889 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v888);
					(((v889.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v892 = (((v879 as u64)) as *const u32).read_unaligned();
					v893 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v892);
					(((v893.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v896 = (((v879 as u64)) as *const u32).read_unaligned();
					v897 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v896);
					(((v897.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v900 = (((v879 as u64)) as *const u32).read_unaligned();
					v901 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v900);
					(((v901.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v904 = (((v879 as u64)) as *const u32).read_unaligned();
					v905 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v904);
					(((v905.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v908 = (((v879 as u64)) as *const u32).read_unaligned();
					v909 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v908);
					(((v909.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v912 = (((v879 as u64)) as *const u32).read_unaligned();
					v913 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v912);
					(((v913.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v916 = (((v879 as u64)) as *const u32).read_unaligned();
					v917 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v916);
					(((v917.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v920 = (((v879 as u64)) as *const u32).read_unaligned();
					v921 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v920);
					(((v921.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v924 = (((v879 as u64)) as *const u32).read_unaligned();
					v925 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v924);
					(((v925.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v928 = (((v879 as u64)) as *const u32).read_unaligned();
					v929 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v928);
					(((v929.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v932 = (((v879 as u64)) as *const u32).read_unaligned();
					v933 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v932);
					(((v933.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v936 = (((v879 as u64)) as *const u32).read_unaligned();
					v937 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v936);
					(((v937.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v940 = (((v879 as u64)) as *const u32).read_unaligned();
					v941 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v940);
					(((v941.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v944 = (((v879 as u64)) as *const u32).read_unaligned();
					v945 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v944);
					(((v945.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v948 = (((v879 as u64)) as *const u32).read_unaligned();
					v949 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v948);
					(((v949.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v952 = (((v879 as u64)) as *const u32).read_unaligned();
					v953 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v952);
					(((v953.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v956 = (((v879 as u64)) as *const u32).read_unaligned();
					v957 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v956);
					(((v957.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v960 = (((v879 as u64)) as *const u32).read_unaligned();
					v961 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v960);
					(((v961.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v964 = (((v879 as u64)) as *const u32).read_unaligned();
					v965 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v964);
					(((v965.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v968 = (((v879 as u64)) as *const u32).read_unaligned();
					v969 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v968);
					(((v969.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v972 = (((v879 as u64)) as *const u32).read_unaligned();
					v973 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v972);
					(((v973.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v976 = (((v879 as u64)) as *const u32).read_unaligned();
					v977 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v976);
					(((v977.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v980 = (((v879 as u64)) as *const u32).read_unaligned();
					v981 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v980);
					(((v981.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v984 = (((v879 as u64)) as *const u32).read_unaligned();
					v985 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v984);
					(((v985.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v988 = (((v879 as u64)) as *const u32).read_unaligned();
					v989 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v988);
					(((v989.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v992 = (((v879 as u64)) as *const u32).read_unaligned();
					v993 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v992);
					(((v993.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v996 = (((v879 as u64)) as *const u32).read_unaligned();
					v997 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v996);
					(((v997.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1000 = (((v879 as u64)) as *const u32).read_unaligned();
					v1001 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1000);
					(((v1001.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1004 = (((v879 as u64)) as *const u32).read_unaligned();
					v1005 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1004);
					(((v1005.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1008 = (((v879 as u64)) as *const u32).read_unaligned();
					v1009 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1008);
					v1010 = (((v879 as u64)) as *const u32).read_unaligned();
					v1011 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v1010);
					v1013 = (((v1011.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v1009, v1013);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1017 = (((v157 as u64)) as *const u32).read_unaligned();
				if ((((v1017.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1022 = v112.wrapping_add(40u64);
					v1023 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1024 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1023);
					(((v1024.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1027 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1028 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1027);
					(((v1028.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1031 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1032 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1031);
					(((v1032.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1035 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1036 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1035);
					(((v1036.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1039 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1040 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1039);
					(((v1040.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1043 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1044 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1043);
					(((v1044.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1047 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1048 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1047);
					(((v1048.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1051 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1052 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1051);
					(((v1052.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1055 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1056 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1055);
					(((v1056.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1059 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1060 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1059);
					(((v1060.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1063 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1064 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1063);
					(((v1064.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1067 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1068 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1067);
					(((v1068.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1071 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1072 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1071);
					(((v1072.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1075 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1076 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1075);
					(((v1076.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1079 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1080 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1079);
					(((v1080.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1083 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1084 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1083);
					(((v1084.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1087 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1088 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1087);
					(((v1088.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1091 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1092 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1091);
					(((v1092.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1095 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1096 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1095);
					(((v1096.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1099 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1099);
					(((v1100.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1103 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1104 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1103);
					(((v1104.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1107 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1108 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1107);
					(((v1108.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1111 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1112 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1111);
					(((v1112.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1115 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1115);
					(((v1116.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1119 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1119);
					(((v1120.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1123 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1123);
					(((v1124.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1127 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1127);
					(((v1128.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1131 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1131);
					(((v1132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1135 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1135);
					(((v1136.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1139 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1139);
					(((v1140.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1143 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1143);
					(((v1144.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1147 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1147);
					(((v1148.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1151 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1151);
					v1153 = (((v1022 as u64)) as *const u32).read_unaligned();
					v1154 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v1153);
					v1156 = (((v1154.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v1152, v1156);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v1160 = (((v157 as u64)) as *const u32).read_unaligned();
			if ((((v1160.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				v1165 = v112.wrapping_add(44u64);
				v1166 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1166);
				(((v1167.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
				v1170 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1170);
				(((v1171.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1174 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1174);
				(((v1175.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1178 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1178);
				(((v1179.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1182 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1182);
				(((v1183.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1186 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1186);
				(((v1187.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1190 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1190);
				(((v1191.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1194 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1194);
				(((v1195.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1198 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1198);
				(((v1199.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1202 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1203 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1202);
				(((v1203.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1206 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1206);
				(((v1207.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1210 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1210);
				(((v1211.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1214 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1214);
				(((v1215.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
				v1218 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1218);
				(((v1219.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1222 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1222);
				(((v1223.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1226 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1227 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1226);
				(((v1227.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1230 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1231 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1230);
				(((v1231.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1234 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1235 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1234);
				(((v1235.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1238 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1239 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1238);
				(((v1239.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1242 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1242);
				(((v1243.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1246 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1246);
				(((v1247.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1250 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1250);
				(((v1251.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1254 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1254);
				(((v1255.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1258 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1258);
				(((v1259.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1262 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1262);
				(((v1263.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1266 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1267 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1266);
				(((v1267.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1270 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1271 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1270);
				(((v1271.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1274 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1274);
				(((v1275.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1278 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1278);
				(((v1279.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1282 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1283 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1282);
				(((v1283.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1286 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1287 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1286);
				(((v1287.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1290 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1291 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1290);
				(((v1291.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1294 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1295 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v96, v1294);
				v1296 = (((v1165 as u64)) as *const u32).read_unaligned();
				v1297 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v103, v1296);
				v1299 = (((v1297.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v1295, v1299);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied747921cb343a5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<1>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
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
			'b13: {
				v121 = v79.wrapping_add(20u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v129 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
					v132 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = 320u32.wrapping_add(v132);
					v135 = (((v130.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = v133.wrapping_sub(v135).checked_div(4u32).unwrap_or(0);
					v140 = v137;
					break 'b13;
				} else {
					v140 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v142 = clt_r(v90, splat(v140 as u32));
				v143 = and_r(v109, v142);
				v144 = any(&v143);
				if v144 {
					v146 = v76.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
					v169 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = 320u32.wrapping_add(v169);
					v172 = (((v167.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v174 = v170.wrapping_sub(v172).checked_div(4u32).unwrap_or(0);
					v177 = v174;
					break 'b19;
				} else {
					v177 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v179 = clt_r(v90, splat(v177 as u32));
				v180 = and_r(v109, v179);
				v181 = any(&v180);
				if v181 {
					v183 = v76.wrapping_add(12u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = 320u32.wrapping_add(v206);
					v209 = (((v204.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v211 = v207.wrapping_sub(v209).checked_div(4u32).unwrap_or(0);
					v214 = v211;
					break 'b25;
				} else {
					v214 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v216 = clt_r(v90, splat(v214 as u32));
				v217 = and_r(v109, v216);
				v218 = any(&v217);
				if v218 {
					v220 = v76.wrapping_add(16u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
					v243 = (((v241.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v244 = 320u32.wrapping_add(v243);
					v246 = (((v241.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v248 = v244.wrapping_sub(v246).checked_div(4u32).unwrap_or(0);
					v251 = v248;
					break 'b31;
				} else {
					v251 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v253 = clt_r(v90, splat(v251 as u32));
				v254 = and_r(v109, v253);
				v255 = any(&v254);
				if v255 {
					v257 = v76.wrapping_add(20u64);
					v258 = (((v257 as u64)) as *const u32).read_unaligned();
					v259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
					v280 = (((v278.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v281 = 320u32.wrapping_add(v280);
					v283 = (((v278.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v285 = v281.wrapping_sub(v283).checked_div(4u32).unwrap_or(0);
					v288 = v285;
					break 'b37;
				} else {
					v288 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v290 = clt_r(v90, splat(v288 as u32));
				v291 = and_r(v109, v290);
				v292 = any(&v291);
				if v292 {
					v294 = v76.wrapping_add(24u64);
					v295 = (((v294 as u64)) as *const u32).read_unaligned();
					v296 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
					v317 = (((v315.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v318 = 320u32.wrapping_add(v317);
					v320 = (((v315.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v322 = v318.wrapping_sub(v320).checked_div(4u32).unwrap_or(0);
					v325 = v322;
					break 'b43;
				} else {
					v325 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v327 = clt_r(v90, splat(v325 as u32));
				v328 = and_r(v109, v327);
				v329 = any(&v328);
				if v329 {
					v331 = v76.wrapping_add(28u64);
					v332 = (((v331 as u64)) as *const u32).read_unaligned();
					v333 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
					v354 = (((v352.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v355 = 320u32.wrapping_add(v354);
					v357 = (((v352.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v359 = v355.wrapping_sub(v357).checked_div(4u32).unwrap_or(0);
					v362 = v359;
					break 'b49;
				} else {
					v362 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v364 = clt_r(v90, splat(v362 as u32));
				v365 = and_r(v109, v364);
				v366 = any(&v365);
				if v366 {
					v368 = v76.wrapping_add(32u64);
					v369 = (((v368 as u64)) as *const u32).read_unaligned();
					v370 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
					v391 = (((v389.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v392 = 320u32.wrapping_add(v391);
					v394 = (((v389.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v396 = v392.wrapping_sub(v394).checked_div(4u32).unwrap_or(0);
					v399 = v396;
					break 'b55;
				} else {
					v399 = 0u32;
					break 'b55;
				}
			}
			v401 = clt_r(v90, splat(v399 as u32));
			v402 = and_r(v109, v401);
			v403 = any(&v402);
			if v403 {
				v405 = v76.wrapping_add(36u64);
				v406 = (((v405 as u64)) as *const u32).read_unaligned();
				v407 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words1(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied78ab592024a3d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v16: bool;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v60: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v49: u32;
	let mut v50: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v52: u32;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v98: u32;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v87: bool;
	let mut v93: bool;
	let mut v91: bool;
	let mut v94: bool;
	'b4: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		if ((0u32 <= a3)) {
			(v19, v20, v21) = (0u32, v16, v12);
			'l3: loop {
				'b9: {
					v23 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v35 = (((a0.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v28)) as u64))) as u64)) as *const u32).read_unaligned();
					v39 = (((a0.wrapping_add(((v35.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v40 = (1u32 < v39);
					if v40 {
						v60 = (v19 < a3);
						if v60 {
							v63 = v60;
							break 'b9;
						} else {
							v66 = (1u32 < a4);
							v63 = v66;
							break 'b9;
						}
					} else {
						v63 = v40;
						break 'b9;
					}
				}
				'b13: {
					if v63 {
						(v49, v50, v51) = (1u32, v20, v21);
						'l12: loop {
							'b18: {
								v52 = i5f92fb1a03181883(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v19, v49);
								if ((v52 == a5)) {
									v70 = orr_r(v51, v4);
									(v73, v74) = (v70, false);
									break 'b18;
								} else {
									(v73, v74) = (v51, v50);
									break 'b18;
								}
							}
							v75 = bic_r(v4, v73);
							v76 = any(&v75);
							if v76 {
								v78 = v49.wrapping_add(1u32);
								if v76 {
									'b31: {
										v81 = (v78 < v39);
										if v81 {
											'b32: {
												v84 = (v19 < a3);
												if v84 {
													v93 = v84;
													break 'b32;
												} else {
													v91 = if any(&v75) { ((v78 < a4)) } else { v84 };
													v93 = v91;
													break 'b32;
												}
											}
											v94 = if any(&v75) { v93 } else { v81 };
											v87 = v94;
											break 'b31;
										} else {
											v87 = v81;
											break 'b31;
										}
									}
									if v87 {
										(v49, v50, v51) = (v78, v74, v73);
										continue 'l12;
									} else {
										(v55, v56) = (v73, v74);
										break 'b13;
									}
								} else {
									(v55, v56) = (v73, v74);
									break 'b13;
								}
							} else {
								(v55, v56) = (v73, v74);
								break 'b13;
							}
						}
					} else {
						(v55, v56) = (v21, v20);
						break 'b13;
					}
				}
				v57 = bic_r(v4, v55);
				v58 = any(&v57);
				if v58 {
					v98 = v19.wrapping_add(1u32);
					if v58 {
						if ((v98 <= a3)) {
							(v19, v20, v21) = (v98, v56, v55);
							continue 'l3;
						} else {
							(v42, v43) = (v55, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v55, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v55, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v12, v16);
			break 'b4;
		}
	}
	v44 = bic_r(v4, v42);
	return (if any(&v44) { true } else { v43 });
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedbb9aef7ec58a1e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i7f3a4a8b97263bb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = i77beec939cfb6d25(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

