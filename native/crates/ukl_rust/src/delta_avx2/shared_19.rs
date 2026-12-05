//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6b5b6a2cb89626(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v132: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v150: R<1>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words1(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = i3b98ef0f27234b5c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = ic7f15fec105cf8d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words1(v152)[first(&v65) & 7] as u32);
											iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f8884363a305f9d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v5 = i3002f9cd48532301(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (cx.fp as u64).wrapping_add(6400);
			if0f878fe65053d93(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
			v10 = (cx.fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i48808cd451d27651(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe43e6d8ebc1b10(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe6af379b4f2779(cx: Cx) {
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
	i8f8ce8aa3bef9e43(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5018d3d43d66ffc7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v25 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v26 = i6988a965ca8b7264(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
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
			v35 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `phase_parts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i502c96ee10246dfd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u32;
	v1 = k;
	v17 = fla((cx.fp as u64).wrapping_add(13312), 24);
	i594a332655507a79(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a4);
	v19 = fla((cx.fp as u64).wrapping_add(19456), 24);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(19456), &v1, 24);
	v22 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v24 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v28 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v30 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v32 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v33 = fla((cx.fp as u64).wrapping_add(14080), 48);
	zrob((cx.fp as u64).wrapping_add(14080), &v1, 48);
	v35 = i2f31e62633d87cf9(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a0, a1, v22);
	{ let i = words1(iota(0)); stj_u64(v1, v35, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(14088), 48);
	v38 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v24);
	v39 = i0536f939e122569e(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v1, a1, a2, v22);
	{ let i = words1(iota(0)); stj_u64(v1, sub64(v38, v39), |j| (((cx.fp as u64).wrapping_add(14088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(14096), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v28, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v46 = fla((cx.fp as u64).wrapping_add(14104), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v30, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14104)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(14112), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v26, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14112)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(14120), 48);
	{ let i = words1(iota(0)); stj_u64(v1, cat_w(v32, R([vdupq_n_u32(0); 1])), |j| (((cx.fp as u64).wrapping_add(14120)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
	v56 = 0u32;
	'l1: loop {
		v58 = (((a3.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v59 = (v58 as u32);
		v61 = ((v56 as u64)).wrapping_mul(8u64);
		v63 = ld_u64(((cx.fp as u64).wrapping_add(14080).wrapping_add((v61 as u64))) as *const u8, iota(0), 48);
		v64 = v59.wrapping_add(40u32);
		v66 = i87671ce4b70b7fd3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v1, a3, v64, a4, v56, v63);
		v67 = any(&v1);
		if v67 {
			v69 = v56.wrapping_add(1u32);
			if v67 {
				if ((v69 < 6u32)) {
					v56 = v69;
					continue 'l1;
				} else {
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

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i503b1f4d437081b7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v182: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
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
				v112 = v70.wrapping_add(60u64);
				v113 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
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
			'b16: {
				v133 = clt_r(v81, splat(v131 as u32));
				v134 = and_r(v100, v133);
				v135 = any(&v134);
				if v135 {
					v137 = v67.wrapping_add(8u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
					v140 = (((v137 as u64)) as *const u32).read_unaligned();
					v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
					v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
					{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v151 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v151.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v157 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v157);
					v160 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v161 = 320u32.wrapping_add(v160);
					v163 = (((v158.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_sub(v163).checked_div(4u32).unwrap_or(0);
					v168 = v165;
					break 'b19;
				} else {
					v168 = 0u32;
					break 'b19;
				}
			}
			v170 = clt_r(v81, splat(v168 as u32));
			v171 = and_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = v67.wrapping_add(16u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v175);
				v177 = (((v174 as u64)) as *const u32).read_unaligned();
				v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v177);
				v180 = (((v178.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v182); stj_u32(v171, splat(0u32 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i505374d0b61085c0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v20: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v24: R<2>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: bool;
	let mut v61: bool;
	let mut v47: u32;
	let mut v79: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v107: u64;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v200: R<1>;
	let mut v201: u32;
	let mut v202: bool;
	let mut v198: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v204: R<1>;
	let mut v206: u64;
	let mut v207: R<1>;
	let mut v230: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v21 = (0u32 < a1);
		if v21 {
			v23 = 0u32;
			'l3: loop {
				v24 = fla((cx.fp as u64).wrapping_add(18944), 8);
				v25 = (v23 as u64);
				v27 = a0.wrapping_add(v25.wrapping_mul(80u64));
				v28 = fla((cx.fp as u64).wrapping_add(19200), 8);
				i9f4af159349a4127(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v27, a2);
				v30 = fla((cx.fp as u64).wrapping_add(23552), 8);
				cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
				cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
				v33 = fla((cx.fp as u64).wrapping_add(1536), 260);
				v34 = v25.wrapping_mul(4u64);
				v35 = add64(v33, splat64(v34 as u64));
				v36 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v36, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v38 = fla((cx.fp as u64).wrapping_add(9984), 260);
				v39 = add64(v38, splat64(v34 as u64));
				v40 = fla((cx.fp as u64).wrapping_add(18948), 8);
				v41 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v41, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v43 = any(&v3);
				if v43 {
					v47 = v23.wrapping_add(1u32);
					if v43 {
						if ((v47 < a1)) {
							v23 = v47;
							continue 'l3;
						} else {
							(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v61 = any(&v55);
			if v61 {
				if v21 {
					(v63, v64, v65) = (v55, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v66 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v67 = (v64 as u64);
							v68 = v67.wrapping_mul(4u64);
							v69 = add64(v66, splat64(v68 as u64));
							v70 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
							v71 = fla((cx.fp as u64).wrapping_add(9984), 260);
							v73 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
							v74 = clt_r(v70, v73);
							v75 = v74;
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								'b32: {
									v93 = ceq_r(v65, splat(4294967295u32 as u32));
									v94 = v93;
									v95 = bic_r(v76, v94);
									v96 = any(&v95);
									if v96 {
										v107 = a0.wrapping_add(v67.wrapping_mul(80u64));
										v108 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
										v109 = cat_w(v65, R([vdupq_n_u32(0); 1]));
										v111 = add64(splat64(a0 as u64), mul64(v109, splat64(80u64 as u64)));
										v114 = lda_u32(add64(v66, mul64(v109, splat64(4u64 as u64))), v95);
										v115 = i1bb352a807addd3d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v95, splat64(v107 as u64), v108, v111, v114);
										v116 = bsl_r(v95, v115, v93);
										v119 = v116;
										break 'b32;
									} else {
										v119 = v93;
										break 'b32;
									}
								}
								v120 = bsl_r(v76, v119, v74);
								v99 = v120;
								break 'b26;
							} else {
								v99 = v74;
								break 'b26;
							}
						}
						v100 = v99;
						v101 = and_r(v63, v100);
						v102 = bsl_r(v101, splat(v64 as u32), v65);
						v103 = bic_r(v63, v56);
						v104 = any(&v103);
						if v104 {
							v122 = v64.wrapping_add(1u32);
							if v104 {
								if ((v122 < a1)) {
									(v63, v64, v65) = (v103, v122, v102);
									continue 'l16;
								} else {
									v79 = v102;
									break 'b13;
								}
							} else {
								v79 = v102;
								break 'b13;
							}
						} else {
							v79 = v102;
							break 'b13;
						}
					}
				} else {
					v79 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v80 = bic_r(v55, v56);
			v82 = ceq_r(v79, splat(4294967295u32 as u32));
			v83 = and_r(v80, v82);
			v84 = bsl_r(v83, v57, v58);
			v85 = orr_r(v56, v83);
			v86 = bic_r(v80, v85);
			v87 = any(&v86);
			if v87 {
				'b29: {
					v130 = fla((cx.fp as u64).wrapping_add(1536), 260);
					v131 = cat_w(v79, R([vdupq_n_u32(0); 1]));
					v133 = add64(v130, mul64(v131, splat64(4u64 as u64)));
					v134 = lda_u32(v133, v86);
					sta_u32(v133, v86, add_r(v134, splat(1u32 as u32)));
					v138 = add64(splat64(a0 as u64), mul64(v131, splat64(80u64 as u64)));
					v140 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v86, v79), 80), R([vdupq_n_u32(0); 1]));
					v141 = v140;
					v142 = and_r(v86, v141);
					v143 = any(&v142);
					if v143 {
						'b35: {
							v152 = fla((cx.fp as u64).wrapping_add(19968), 80);
							cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v79, 80), &v142, 80);
							v154 = fla((cx.fp as u64).wrapping_add(20028), 80);
							v155 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v157 = ceq_r(v155, splat(4294967295u32 as u32));
							v158 = and_r(v142, v157);
							v159 = bic_r(v142, v157);
							v160 = bsl_w(v158, splat64((0i64 as i64) as u64), v59);
							v161 = any(&v159);
							if v161 {
								v173 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v174 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v159, v152, v134, v173);
								v175 = bsl_w(v159, v174, v160);
								v178 = v175;
								break 'b35;
							} else {
								v178 = v160;
								break 'b35;
							}
						}
						v179 = bsl_w(v142, v178, v60);
						v181 = bsl_r(v142, ne64(v179, a2), v140);
						(v164, v165, v166) = (v181, v178, v179);
						break 'b29;
					} else {
						(v164, v165, v166) = (v140, v59, v60);
						break 'b29;
					}
				}
				v167 = v164;
				v168 = and_r(v86, v167);
				v169 = bic_r(v86, v168);
				v170 = bic_r(v169, v85);
				v171 = any(&v170);
				if v171 {
					v183 = i3def9f60d1b1076d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v170, a0, v79, a2, v134);
					v184 = v183;
					v185 = and_r(v170, v184);
					v186 = orr_r(v168, v185);
					v187 = bic_r(v170, v186);
					v188 = bic_r(v187, v85);
					v189 = any(&v188);
					if v189 {
						'b47: {
							if ((a3 != 0u64)) {
								(v200, v201) = (v188, 0u32);
								'l46: loop {
									'b52: {
										v202 = any(&v200);
										if v202 {
											v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v79), 80);
											v218 = clt_r(splat(v201 as u32), v216);
											v219 = and_r(v200, v218);
											v220 = any(&v219);
											if v220 {
												v223 = add_r(a4, v57);
												v224 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, v138, v134, splat(v201 as u32));
												i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, a3, v223, v201, v224);
												v226 = bic_r(v219, v85);
												v227 = any(&v226);
												if v227 {
													v230 = v201.wrapping_add(1u32);
													(v200, v201) = (v226, v230);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v204 = add_r(a4, v57);
									v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v207 = mul_r(splat(4u32 as u32), v204);
									{ let i = words1(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i281c055aa4d9e46a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v188, a3, v204, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v198 = bsl_r(v188, add_r(v57, splat(1u32 as u32)), v57);
						(v146, v147, v148) = (v198, v165, v166);
						break 'b23;
					} else {
						(v146, v147, v148) = (v57, v165, v166);
						break 'b23;
					}
				} else {
					(v146, v147, v148) = (v57, v165, v166);
					break 'b23;
				}
			} else {
				(v146, v147, v148) = (v57, v59, v60);
				break 'b23;
			}
		}
		v149 = bic_r(v55, v85);
		v150 = any(&v149);
		if v150 {
			(v55, v56, v57, v58, v59, v60) = (v149, v85, v146, v84, v147, v148);
			continue 'l4;
		} else {
			return v84;
		}
	}
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i506a99608f9ec221(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v34: R<1>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v164: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v166: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v167: R<1>;
	let mut v121: bool;
	let mut v134: u32;
	let mut v192: R<1>;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v198: bool;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v132: R<1>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v315: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v246: R<1>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v283: R<1>;
	let mut v288: R<2>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v27 = ceq_r(a5, splat(4294967295u32 as u32));
		v28 = and_r(v4, v27);
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v29, 0u32, splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v45 = any(&v36);
					if v45 {
						v53 = add64(a0, splat64(176u64 as u64));
						v54 = lda_u64(v53, v36);
						v58 = lda_u32(add64(v54, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
						v59 = bsl_r(v36, v58, v38);
						v60 = clt_r(splat(v37 as u32), v59);
						v63 = and_r(v60, clt_r(v39, splat(2u32 as u32)));
						v64 = and_r(v36, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = add64(a0, splat64(184u64 as u64));
								v69 = lda_u64(v68, v64);
								v70 = i992161e2b8aa0bb2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v64, v69, a2, splat(v37 as u32));
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v64, v72);
								v74 = any(&v73);
								if v74 {
									v77 = lda_u64(v53, v73);
									v82 = bsl_r(v73, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v37))) as u32)), v40);
									v85 = lda_u32(add64(v77, cat_w(v82, R([vdupq_n_u32(0); 1]))), v73);
									v87 = bsl_r(v73, cne_r(v85, splat(1u32 as u32)), v71);
									(v90, v91) = (v87, v82);
									break 'b14;
								} else {
									(v90, v91) = (v71, v40);
									break 'b14;
								}
							}
							'b22: {
								v92 = v90;
								v93 = and_r(v64, v92);
								v94 = bic_r(v64, v93);
								v95 = bic_r(v94, v28);
								v96 = any(&v95);
								if v96 {
									'b26: {
										v99 = ceq_r(v39, splat(0u32 as u32));
										v100 = and_r(v95, v99);
										v101 = bic_r(v95, v99);
										v102 = any(&v100);
										if v102 {
											v113 = bsl_r(v100, v70, v41);
											v114 = lda_u64(v68, v100);
											v115 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v100, a0, v114, a2, a3, splat(a4 as u32), splat(v37 as u32));
											v116 = bsl_w(v100, v115, v42);
											(v119, v120) = (v113, v116);
											break 'b26;
										} else {
											(v119, v120) = (v41, v42);
											break 'b26;
										}
									}
									'b35: {
										v121 = any(&v101);
										if v121 {
											v123 = bsl_r(v101, v70, v43);
											v124 = lda_u64(v68, v101);
											v125 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v101, a0, v124, a2, a3, splat(a4 as u32), splat(v37 as u32));
											v126 = bsl_w(v101, v125, v44);
											(v129, v130) = (v123, v126);
											break 'b35;
										} else {
											(v129, v130) = (v43, v44);
											break 'b35;
										}
									}
									v132 = bsl_r(v95, add_r(v39, splat(1u32 as u32)), v39);
									(v105, v106, v107, v108, v109) = (v132, v119, v120, v129, v130);
									break 'b22;
								} else {
									(v105, v106, v107, v108, v109) = (v39, v41, v42, v43, v44);
									break 'b22;
								}
							}
							v110 = bic_r(v64, v28);
							v111 = any(&v110);
							if v111 {
								v134 = v37.wrapping_add(1u32);
								(v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v110, v134, v59, v105, v91, v106, v107, v108, v109);
								continue 'l3;
							} else {
								(v47, v48, v49, v50, v51) = (v105, v106, v108, v107, v109);
								break 'b9;
							}
						} else {
							(v47, v48, v49, v50, v51) = (v39, v41, v43, v42, v44);
							break 'b9;
						}
					} else {
						(v47, v48, v49, v50, v51) = (v39, v41, v43, v42, v44);
						break 'b9;
					}
				}
				if v30 {
					v137 = fla((cx.fp as u64).wrapping_add(10752), 352);
					v138 = fla((cx.fp as u64).wrapping_add(22016), 352);
					i051c4c6dd11a2f04(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v29, a0, a5);
					v140 = fla((cx.fp as u64).wrapping_add(52736), 352);
					cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v29, 352);
					cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v29, 352);
					v143 = fla((cx.fp as u64).wrapping_add(11052), 352);
					{ let i = words1(iota(0)); stj_u32(v29, v47, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v145 = fla((cx.fp as u64).wrapping_add(11032), 352);
					v146 = cat_w(v48, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v29, orr_r(v146, shl64(cat_w(v49, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v151 = fla((cx.fp as u64).wrapping_add(11016), 352);
					{ let i = words1(iota(0)); stj_u64(v29, v50, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v153 = fla((cx.fp as u64).wrapping_add(11024), 352);
					{ let i = words1(iota(0)); stj_u64(v29, v51, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v155 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v29, v137);
					(v158, v159, v160, v161, v162, v163) = (v29, v155, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v164 = any(&v158);
							if v164 {
								v170 = cne_r(v159, splat(4294967295u32 as u32));
								v171 = and_r(v158, v170);
								v172 = any(&v171);
								if v172 {
									'b34: {
										v176 = cge_r(v159, v160);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v28);
										v180 = any(&v179);
										if v180 {
											(v192, v193, v194, v195, v196, v197) = (v179, 0u32, v161, splat(if true { u32::MAX } else { 0 }), v162, v163);
											'l33: loop {
												'b42: {
													v198 = any(&v192);
													if v198 {
														v208 = add64(a0, splat64(176u64 as u64));
														v209 = lda_u64(v208, v192);
														v213 = lda_u32(add64(v209, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v192);
														v214 = bsl_r(v192, v213, v194);
														v217 = and_r(clt_r(splat(v193 as u32), v214), v195);
														v218 = and_r(v192, v217);
														v219 = any(&v218);
														if v219 {
															'b45: {
																v226 = bsl_r(v218, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v193))) as u32)), v196);
																v227 = lda_u64(v208, v218);
																v230 = lda_u32(add64(v227, cat_w(v226, R([vdupq_n_u32(0); 1]))), v218);
																v232 = ceq_r(v230, splat(3u32 as u32));
																v233 = and_r(v218, v232);
																v234 = bic_r(v218, v232);
																v235 = any(&v233);
																if v235 {
																	v238 = add64(a0, splat64(184u64 as u64));
																	v239 = lda_u64(v238, v233);
																	v240 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v233, a0, v239, a2, a5, v159, splat(v193 as u32));
																	v241 = lda_u64(v238, v233);
																	v242 = lda_u64(v208, v233);
																	v246 = lda_u32(add64(v242, cat_w(add_r(v226, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v233);
																	v249 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v233, a0, v241, a2, a5, v159, and_r(R(core::array::from_fn(|r| vshlq_u32(v246.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v251 = bsl_r(v233, eq64(v240, v249), v195);
																	v254 = v251;
																	break 'b45;
																} else {
																	v254 = v195;
																	break 'b45;
																}
															}
															'b50: {
																v255 = any(&v234);
																if v255 {
																	'b51: {
																		v257 = ceq_r(v230, splat(4u32 as u32));
																		v260 = orr_r(v257, ceq_r(v230, splat(5u32 as u32)));
																		v261 = and_r(v234, v260);
																		v262 = bic_r(v234, v260);
																		v263 = any(&v261);
																		if v263 {
																			v272 = lda_u64(add64(a0, splat64(184u64 as u64)), v261);
																			v273 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v261, a0, v272, a2, a5, v159, splat(v193 as u32));
																			v274 = lda_u64(v208, v261);
																			v278 = lda_u32(add64(v274, cat_w(add_r(v226, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v261);
																			v279 = cat_w(v278, R([vdupq_n_u32(0); 1]));
																			v283 = lda_u32(add64(v274, cat_w(add_r(v226, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v261);
																			v288 = bsl_w(v261, orr_r(v279, shl64(cat_w(v283, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v197);
																			v290 = bsl_r(v261, eq64(v273, v288), v254);
																			(v293, v294) = (v290, v288);
																			break 'b51;
																		} else {
																			(v293, v294) = (v254, v197);
																			break 'b51;
																		}
																	}
																	v295 = any(&v262);
																	if v295 {
																		v298 = ceq_r(v230, splat(1u32 as u32));
																		v299 = and_r(v262, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v299, a0, v304, a2, a5, v159, splat(v193 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v299, a0, v306, a2, a3, splat(a4 as u32), splat(v193 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v293);
																			(v266, v267) = (v309, v294);
																			break 'b50;
																		} else {
																			(v266, v267) = (v293, v294);
																			break 'b50;
																		}
																	} else {
																		(v266, v267) = (v293, v294);
																		break 'b50;
																	}
																} else {
																	(v266, v267) = (v254, v197);
																	break 'b50;
																}
															}
															v268 = bic_r(v218, v28);
															v269 = any(&v268);
															if v269 {
																v312 = v193.wrapping_add(1u32);
																(v192, v193, v194, v195, v196, v197) = (v268, v312, v214, v266, v226, v267);
																continue 'l33;
															} else {
																(v200, v201, v202, v203) = (v266, v214, v226, v267);
																break 'b42;
															}
														} else {
															(v200, v201, v202, v203) = (v195, v214, v196, v197);
															break 'b42;
														}
													} else {
														(v200, v201, v202, v203) = (v195, v194, v196, v197);
														break 'b42;
													}
												}
												v204 = v200;
												v205 = and_r(v179, v204);
												v206 = bsl_r(v205, v159, v160);
												(v185, v186, v187, v188) = (v206, v201, v202, v203);
												break 'b34;
											}
										} else {
											(v185, v186, v187, v188) = (v160, v161, v162, v163);
											break 'b34;
										}
									}
									v189 = bic_r(v171, v28);
									v190 = any(&v189);
									if v190 {
										v315 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v189, v137);
										(v158, v159, v160, v161, v162, v163) = (v189, v315, v185, v186, v187, v188);
										continue 'l15;
									} else {
										v166 = v185;
										break 'b25;
									}
								} else {
									v166 = v160;
									break 'b25;
								}
							} else {
								v166 = v160;
								break 'b25;
							}
						}
						v167 = bsl_r(v29, v166, splat(4294967295u32 as u32));
						v34 = v167;
						break 'b4;
					}
				} else {
					v34 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v34 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v34;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i507884182386ee3c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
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
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v119 = v67.wrapping_add(8u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v120);
				v123 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, ((v123 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v121, v125);
				v127 = (((v119 as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v127);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v58, v129);
				v132 = (((v130.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v128, v132);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50792a60a1bdc6ba(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v10 = add64(a0, splat64(176u64 as u64));
		v11 = lda_u64(v10, v1);
		v14 = lda_u32(add64(v11, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = lda_u64(v10, v17);
			v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v17);
			v26 = i062f90597b41abd3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v17, a0, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v18);
		if v30 {
			v32 = lda_u64(v10, v18);
			v36 = lda_u32(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v37 = cat_w(v36, R([vdupq_n_u32(0); 1]));
			v41 = lda_u32(add64(v32, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v46 = bsl_w(v18, orr_r(v37, shl64(cat_w(v41, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v29;
			break 'b6;
		}
	}
	return v49;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50b85ae37046307f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c3e2c5a8792790(cx: Cx) {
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
	i2c8da1758e84ade2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51379a38e5cf8320(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v63 = i506a99608f9ec221(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = i506a99608f9ec221(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, splat(a3 as u32)), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51aac000fef2f7d1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v26 = and_r(v23, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52f1e1b1defc0b4c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v82: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v187: R<1>;
	let mut v167: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v214: u32;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v227: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v246: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			sta_u32(add64(a2, splat64((((v50 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
			v55 = any(&v24);
			if v55 {
				v82 = v50.wrapping_add(1u32);
				if v55 {
					if ((v82 < 34u32)) {
						v50 = v82;
						continue 'l1;
					} else {
						v57 = v82;
						break 'b6;
					}
				} else {
					v57 = v82;
					break 'b6;
				}
			} else {
				v57 = v50;
				break 'b6;
			}
		}
		'b11: {
			v58 = add64(a2, splat64(4u64 as u64));
			v60 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
			sta_u32(v58, v24, v60);
			sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
			sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
			v66 = add64(a2, splat64(92u64 as u64));
			v68 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
			sta_u32(v66, v24, v68);
			v70 = add64(a2, splat64(100u64 as u64));
			v72 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
			sta_u32(v70, v24, add_r(v72, splat(1u32 as u32)));
			v76 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
			v77 = ceq_r(v76, splat(1414548820u32 as u32));
			v78 = v77;
			v79 = and_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v91 = lda_u32(add64(a0, splat64(4u64 as u64)), v79);
				v93 = bsl_r(v79, ceq_r(v91, splat(927092801u32 as u32)), v77);
				v96 = v93;
				break 'b11;
			} else {
				v96 = v77;
				break 'b11;
			}
		}
		'b14: {
			v97 = v96;
			v98 = and_r(v24, v97);
			v99 = bic_r(v24, v97);
			v100 = any(&v98);
			if v100 {
				v102 = add64(a0, splat64(60u64 as u64));
				v103 = lda_u32(v102, v98);
				v104 = ceq_r(v103, splat(1u32 as u32));
				sta_u32(add64(a2, splat64(12u64 as u64)), v98, splat(17u32 as u32));
				v107 = add64(a2, splat64(20u64 as u64));
				v109 = lda_u32(add64(a0, splat64(32u64 as u64)), v98);
				sta_u32(v107, v98, v109);
				v111 = add64(a2, splat64(24u64 as u64));
				v113 = lda_u32(add64(a0, splat64(36u64 as u64)), v98);
				sta_u32(v111, v98, v113);
				v115 = add64(a2, splat64(28u64 as u64));
				v117 = lda_u32(add64(a0, splat64(56u64 as u64)), v98);
				sta_u32(v115, v98, v117);
				v119 = add64(a2, splat64(32u64 as u64));
				v120 = lda_u32(v102, v98);
				sta_u32(v119, v98, v120);
				v122 = add64(a2, splat64(36u64 as u64));
				v124 = lda_u32(add64(a0, splat64(64u64 as u64)), v98);
				sta_u32(v122, v98, v124);
				v126 = add64(a2, splat64(40u64 as u64));
				v127 = v104;
				v128 = bic_r(v98, v127);
				sta_u32(v126, v98, bsl_r(v128, splat(15u32 as u32), splat(12u32 as u32)));
				v131 = add64(a2, splat64(44u64 as u64));
				sta_u32(v131, v98, bsl_r(v128, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
				v134 = add64(a2, splat64(96u64 as u64));
				v136 = lda_u32(add64(a0, splat64(40u64 as u64)), v98);
				sta_u32(v134, v98, v136);
				v139 = lda_u32(add64(a0, splat64(48u64 as u64)), v98);
				v140 = bsl_r(v98, v139, splat(v57 as u32));
				v143 = v140;
				break 'b14;
			} else {
				v143 = splat(v57 as u32);
				break 'b14;
			}
		}
		'b19: {
			v144 = any(&v99);
			if v144 {
				'b21: {
					v147 = lda_u8(add64(a0, splat64(36u64 as u64)), v99);
					v148 = v147;
					v150 = lda_u8(add64(a0, splat64(37u64 as u64)), v99);
					v151 = v150;
					v153 = lda_u8(add64(a0, splat64(38u64 as u64)), v99);
					v154 = v153;
					v156 = orr_r(v148, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
					v158 = orr_r(v156, R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v160 = lda_u8(add64(a0, splat64(10u64 as u64)), v99);
					v163 = orr_r(v158, R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
					if v144 {
						(v175, v176) = (0u32, v163);
						'l20: loop {
							v180 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v175) as u64)) as u64)), v99);
							v181 = v180;
							v183 = 16u32.wrapping_add(4u32.wrapping_mul(v175));
							v185 = orr_r(v176, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((v183 as u32) % 32) as i32))))));
							if v144 {
								v214 = v175.wrapping_add(1u32);
								if v144 {
									if ((v214 < 4u32)) {
										(v175, v176) = (v214, v185);
										continue 'l20;
									} else {
										v187 = v185;
										break 'b21;
									}
								} else {
									v187 = v185;
									break 'b21;
								}
							} else {
								v187 = v185;
								break 'b21;
							}
						}
					} else {
						v187 = v163;
						break 'b21;
					}
				}
				'b32: {
					sta_u32(add64(a2, splat64(12u64 as u64)), v99, splat(16u32 as u32));
					sta_u32(add64(a2, splat64(16u64 as u64)), v99, v187);
					v192 = add64(a2, splat64(20u64 as u64));
					v194 = lda_u32(add64(a0, splat64(44u64 as u64)), v99);
					sta_u32(v192, v99, v194);
					sta_u32(add64(a2, splat64(24u64 as u64)), v99, splat(1u32 as u32));
					v198 = add64(a2, splat64(28u64 as u64));
					v199 = add_r(splat(1u32 as u32), v148);
					sta_u32(v198, v99, v199);
					v201 = add64(a2, splat64(32u64 as u64));
					v202 = add_r(v199, v151);
					sta_u32(v201, v99, v202);
					v204 = add64(a2, splat64(36u64 as u64));
					sta_u32(v204, v99, add_r(v202, v154));
					v207 = add64(a2, splat64(40u64 as u64));
					v209 = lda_u32(add64(a0, splat64(40u64 as u64)), v99);
					sta_u32(v207, v99, v209);
					if v144 {
						(v222, v223) = (0u32, splat(v29 as u32));
						'l31: loop {
							v227 = add64(a2, splat64((((11u32.wrapping_add(v222) as u64)).wrapping_mul(4u64)) as u64));
							v232 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v222)) as u64)) as u64)), v99);
							v233 = bsl_r(v99, v232, v223);
							sta_u32(v227, v99, v233);
							if v144 {
								v246 = v222.wrapping_add(1u32);
								if v144 {
									if ((v246 < 8u32)) {
										(v222, v223) = (v246, v233);
										continue 'l31;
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
				}
				v236 = add64(a2, splat64(96u64 as u64));
				v238 = lda_u32(add64(a0, splat64(80u64 as u64)), v99);
				sta_u32(v236, v99, v238);
				v241 = lda_u32(add64(a0, splat64(84u64 as u64)), v99);
				v242 = bsl_r(v99, v241, v143);
				v166 = v242;
				break 'b19;
			} else {
				v166 = v143;
				break 'b19;
			}
		}
		'b28: {
			v167 = add64(a2, splat64(120u64 as u64));
			v170 = lt64(cat_w(v166, R([vdupq_n_u32(0); 1])), a1);
			v171 = and_r(v24, v170);
			v172 = bic_r(v24, v170);
			v173 = any(&v171);
			if v173 {
				v256 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v166, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
				v259 = v256;
				break 'b28;
			} else {
				v259 = splat(v29 as u32);
				break 'b28;
			}
		}
		sta_u32(v167, v24, bsl_r(v172, splat(0u32 as u32), v259));
		return ;
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i533dd6da0993f763(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: u32) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(6912), 352);
	i6a56f8b98b000119(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, splat64(v21 as u64), splat(a4 as u32));
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
	v26 = fla((cx.fp as u64).wrapping_add(18432), 352);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5340ab61083355c1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i534a883503425074(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v13, v16, a1, splat(a2 as u32));
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((cx.fp as u64).wrapping_add(7680), 80);
				v26 = fla((cx.fp as u64).wrapping_add(7168), 4);
				v27 = fla((cx.fp as u64).wrapping_add(7424), 1);
				v28 = fla((cx.fp as u64).wrapping_add(10240), 80);
				i593124868f751e17(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, a1, v26, v27);
				v30 = fla((cx.fp as u64).wrapping_add(29184), 80);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29184), &v22, 80);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v22, 80);
				v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(192u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
					v45 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v43, v44);
					v46 = fla((cx.fp as u64).wrapping_add(19712), 80);
					i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v45);
					v48 = fla((cx.fp as u64).wrapping_add(31744), 80);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v35, 80);
					v50 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, v46, v44, splat(a2 as u32));
					v53 = v50;
					break 'b9;
				} else {
					v53 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v54 = any(&v36);
				if v54 {
					v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
					v57 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v25, v56, splat(a2 as u32));
					v58 = bsl_w(v36, v57, v53);
					v61 = v58;
					break 'b12;
				} else {
					v61 = v53;
					break 'b12;
				}
			}
			v62 = bsl_w(v22, v61, v21);
			v40 = v62;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5368c6f01c9d6526(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i90bf819ab7ad78fc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `choice_const`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i536af5502c4a53f5(cx: Cx, k: R<1>, a0: u32, a1: i64) {
	let mut v3: R<1>;
	let mut v17: u64;
	v3 = k;
	v17 = (cx.fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `change_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i536bd470a8eff99b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v3 = k;
		v13 = (((a2.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53b4adccfd610777(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v107: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v102: u32;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v94: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v196: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v157: i64;
	let mut v159: R<1>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v185: u32;
	let mut v221: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v177: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v266: R<1>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v291: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v283: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, 0u32, splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(splat(v24 as u32), a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					'b12: {
						if v39 {
							(v44, v45, v46, v47, v48) = (v38, splat(if true { u32::MAX } else { 0 }), 0u32, v25, v26);
							'l11: loop {
								'b23: {
									v49 = v45;
									v50 = and_r(v44, v49);
									v51 = any(&v50);
									if v51 {
										v67 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v68 = 8u32.wrapping_mul(v46);
										v72 = (((a1.wrapping_add(((v67.wrapping_add(v68) as u64))) as u64)) as *const u64).read_unaligned();
										v74 = bsl_w(v50, splat64(((v72 as i64)) as u64), v47);
										v77 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v68 as u32));
										v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v77), 1);
										v82 = bsl_w(v50, v80, v48);
										v84 = bsl_r(v50, eq64(v74, v82), v45);
										(v87, v88, v89) = (v84, v74, v82);
										break 'b23;
									} else {
										(v87, v88, v89) = (v45, v47, v48);
										break 'b23;
									}
								}
								v90 = bsl_r(v44, v87, v45);
								v91 = bic_r(v44, v27);
								v92 = any(&v91);
								if v92 {
									v94 = v46.wrapping_add(1u32);
									if v92 {
										if ((v94 < 4u32)) {
											(v44, v45, v46, v47, v48) = (v91, v90, v94, v88, v89);
											continue 'l11;
										} else {
											(v53, v54, v55) = (v90, v88, v89);
											break 'b12;
										}
									} else {
										(v53, v54, v55) = (v90, v88, v89);
										break 'b12;
									}
								} else {
									(v53, v54, v55) = (v90, v88, v89);
									break 'b12;
								}
							}
						} else {
							(v53, v54, v55) = (splat(if true { u32::MAX } else { 0 }), v25, v26);
							break 'b12;
						}
					}
					v56 = bic_r(v38, v27);
					v57 = v53;
					v58 = and_r(v56, v57);
					v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v28);
					v60 = orr_r(v27, v58);
					v61 = bic_r(v38, v60);
					v62 = any(&v61);
					if v62 {
						v102 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28) = (v61, v102, v54, v55, v60, v59);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v59);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b15: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				'b22: {
					if v34 {
						if ((0u32 < a3)) {
							(v109, v110, v111, v112, v113, v114) = (v33, 0u32, splat(v20 as u32), splat64(v19 as u64), v31, v32);
							'l24: loop {
								'b36: {
									v116 = (((base_on(&v109, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v122 = (((base_on(&v109, (a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v110) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v123 = bsl_r(v109, splat(v122 as u32), v111);
									v124 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v123.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v125 = any(&v109);
									if v125 {
										(v137, v138, v139, v140) = (v109, v124, 0u32, v112);
										'l35: loop {
											'b46: {
												v141 = v138;
												v142 = and_r(v137, v141);
												v143 = any(&v142);
												if v143 {
													v157 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v142, a2, v110, v139);
													v159 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v160 = 8u32.wrapping_mul(v139);
													v161 = add_r(v159, splat(v160 as u32));
													v164 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v142, v161), 1);
													v166 = bsl_w(v142, v164, v140);
													v168 = bsl_r(v142, eq64(splat64(v157 as u64), v166), v138);
													(v171, v172) = (v168, v166);
													break 'b46;
												} else {
													(v171, v172) = (v138, v140);
													break 'b46;
												}
											}
											v173 = bsl_r(v137, v171, v138);
											v174 = bic_r(v137, v113);
											v175 = any(&v174);
											if v175 {
												v177 = v139.wrapping_add(1u32);
												if v175 {
													if ((v177 < 4u32)) {
														(v137, v138, v139, v140) = (v174, v173, v177, v172);
														continue 'l35;
													} else {
														(v145, v146) = (v173, v172);
														break 'b36;
													}
												} else {
													(v145, v146) = (v173, v172);
													break 'b36;
												}
											} else {
												(v145, v146) = (v173, v172);
												break 'b36;
											}
										}
									} else {
										(v145, v146) = (v124, v112);
										break 'b36;
									}
								}
								v147 = bic_r(v109, v113);
								v148 = v145;
								v149 = and_r(v147, v148);
								v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v114);
								v151 = orr_r(v113, v149);
								v152 = bic_r(v109, v151);
								v153 = any(&v152);
								if v153 {
									v185 = v110.wrapping_add(1u32);
									if v153 {
										if ((v185 < a3)) {
											(v109, v110, v111, v112, v113, v114) = (v152, v185, v123, v146, v151, v150);
											continue 'l24;
										} else {
											(v127, v128) = (v151, v150);
											break 'b22;
										}
									} else {
										(v127, v128) = (v151, v150);
										break 'b22;
									}
								} else {
									(v127, v128) = (v151, v150);
									break 'b22;
								}
							}
						} else {
							(v127, v128) = (v31, v32);
							break 'b22;
						}
					} else {
						(v127, v128) = (v31, v32);
						break 'b22;
					}
				}
				v129 = bic_r(v33, v127);
				v130 = any(&v129);
				if v130 {
					if ((a4 == 4294967295u32)) {
						v196 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v128);
						v107 = v196;
						break 'b15;
					} else {
						if v130 {
							v199 = fla((cx.fp as u64).wrapping_add(6912), 352);
							v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v202 = add_r(v201, splat(0u32 as u32));
							v205 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v129, v202), 1);
							v206 = v205;
							v207 = fla((cx.fp as u64).wrapping_add(18176), 352);
							i0c01ab3a37476cc7(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v129, a0, splat(a4 as u32), 0u32, v206);
							v209 = fla((cx.fp as u64).wrapping_add(59904), 352);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v129, 352);
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v129, 352);
							v212 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v129, v199);
							(v215, v216, v217, v218, v219, v220) = (v129, v212, splat64(v19 as u64), splat64(v19 as u64), v127, v128);
							'l45: loop {
								'b57: {
									v221 = any(&v215);
									if v221 {
										v229 = cne_r(v216, splat(4294967295u32 as u32));
										v230 = and_r(v215, v229);
										v231 = any(&v230);
										if v231 {
											'b65: {
												if v231 {
													(v236, v237, v238, v239, v240) = (v230, splat(if true { u32::MAX } else { 0 }), 1u32, v217, v218);
													'l64: loop {
														'b70: {
															v241 = v237;
															v242 = and_r(v236, v241);
															v243 = any(&v242);
															if v243 {
																v258 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, a0, a4, v216);
																v259 = fla((cx.fp as u64).wrapping_add(37120), 80);
																if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, a0, v258);
																v261 = fla((cx.fp as u64).wrapping_add(49152), 80);
																cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(49152), &v242, 80);
																v263 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v242, v259, v216, splat(v238 as u32));
																v264 = bsl_w(v242, v263, v239);
																v265 = 8u32.wrapping_mul(v238);
																v266 = add_r(v201, splat(v265 as u32));
																v269 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v266), 1);
																v271 = bsl_w(v242, v269, v240);
																v273 = bsl_r(v242, eq64(v264, v271), v237);
																(v276, v277, v278) = (v273, v264, v271);
																break 'b70;
															} else {
																(v276, v277, v278) = (v237, v239, v240);
																break 'b70;
															}
														}
														v279 = bsl_r(v236, v276, v237);
														v280 = bic_r(v236, v219);
														v281 = any(&v280);
														if v281 {
															v283 = v238.wrapping_add(1u32);
															if v281 {
																if ((v283 < 4u32)) {
																	(v236, v237, v238, v239, v240) = (v280, v279, v283, v277, v278);
																	continue 'l64;
																} else {
																	(v245, v246, v247) = (v279, v277, v278);
																	break 'b65;
																}
															} else {
																(v245, v246, v247) = (v279, v277, v278);
																break 'b65;
															}
														} else {
															(v245, v246, v247) = (v279, v277, v278);
															break 'b65;
														}
													}
												} else {
													(v245, v246, v247) = (splat(if true { u32::MAX } else { 0 }), v217, v218);
													break 'b65;
												}
											}
											v248 = bic_r(v230, v219);
											v249 = v245;
											v250 = and_r(v248, v249);
											v251 = bsl_r(v250, splat(if false { u32::MAX } else { 0 }), v220);
											v252 = orr_r(v219, v250);
											v253 = bic_r(v230, v252);
											v254 = any(&v253);
											if v254 {
												v291 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v253, v199);
												(v215, v216, v217, v218, v219, v220) = (v253, v291, v246, v247, v252, v251);
												continue 'l45;
											} else {
												(v223, v224) = (v252, v251);
												break 'b57;
											}
										} else {
											(v223, v224) = (v219, v220);
											break 'b57;
										}
									} else {
										(v223, v224) = (v219, v220);
										break 'b57;
									}
								}
								v225 = bic_r(v129, v223);
								v226 = bsl_r(v225, splat(if true { u32::MAX } else { 0 }), v224);
								v107 = v226;
								break 'b15;
							}
						} else {
							v107 = v128;
							break 'b15;
						}
					}
				} else {
					v107 = v128;
					break 'b15;
				}
			} else {
				v107 = v32;
				break 'b15;
			}
		}
		return v107;
	}
}

/// `delta_tab`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53bbbc8408bdf8c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	v0 = k;
	v25 = (cx.fp as u64).wrapping_add(5632);
	v26 = v25.wrapping_add(8u64);
	v27 = (cx.fp as u64).wrapping_add(11264);
	i4a45b1a36411de31(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21);
	v29 = (cx.fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (cx.fp as u64).wrapping_add(16896);
	v33 = v32.wrapping_add(8u64);
	core::ptr::copy((v26 as u64) as *const u8, (v33 as u64) as *mut u8, 168);
	(((v32.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53bfca4ed7530c81(cx: Cx) {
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
	i9af0904997c7ac9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_names`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53edb0dda580bf82(cx: Cx) {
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
	ic114e940619730ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54015cb367c8a084(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = i3f9fc8ac75cf5e29(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, splat(a2 as u32), splat(a5 as u32));
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, splat64(a0 as u64), splat(a3 as u32), splat(a4 as u32));
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, splat64(a0 as u64), v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v48 = add64(v45, splat64(v47 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, splat64(a0 as u64), splat(a3 as u32), splat(a4 as u32));
						v51 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, splat64(a0 as u64), v50);
						v53 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v51, splat(a4 as u32), splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let i = words1(iota(0)); stj_u64(v36, v56, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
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
				} else {
					break 'b10;
				}
			}
			v65 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v66 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v67 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v68 = icdc77606e90a683c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), splat(v65 as u32), v66, v67);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 1]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v88 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v74, a0, v87);
				v89 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v90 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v94 = lda_u32(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 1])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

