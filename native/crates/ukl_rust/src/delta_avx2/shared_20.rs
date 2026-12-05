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

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fffa25c3686095d(cx: Cx) {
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
	i04181ebd53352663(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50165054af111e37(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v130: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v186: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v196: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v210: R<1>;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = v88.wrapping_add(360u64);
			v90 = (((v89 as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v11, v110);
			v112 = bic_r(v11, v111);
			v113 = any(&v112);
			if v113 {
				'b12: {
					v116 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v117 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v112, v63, v116);
					v119 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v112, v63, v119);
					v122 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v112, v63, v122);
					v125 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v112, v63, v125);
					v128 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v80 as u64)) as *const u32).read_unaligned();
					v130 = i49762a983e4dd470(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v112, v123, v126, v117, v103, v129, v128);
					v131 = v117.wrapping_add(324u64);
					v132 = (((v131 as u64)) as *const u32).read_unaligned();
					v136 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v132 as u32), v103), splat(3u32 as u32))));
					v138 = add64(splat64(v117 as u64), cat_w(v136, R([vdupq_n_u32(0); 1])));
					v139 = cne_r(v130, splat(4294967295u32 as u32));
					v141 = and_r(v139, cne_r(v130, splat(4294967294u32 as u32)));
					v143 = and_r(v141, cne_r(v130, splat(4294967293u32 as u32)));
					v146 = and_r(v143, cne_r(v130, splat(4294967292u32 as u32)));
					v147 = bic_r(v112, v146);
					{ let i = words1(v136); stj_u32(v112, bsl_r(v147, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v151 = ceq_r(v130, splat(4294967294u32 as u32));
					v152 = and_r(v112, v151);
					v153 = bic_r(v112, v151);
					v154 = any(&v152);
					if v154 {
						v157 = fla((cx.fp as u64).wrapping_add(21504), 48);
						v159 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v152, v63, v159);
						v161 = (cx.fp as u64).wrapping_add(23040);
						i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v152, v77, v120, v160, 5u32, v128, 2u32);
						v163 = (cx.fp as u64).wrapping_add(28672);
						core::ptr::copy((v163 as u64) as *const u8, (v161 as u64) as *mut u8, 48);
						cpy(at((cx.fp as u64).wrapping_add(21504), iota(0), 48), [(v161 as u64); 8], &v152, 48);
						v166 = v120.wrapping_add(448u64);
						v167 = (((v131 as u64)) as *const u32).read_unaligned();
						v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v103), splat(1u32 as u32))));
						v174 = ld_u32((0u64.wrapping_add((v117 as u64))) as *const u8, ix_on(v152, v171), 1);
						v177 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32)));
						v179 = add64(splat64(v166 as u64), cat_w(v177, R([vdupq_n_u32(0); 1])));
						v180 = i1809d01a15217bbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v152, v63, v123, v126, v157, v117, v103);
						{ let a = at(0u64.wrapping_add((v166 as u64)), v177, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v180)))); let ys = [0; 8]; let b = bits(&v152); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v186 = any(&v153);
				if v186 {
					'b17: {
						v189 = ceq_r(v130, splat(4294967293u32 as u32));
						v190 = and_r(v153, v189);
						v191 = bic_r(v153, v189);
						v192 = any(&v190);
						if v192 {
							{ let a = [(v120.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v190); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							(((v89 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v201 = any(&v191);
					if v201 {
						v204 = ceq_r(v130, splat(4294967292u32 as u32));
						v205 = and_r(v191, v204);
						v206 = any(&v205);
						if v206 {
							{ let a = [(v120.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v205); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							(((v89 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
				return ;
			}
		}
	}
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

/// `wv_xprobe`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50ac238038aa5743(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v139: u32;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	v2 = k;
	v9 = 0u32;
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v2, 0u32, splat(v9 as u32), splat(0u32 as u32), splat(v9 as u32), splat(if v18 { u32::MAX } else { 0 }), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v34 = any(&v24);
			if v34 {
				v62 = add_r(a2, splat(8u32 as u32));
				v65 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v62), 1);
				v66 = bsl_r(v24, v65, v26);
				v67 = clt_r(splat(v25 as u32), v66);
				v70 = and_r(v67, clt_r(v27, splat(2u32 as u32)));
				v71 = and_r(v24, v70);
				v72 = any(&v71);
				if v72 {
					'b9: {
						v79 = bsl_r(v71, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25))) as u32)), v28);
						v80 = i3bfbde7394f18a85(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v71, v22, a3, v25);
						v81 = ceq_r(v80, splat(4294967295u32 as u32));
						v82 = v81;
						v83 = bic_r(v71, v82);
						v84 = any(&v83);
						if v84 {
							v89 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v83, v79), 1);
							v90 = ceq_r(v89, splat(2u32 as u32));
							v92 = orr_r(v90, ceq_r(v89, splat(4u32 as u32)));
							v95 = bsl_r(v83, orr_r(v92, ceq_r(v89, splat(5u32 as u32))), v29);
							v97 = bsl_r(v83, ceq_r(v95, R([vdupq_n_u32(0); 1])), v81);
							(v100, v101) = (v97, v95);
							break 'b9;
						} else {
							(v100, v101) = (v81, v29);
							break 'b9;
						}
					}
					'b14: {
						v102 = v100;
						v103 = and_r(v71, v102);
						v104 = bic_r(v71, v103);
						v105 = any(&v104);
						if v105 {
							'b15: {
								v108 = ceq_r(v27, splat(0u32 as u32));
								v109 = and_r(v104, v108);
								v110 = bic_r(v104, v108);
								v111 = any(&v109);
								if v111 {
									v120 = bsl_r(v109, v80, v30);
									v121 = i19b8698db9075fd7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v109, a0, a1, v79);
									v122 = bsl_w(v109, v121, v31);
									(v125, v126) = (v120, v122);
									break 'b15;
								} else {
									(v125, v126) = (v30, v31);
									break 'b15;
								}
							}
							'b20: {
								v127 = any(&v110);
								if v127 {
									v129 = bsl_r(v110, v80, v32);
									v130 = i19b8698db9075fd7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v110, a0, a1, v79);
									v131 = bsl_w(v110, v130, v33);
									(v134, v135) = (v129, v131);
									break 'b20;
								} else {
									(v134, v135) = (v32, v33);
									break 'b20;
								}
							}
							v137 = bsl_r(v104, add_r(v27, splat(1u32 as u32)), v27);
							(v114, v115, v116, v117, v118) = (v137, v125, v126, v134, v135);
							break 'b14;
						} else {
							(v114, v115, v116, v117, v118) = (v27, v30, v31, v32, v33);
							break 'b14;
						}
					}
					if v72 {
						v139 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v71, v139, v66, v114, v79, v101, v115, v116, v117, v118);
						continue 'l1;
					} else {
						(v36, v37, v38, v39, v40) = (v114, v115, v117, v116, v118);
						break 'b6;
					}
				} else {
					(v36, v37, v38, v39, v40) = (v27, v30, v32, v31, v33);
					break 'b6;
				}
			} else {
				(v36, v37, v38, v39, v40) = (v27, v30, v32, v31, v33);
				break 'b6;
			}
		}
		v41 = fla((cx.fp as u64).wrapping_add(10240), 352);
		v42 = fla((cx.fp as u64).wrapping_add(21504), 352);
		i6c8d5584fb62984f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v2, a0, a4);
		v44 = fla((cx.fp as u64).wrapping_add(61440), 352);
		cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(61440), &v2, 352);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v2, 352);
		v47 = fla((cx.fp as u64).wrapping_add(10540), 352);
		{ let i = words1(iota(0)); stj_u32(v2, v36, |j| (((cx.fp as u64).wrapping_add(10540)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(10520), 352);
		v50 = cat_w(v37, R([vdupq_n_u32(0); 1]));
		{ let i = words1(iota(0)); stj_u64(v2, orr_r(v50, shl64(cat_w(v38, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(10520)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v55 = fla((cx.fp as u64).wrapping_add(10504), 352);
		{ let i = words1(iota(0)); stj_u64(v2, v39, |j| (((cx.fp as u64).wrapping_add(10504)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v57 = fla((cx.fp as u64).wrapping_add(10512), 352);
		{ let i = words1(iota(0)); stj_u64(v2, v40, |j| (((cx.fp as u64).wrapping_add(10512)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
		v59 = fla((cx.fp as u64).wrapping_add(32768), 352);
		cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(10240), &v2, 352);
		return ;
	}
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50ad72e1a10d95e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u64;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v171: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v187: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: R<1>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v96 = (cx.fp as u64).wrapping_add(19712);
			v97 = v72.wrapping_add(24u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, v58, v98);
			v101 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v102 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, v58, v101);
			v104 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v107 = (cx.fp as u64).wrapping_add(21248);
			i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, v72, v99, v102, 8u32, v104, v106);
			v109 = (cx.fp as u64).wrapping_add(28160);
			core::ptr::copy((v109 as u64) as *const u8, (v107 as u64) as *mut u8, 48);
			core::ptr::copy((v107 as u64) as *const u8, (v96 as u64) as *mut u8, 48);
			v114 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v119 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v10, v121);
			v123 = bic_r(v10, v122);
			v124 = any(&v123);
			if v124 {
				v127 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v123, v58, v127);
				v130 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v123, v58, v130);
				v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v137 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v133 as u32), v114), splat(3u32 as u32))));
				v140 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v123, v137), 1);
				v141 = (((v75 as u64)) as *const u32).read_unaligned();
				v144 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v145 = and_r(v123, v144);
				v146 = orr_r(v122, v145);
				v147 = bic_r(v123, v146);
				v148 = any(&v147);
				if v148 {
					v151 = v72.wrapping_add(20u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v147, v58, v152);
					v154 = ieefdbdf2e071fce6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v147, v128, v153, v131, v114, v141, 3u32);
					v156 = ceq_r(v154, splat(4294967295u32 as u32));
					v157 = and_r(v147, v156);
					v158 = orr_r(v146, v157);
					v159 = bic_r(v147, v158);
					v160 = any(&v159);
					if v160 {
						'b16: {
							v163 = i472e3da6c54709c7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v159, v128, v131, v114, v141);
							v164 = v163;
							v165 = and_r(v159, v164);
							v166 = bic_r(v159, v164);
							v167 = any(&v165);
							if v167 {
								v171 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v165, v58, v171);
								v174 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v165, v58, v174);
								v176 = (((v151 as u64)) as *const u32).read_unaligned();
								v177 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v165, v58, v176);
								v178 = (((v97 as u64)) as *const u32).read_unaligned();
								v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v165, v58, v178);
								v181 = (((v72.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v165, v58, v181);
								v184 = ie94cb201cc87f1a8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v165, v58, v128, v172, v175, v177, v179, v96, v131, v114, v154, 3u32, v182, and_r(v140, splat(268435455u32 as u32)));
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v187 = any(&v166);
						if v187 {
							v190 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v58, v190);
							v193 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v194 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v58, v193);
							v195 = (((v151 as u64)) as *const u32).read_unaligned();
							v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v58, v195);
							v197 = (((v97 as u64)) as *const u32).read_unaligned();
							v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v58, v197);
							v200 = (((v72.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v58, v200);
							v203 = ie94cb201cc87f1a8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, v58, v128, v191, v194, v196, v198, v96, v131, v114, v154, 3u32, v201, and_r(v140, splat(268435455u32 as u32)));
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
				return ;
			}
		}
	}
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

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i512bc50670b7dc81(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(a6, a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, a1, a5, v20, a4, v24, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5182c0fcf823faa6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v135: u64;
	let mut v136: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u64;
	let mut v159: u32;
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
	v36 = k;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (cx.fp as u64).wrapping_add(7936);
	v82 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v84 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v88 = (((v82.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v89 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v89 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v93 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v89);
			v97 = a1.wrapping_add((((v89.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v100 = a2.wrapping_add(((v89.wrapping_mul(v79) as u64)));
			v106 = ((v89.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = a4.wrapping_add(v106);
			v108 = a5.wrapping_add(v106);
			v110 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v111 = (v110 != 0u32);
			if v111 {
				v118 = v111;
				break 'b5;
			} else {
				v115 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v116 = (v115 != 0u32);
				v118 = v116;
				break 'b5;
			}
		}
		if v118 {
			return ;
		} else {
			v123 = add_r(splat(a27.wrapping_sub(v93).wrapping_mul(8u32) as u32), a28);
			v128 = (((v107.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v36, v130);
			v132 = bic_r(v36, v131);
			v133 = any(&v132);
			if v133 {
				'b12: {
					v135 = v100.wrapping_add(56u64);
					v136 = (((v135 as u64)) as *const u32).read_unaligned();
					if ((((v136.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v142 = v97.wrapping_add(8u64);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v143);
						v146 = (((v100.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, ((v146 as u32)));
						ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v144, v148);
						v150 = (((v142 as u64)) as *const u32).read_unaligned();
						v151 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v150);
						v152 = (((v142 as u64)) as *const u32).read_unaligned();
						v153 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v88, v152);
						v155 = (((v153.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v151, v155);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v159 = (((v135 as u64)) as *const u32).read_unaligned();
				if ((((v159.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v164 = v97.wrapping_add(16u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v165);
					(((v166.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
					v169 = (((v164 as u64)) as *const u32).read_unaligned();
					v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v169);
					(((v170.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v173 = (((v164 as u64)) as *const u32).read_unaligned();
					v174 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v173);
					(((v174.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v177 = (((v164 as u64)) as *const u32).read_unaligned();
					v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v177);
					(((v178.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v181 = (((v164 as u64)) as *const u32).read_unaligned();
					v182 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v181);
					(((v182.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v185 = (((v164 as u64)) as *const u32).read_unaligned();
					v186 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v185);
					(((v186.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v189 = (((v164 as u64)) as *const u32).read_unaligned();
					v190 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v189);
					(((v190.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v193 = (((v164 as u64)) as *const u32).read_unaligned();
					v194 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v193);
					(((v194.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v197 = (((v164 as u64)) as *const u32).read_unaligned();
					v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v197);
					(((v198.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v201 = (((v164 as u64)) as *const u32).read_unaligned();
					v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v201);
					(((v202.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v205 = (((v164 as u64)) as *const u32).read_unaligned();
					v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v205);
					(((v206.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v209 = (((v164 as u64)) as *const u32).read_unaligned();
					v210 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v209);
					(((v210.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v213);
					(((v214.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
					v217 = (((v164 as u64)) as *const u32).read_unaligned();
					v218 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v217);
					(((v218.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v221 = (((v164 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v221);
					(((v222.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v225 = (((v164 as u64)) as *const u32).read_unaligned();
					v226 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v225);
					(((v226.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v229 = (((v164 as u64)) as *const u32).read_unaligned();
					v230 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v229);
					(((v230.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v233 = (((v164 as u64)) as *const u32).read_unaligned();
					v234 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v233);
					(((v234.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v237 = (((v164 as u64)) as *const u32).read_unaligned();
					v238 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v237);
					(((v238.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v241 = (((v164 as u64)) as *const u32).read_unaligned();
					v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v241);
					(((v242.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v245 = (((v164 as u64)) as *const u32).read_unaligned();
					v246 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v245);
					(((v246.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v249 = (((v164 as u64)) as *const u32).read_unaligned();
					v250 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v249);
					(((v250.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v253 = (((v164 as u64)) as *const u32).read_unaligned();
					v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v253);
					(((v254.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v257 = (((v164 as u64)) as *const u32).read_unaligned();
					v258 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v257);
					(((v258.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v261 = (((v164 as u64)) as *const u32).read_unaligned();
					v262 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v261);
					(((v262.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v265 = (((v164 as u64)) as *const u32).read_unaligned();
					v266 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v265);
					(((v266.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v269 = (((v164 as u64)) as *const u32).read_unaligned();
					v270 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v269);
					(((v270.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v273 = (((v164 as u64)) as *const u32).read_unaligned();
					v274 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v273);
					(((v274.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v277 = (((v164 as u64)) as *const u32).read_unaligned();
					v278 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v277);
					(((v278.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v281 = (((v164 as u64)) as *const u32).read_unaligned();
					v282 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v281);
					(((v282.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v285 = (((v164 as u64)) as *const u32).read_unaligned();
					v286 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v285);
					(((v286.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v289 = (((v164 as u64)) as *const u32).read_unaligned();
					v290 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v289);
					(((v290.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v293 = (((v164 as u64)) as *const u32).read_unaligned();
					v294 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v81, v293);
					v295 = (((v164 as u64)) as *const u32).read_unaligned();
					v296 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v88, v295);
					v298 = (((v296.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v132, v294, v298);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i518e484be246108d(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if0e67e4ab99b7b59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51a3e3e9aefffbc6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v22: bool;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v39: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u32;
	v2 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v22 = false;
	v24 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v28, v29, v30, v31, v32, v33, v34) = (v2, 0u32, splat(v10 as u32), splat(v10 as u32), splat(if v22 { u32::MAX } else { 0 }), v11, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v28);
			if v35 {
				v42 = add_r(a2, splat(8u32 as u32));
				v45 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v28, v42), 1);
				v46 = bsl_r(v28, v45, v30);
				v48 = clt_r(splat(v29 as u32), v46);
				v49 = and_r(v28, v48);
				v50 = any(&v49);
				if v50 {
					'b9: {
						v57 = bsl_r(v49, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v29))) as u32)), v31);
						v59 = add64(splat64(v24 as u64), cat_w(v57, R([vdupq_n_u32(0); 1])));
						v60 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v49, v57), 1);
						v62 = ceq_r(v60, splat(3u32 as u32));
						v63 = and_r(v49, v62);
						v64 = bic_r(v49, v62);
						v65 = any(&v63);
						if v65 {
							v68 = ib884dca7d348d6f2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v63, a0, v26, a3, a4, a5, v29);
							v69 = add_r(v57, splat(4u32 as u32));
							v72 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v63, v69), 1);
							v75 = i305ae503ad987898(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v63, a0, v26, a3, a4, a5, and_r(R(core::array::from_fn(|r| vshlq_u32(v72.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v77 = ne64(v68, v75);
							v78 = and_r(v63, v77);
							v79 = bsl_r(v78, splat(if false { u32::MAX } else { 0 }), v32);
							v80 = orr_r(v33, v78);
							(v83, v84) = (v79, v80);
							break 'b9;
						} else {
							(v83, v84) = (v32, v33);
							break 'b9;
						}
					}
					'b14: {
						v85 = any(&v64);
						if v85 {
							'b15: {
								v87 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v64, v57), 1);
								v88 = ceq_r(v87, splat(2u32 as u32));
								v90 = orr_r(v88, ceq_r(v87, splat(4u32 as u32)));
								v93 = bsl_r(v64, orr_r(v90, ceq_r(v87, splat(5u32 as u32))), v34);
								v94 = v93;
								v95 = and_r(v64, v94);
								v96 = any(&v95);
								if v96 {
									v105 = ib884dca7d348d6f2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v95, a0, v26, a3, a4, a5, v29);
									v106 = i19b8698db9075fd7(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v95, a0, a1, v57);
									v108 = bsl_r(v95, ne64(v105, v106), v93);
									v111 = v108;
									break 'b15;
								} else {
									v111 = v93;
									break 'b15;
								}
							}
							v112 = v111;
							v113 = and_r(v64, v112);
							v114 = bsl_r(v113, splat(if false { u32::MAX } else { 0 }), v83);
							v115 = orr_r(v84, v113);
							(v99, v100, v101) = (v115, v114, v93);
							break 'b14;
						} else {
							(v99, v100, v101) = (v84, v83, v34);
							break 'b14;
						}
					}
					v102 = bic_r(v49, v99);
					v103 = any(&v102);
					if v103 {
						v117 = v29.wrapping_add(1u32);
						(v28, v29, v30, v31, v32, v33, v34) = (v102, v117, v46, v57, v100, v99, v101);
						continue 'l1;
					} else {
						(v37, v38) = (v99, v100);
						break 'b6;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b6;
				}
			} else {
				(v37, v38) = (v33, v32);
				break 'b6;
			}
		}
		v39 = bic_r(v2, v37);
		return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
	}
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

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51f52c0d3b540fd6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	'b3: {
		v1 = k;
		v6 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v24 = and_r(a2, splat(255u32 as u32));
		v26 = and_r(R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v29 = add64(a0, splat64(192u64 as u64));
		v30 = lda_u64(v29, v1);
		v31 = lda_u64(v29, v1);
		v33 = lda_u32(add64(v31, splat64(324u64 as u64)), v1);
		v40 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v41 = i9ec4338bec51bf72(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v28, v40, v24);
		v42 = add64(a0, splat64(184u64 as u64));
		v43 = lda_u64(v42, v1);
		v44 = lda_u64(v27, v1);
		v48 = lda_u32(add64(v44, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v49 = ibdec15bbab220280(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v43, v48);
		v50 = lda_u64(v27, v1);
		v52 = cat_w(add_r(v41, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v54 = lda_u32(add64(v50, v52), v1);
		v58 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v59 = and_r(v1, v58);
		v60 = bic_r(v1, v58);
		v61 = any(&v59);
		if v61 {
			v63 = lda_u64(v42, v59);
			v65 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v59, v63, add64(a0, splat64(200u64 as u64)), v49);
			v68 = v65;
			break 'b3;
		} else {
			v68 = splat(v6 as u32);
			break 'b3;
		}
	}
	'b6: {
		v69 = bsl_r(v60, splat(4294967295u32 as u32), v68);
		v71 = cne_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v1, v71);
		v73 = any(&v72);
		if v73 {
			v75 = add64(a0, splat64(200u64 as u64));
			v76 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v75), &v72, 48);
			v78 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v79 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v80 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v85 = lda_u32(add64(v78, mul64(cat_w(add_r(v80, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v72);
			v86 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, a0, v85);
			v87 = lda_u64(v29, v72);
			v88 = lda_u64(v29, v72);
			v89 = add_r(splat(4u32 as u32), v24);
			v91 = lda_u32(add64(v88, splat64(324u64 as u64)), v72);
			v98 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v91, a1), v89))), R([vdupq_n_u32(0); 1]))), v72);
			v99 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v72, v86, v98, v26);
			(v102, v103) = (v72, v99);
			break 'b6;
		} else {
			(v102, v103) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v104 = bic_r(v1, v102);
		v105 = any(&v104);
		if v105 {
			'b12: {
				v107 = lda_u64(v29, v104);
				v108 = lda_u64(v29, v104);
				v110 = lda_u32(add64(v108, splat64(324u64 as u64)), v104);
				v117 = lda_u32(add64(v107, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v104);
				v118 = v117;
				v119 = lda_u64(v27, v104);
				v121 = lda_u32(add64(v119, v52), v104);
				v124 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v125 = v124;
				v126 = and_r(v104, v125);
				v127 = any(&v126);
				if v127 {
					v132 = lda_u64(v27, v126);
					v134 = lda_u32(add64(v132, v52), v126);
					v138 = bsl_r(v126, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v124);
					v141 = v138;
					break 'b12;
				} else {
					v141 = v124;
					break 'b12;
				}
			}
			'b15: {
				v142 = v141;
				v143 = and_r(v104, v142);
				v145 = bsl_r(v143, sub_r(R([vdupq_n_u32(0); 1]), v118), v118);
				v146 = lda_u64(v29, v104);
				v147 = lda_u64(v29, v104);
				v148 = add_r(splat(4u32 as u32), v24);
				v150 = lda_u32(add64(v147, splat64(324u64 as u64)), v104);
				v157 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v150, a1), v148))), R([vdupq_n_u32(0); 1]))), v104);
				v158 = lda_u64(v42, v104);
				v159 = add64(a0, splat64(200u64 as u64));
				v160 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v104, v158, v159, v49);
				v162 = cne_r(and_r(v157, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v165 = and_r(v162, cne_r(v160, splat(4294967295u32 as u32)));
				v166 = and_r(v104, v165);
				v167 = any(&v166);
				if v167 {
					v169 = ic5ec11cb27128fcd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v166, a0, v159, v160, v157, v26);
					v170 = bsl_w(v166, v169, v103);
					v171 = orr_r(v102, v166);
					(v174, v175) = (v171, v170);
					break 'b15;
				} else {
					(v174, v175) = (v102, v103);
					break 'b15;
				}
			}
			v176 = bic_r(v104, v174);
			v177 = any(&v176);
			if v177 {
				v179 = lda_u64(v27, v176);
				v181 = lda_u32(add64(v179, v52), v176);
				v184 = i69110ade5118a2ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, a1, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v145);
				v185 = lda_u64(v42, v176);
				v186 = i1cf57e93152f59ad(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, v185, v49, v184, v157, v26);
				v187 = bsl_w(v176, v186, v175);
				v130 = v187;
				break 'b11;
			} else {
				v130 = v175;
				break 'b11;
			}
		} else {
			v130 = v103;
			break 'b11;
		}
	}
	return v130;
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52c54e186090721e(cx: Cx) {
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
	ie86b4f66e84613d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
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

/// `enc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52f57e646a554332(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(splat(v16 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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

/// `phase_pstarts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i539aecc6e02d5253(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i5bb0f6f7f229d93a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = i5bb0f6f7f229d93a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	{ let i = words1(v12); stj_u32(v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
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

