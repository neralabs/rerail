//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc449535fac455a2(cx: Cx) {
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
	id44c71f16c1eea8c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc4c46dd0b9500fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v142 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `intern_made_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc8a7d077f11c7c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: u64;
	let mut v67: u64;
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
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v58, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v109);
							if v111 {
								v137 = a1.wrapping_add((((v80.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v140 = v137.wrapping_add(0u64);
								v141 = (((v140 as u64)) as *const u32).read_unaligned();
								v142 = (l64(v138)[first(&v110) & 7] as u64);
								v143 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v142, v141);
								v145 = (((v143.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = (((v140 as u64)) as *const u32).read_unaligned();
								v147 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v142, v146);
								v149 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v150 = v145.wrapping_sub(v149);
								v153 = v150;
								break 'b25;
							} else {
								v153 = v43;
								break 'b25;
							}
						}
						v155 = (words1(bsl_r(v132, splat(0u32 as u32), splat(v153 as u32)))[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v87, a3, v155);
						if v59 {
							v158 = v80.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									v80 = v158;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_projects`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc8f061dfde82c12(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: u32;
	let mut v36: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v40: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v55: u32;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: R<1>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v78: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v193: u32;
	let mut v110: u32;
	let mut v100: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v117: bool;
	let mut v185: u32;
	let mut v135: bool;
	let mut v119: u32;
	let mut v129: bool;
	let mut v123: u32;
	let mut v126: u32;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v142: u32;
	let mut v146: u32;
	let mut v147: bool;
	let mut v150: bool;
	let mut v181: bool;
	let mut v182: R<1>;
	let mut v155: u32;
	let mut v159: u32;
	let mut v160: bool;
	let mut v163: bool;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: u32;
	let mut v170: bool;
	let mut v174: bool;
	let mut v177: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v20 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = a1.wrapping_add(48u32);
		v22 = (0u32 < v20);
		if v22 {
			(v24, v25) = (v21, 0u32);
			'l3: loop {
				v29 = (((a0.wrapping_add(((v24.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v33 = v24.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v29))));
				v34 = any(&v3);
				if v34 {
					v44 = v25.wrapping_add(1u32);
					if v34 {
						if ((v44 < v20)) {
							(v24, v25) = (v33, v44);
							continue 'l3;
						} else {
							v36 = v33;
							break 'b4;
						}
					} else {
						v36 = v33;
						break 'b4;
					}
				} else {
					v36 = v33;
					break 'b4;
				}
			}
		} else {
			v36 = v21;
			break 'b4;
		}
	}
	'b12: {
		v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v22 {
			(v52, v53, v54, v55) = (v21, v10, v16, 0u32);
			'l11: loop {
				'b18: {
					v58 = (((a0.wrapping_add(((v52 as u64))) as u64)) as *const u32).read_unaligned();
					v62 = (((a0.wrapping_add(((v52.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v62)) {
						(v72, v73, v74) = (0u32, v53, v54);
						'l17: loop {
							'b35: {
								'b25: {
									v78 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v72))));
									v80 = a0.wrapping_add(((v78 as u64)));
									v81 = (((v80 as u64)) as *const u32).read_unaligned();
									if ((v81 == 6u32)) {
										'b28: {
											if ((v58 == 1u32)) {
												break 'b28;
											} else {
												if ((v58 == 2u32)) {
													break 'b28;
												} else {
													break 'b25;
												}
											}
										}
										v100 = orr_r(v73, v3);
										(v95, v96) = (v100, true);
										break 'b35;
									} else {
										break 'b25;
									}
								}
								v110 = (((v80 as u64)) as *const u32).read_unaligned();
								if ((v110 != 1u32)) {
									(v95, v96) = (v73, v74);
									break 'b35;
								} else {
									if ((v58 == 9u32)) {
										(v95, v96) = (v73, v74);
										break 'b35;
									} else {
										'b44: {
											v117 = (0u32 < v40);
											if v117 {
												v135 = true;
												break 'b44;
											} else {
												v135 = v117;
												break 'b44;
											}
										}
										'b50: {
											if v135 {
												v119 = 0u32;
												'l49: loop {
													'b55: {
														v123 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v119))));
														v126 = (((a0.wrapping_add(((v123 as u64))) as u64)) as *const u32).read_unaligned();
														v127 = (v126 == 2u32);
														if v127 {
															v142 = (((a0.wrapping_add(((v123.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v146 = (((a0.wrapping_add(((v78.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v147 = (v142 == v146);
															v150 = v147;
															break 'b55;
														} else {
															v150 = v127;
															break 'b55;
														}
													}
													'b58: {
														if v150 {
															v155 = (((a0.wrapping_add(((v123.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v159 = (((a0.wrapping_add(((v78.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v160 = (v155 == v159);
															v163 = v160;
															break 'b58;
														} else {
															v163 = v150;
															break 'b58;
														}
													}
													v164 = bic_r(v3, v73);
													v165 = any(&v164);
													if v165 {
														v167 = v119.wrapping_add(1u32);
														if v165 {
															'b65: {
																v170 = (v167 < v40);
																if v170 {
																	v174 = if any(&v164) { ((!v163)) } else { v170 };
																	v177 = v174;
																	break 'b65;
																} else {
																	v177 = v170;
																	break 'b65;
																}
															}
															if v177 {
																v119 = v167;
																continue 'l49;
															} else {
																v129 = v163;
																break 'b50;
															}
														} else {
															v129 = v163;
															break 'b50;
														}
													} else {
														v129 = v163;
														break 'b50;
													}
												}
											} else {
												v129 = false;
												break 'b50;
											}
										}
										v130 = bic_r(v3, v73);
										if ((!v129)) {
											v181 = if any(&v130) { true } else { v74 };
											v182 = orr_r(v73, v130);
											(v95, v96) = (v182, v181);
											break 'b35;
										} else {
											(v95, v96) = (v73, v74);
											break 'b35;
										}
									}
								}
							}
							v97 = bic_r(v3, v95);
							v98 = any(&v97);
							if v98 {
								v185 = v72.wrapping_add(1u32);
								if v98 {
									if ((v185 < v62)) {
										(v72, v73, v74) = (v185, v95, v96);
										continue 'l17;
									} else {
										(v84, v85) = (v95, v96);
										break 'b18;
									}
								} else {
									(v84, v85) = (v95, v96);
									break 'b18;
								}
							} else {
								(v84, v85) = (v95, v96);
								break 'b18;
							}
						}
					} else {
						(v84, v85) = (v53, v54);
						break 'b18;
					}
				}
				v89 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62))));
				v90 = bic_r(v3, v84);
				v91 = any(&v90);
				if v91 {
					v193 = v55.wrapping_add(1u32);
					if v91 {
						if ((v193 < v20)) {
							(v52, v53, v54, v55) = (v89, v84, v85, v193);
							continue 'l11;
						} else {
							(v65, v66) = (v84, v85);
							break 'b12;
						}
					} else {
						(v65, v66) = (v84, v85);
						break 'b12;
					}
				} else {
					(v65, v66) = (v84, v85);
					break 'b12;
				}
			}
		} else {
			(v65, v66) = (v10, v16);
			break 'b12;
		}
	}
	v67 = bic_r(v3, v65);
	return (if any(&v67) { false } else { v66 });
}

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifca676e4b59c5140(cx: Cx) {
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
	i5d1cca1cabba7fb8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcb39385200654db(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v344: bool;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v359: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v364: R<1>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v193: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v376: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v497: bool;
	let mut v548: u64;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v397: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v560: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v576: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v275: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v594: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v545: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v656: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v671: R<2>;
	let mut v673: R<2>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v681: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v696: bool;
	let mut v687: R<1>;
	let mut v688: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v805: R<1>;
	let mut v806: u32;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v639: R<1>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v720: R<1>;
	let mut v721: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v810: bool;
	let mut v725: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v828: R<1>;
	let mut v743: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v759: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v851: R<1>;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v769: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v779: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v882: u32;
	let mut v800: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i4ff7864b85d0dc24(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = ia821853bdae32bb1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i01799f110b9c0336(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i213dcb01295d8a3b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v141, a0, v123);
										v158 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b43: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = i01799f110b9c0336(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v33, v79, v44);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b43;
								} else {
									v178 = v151;
									break 'b43;
								}
							}
							v179 = fla((cx.fp as u64).wrapping_add(12544), 368);
							v180 = fla((cx.fp as u64).wrapping_add(24320), 368);
							ic6fd2009b8a36a9f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, a0, a1, v44, v78);
							v182 = fla((cx.fp as u64).wrapping_add(72192), 368);
							cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v130, 368);
							iea935e9e94cf5ffc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, splat64(a0 as u64), v179, v44, v147);
							v186 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v130, v179);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b60: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b79: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b88: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = i1e37859a5b497009(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v213, a0, v123, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 1])), v211);
															v229 = v226;
															break 'b88;
														} else {
															v229 = v211;
															break 'b88;
														}
													}
													v230 = bsl_r(v207, v229, v116);
													v217 = v230;
													break 'b79;
												} else {
													v217 = v116;
													break 'b79;
												}
											}
											'b97: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v232 = i072899d0afb58e7a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v221, a0, a1, v44, v78, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b110: {
															v248 = cne_r(v147, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = ia024c1d7e8d23211(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v250, a0, v33, v79, v44, v147, v78, v189, v178);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 1])), v248);
																v259 = v256;
																break 'b110;
															} else {
																v259 = v248;
																break 'b110;
															}
														}
														v260 = v259;
														v261 = and_r(v238, v260);
														v262 = orr_r(v236, v261);
														v263 = bic_r(v238, v262);
														v264 = bic_r(v263, v190);
														v265 = any(&v264);
														if v265 {
															v267 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v264, a0, a1, v189, splat((1i64 as i32) as u32), a3, a4, v191);
															v268 = bsl_r(v264, v267, v191);
															if a2 {
																v271 = bsl_r(v264, v267, v192);
																v272 = orr_r(v190, v264);
																(v242, v243, v244) = (v272, v268, v271);
																break 'b97;
															} else {
																(v242, v243, v244) = (v190, v268, v192);
																break 'b97;
															}
														} else {
															(v242, v243, v244) = (v190, v191, v192);
															break 'b97;
														}
													} else {
														(v242, v243, v244) = (v190, v191, v192);
														break 'b97;
													}
												} else {
													(v242, v243, v244) = (v190, v191, v192);
													break 'b97;
												}
											}
											v245 = bic_r(v203, v242);
											v246 = any(&v245);
											if v246 {
												v275 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, v179);
												(v188, v189, v190, v191, v192) = (v245, v275, v242, v243, v244);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v242, v243, v244);
												break 'b60;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b60;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b60;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b91: {
										v279 = cne_r(v147, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = ibbd8a6d75cb3fbb8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v280, a0, a1, v147, a2, a3, a4, v196);
											v288 = v285;
											break 'b91;
										} else {
											v288 = splat(v14 as u32);
											break 'b91;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v87, v88, v89) = (v291, v290, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v293 = a0.wrapping_add(208u64);
					v294 = i2d0e441889a7799d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, v33, v293, v44);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v90, v296);
					v298 = any(&v297);
					if v298 {
						v301 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v293 as u64); 8], &v297, 56);
						v303 = fla((cx.fp as u64).wrapping_add(37384), 56);
						v304 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v309 = lda_u32(add64(v304, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294)), R([vdupq_n_u32(0); 1]))), v297);
						v310 = if90499e9e7c45400(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v297, v293, v294);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v88);
						v315 = orr_r(v87, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = fla((cx.fp as u64).wrapping_add(43008), 56);
							cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), [(v293 as u64); 8], &v316, 56);
							v328 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v329 = fla((cx.fp as u64).wrapping_add(43040), 56);
							v330 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v335 = lda_u32(add64(v328, mul64(cat_w(add_r(v330, v294), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v316);
							v336 = i0785482509883014(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v316, a0, v335);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v89, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b63: {
												v367 = i9d1bde067620c70a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v355, splat64(a0 as u64), a1, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 1]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 1])))), v372);
													v383 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v372, a0, a1, v340, v382, a3, a4, v342);
													v384 = bsl_r(v372, v383, v342);
													if a2 {
														v393 = bsl_r(v372, v383, v343);
														v394 = orr_r(v341, v372);
														(v387, v388, v389) = (v394, v384, v393);
														break 'b63;
													} else {
														(v387, v388, v389) = (v341, v384, v343);
														break 'b63;
													}
												} else {
													(v387, v388, v389) = (v341, v342, v343);
													break 'b63;
												}
											}
											v390 = bic_r(v355, v387);
											v391 = any(&v390);
											if v391 {
												v397 = add_r(v340, splat(1u32 as u32));
												(v339, v340, v341, v342, v343) = (v390, v397, v387, v388, v389);
												continue 'l26;
											} else {
												(v346, v347, v348) = (v387, v388, v389);
												break 'b40;
											}
										} else {
											(v346, v347, v348) = (v341, v342, v343);
											break 'b40;
										}
									} else {
										(v346, v347, v348) = (v341, v342, v343);
										break 'b40;
									}
								}
								v349 = bic_r(v316, v346);
								v350 = bsl_r(v349, v347, v348);
								v351 = orr_r(v346, v349);
								(v320, v321, v322) = (v351, v350, v347);
								break 'b23;
							}
						} else {
							(v320, v321, v322) = (v315, v314, v89);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v87, v88, v89);
						break 'b23;
					}
				}
				v323 = bic_r(v90, v320);
				v324 = any(&v323);
				if v324 {
					v400 = fla((cx.fp as u64).wrapping_add(37376), 56);
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v293 as u64); 8], &v323, 56);
					v402 = fla((cx.fp as u64).wrapping_add(37416), 56);
					v403 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v404 = cle_r(v403, splat(1u32 as u32));
					v405 = v404;
					v406 = bic_r(v323, v405);
					v407 = fla((cx.fp as u64).wrapping_add(37420), 56);
					v408 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v412 = ceq_r(orr_r(v404, ceq_r(v408, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v413 = and_r(v323, v412);
					v414 = bsl_r(v413, splat(0u32 as u32), v321);
					v415 = orr_r(v320, v413);
					v416 = bic_r(v323, v415);
					v417 = any(&v416);
					if v417 {
						'b46: {
							v420 = mul_r(splat(8u32 as u32), v44);
							v423 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v420, splat(2u32 as u32))));
							v426 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v416, v423), 1);
							v429 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v420, splat(3u32 as u32))));
							v432 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v416, v429), 1);
							v433 = ceq_r(v426, splat(4294967295u32 as u32));
							v434 = v433;
							v435 = bic_r(v416, v434);
							v436 = any(&v435);
							if v436 {
								v439 = fla((cx.fp as u64).wrapping_add(43264), 80);
								i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v435, a0, v426);
								v441 = fla((cx.fp as u64).wrapping_add(55296), 80);
								cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v435, 80);
								v444 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v445 = bsl_r(v435, v444, splat(0u32 as u32));
								v448 = v445;
								break 'b46;
							} else {
								v448 = splat(0u32 as u32);
								break 'b46;
							}
						}
						'b57: {
							v449 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v416, v51), 1);
							v453 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v454 = bic_r(v416, v453);
							v456 = bsl_r(v454, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v457 = ia9b9dc1bc445c4e9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, a0);
							v458 = v456;
							v459 = ib48d919dd4081409(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, v293, v458, v457);
							v460 = sub_r(R([vdupq_n_u32(0); 1]), v458);
							v461 = ib48d919dd4081409(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v416, v293, v460, v457);
							v463 = ceq_r(v432, splat(4294967295u32 as u32));
							v464 = and_r(v416, v463);
							v465 = any(&v464);
							if v465 {
								v469 = orr_r(v433, ceq_r(v461, R([vdupq_n_u32(0); 1])));
								v470 = and_r(v464, v469);
								v471 = bsl_r(v470, splat(0u32 as u32), v414);
								v472 = orr_r(v415, v470);
								v473 = bic_r(v464, v472);
								v474 = any(&v473);
								if v474 {
									v483 = fla((cx.fp as u64).wrapping_add(12800), 368);
									v484 = fla((cx.fp as u64).wrapping_add(24576), 368);
									i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v473, a0, v426);
									v486 = fla((cx.fp as u64).wrapping_add(55296), 368);
									cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v473, 368);
									cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v473, 368);
									v489 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v473, v483);
									(v492, v493, v494, v495, v496) = (v473, v489, v472, v322, v471);
									'l64: loop {
										'b84: {
											v497 = any(&v492);
											if v497 {
												v507 = cne_r(v493, splat(4294967295u32 as u32));
												v508 = and_r(v492, v507);
												v509 = any(&v508);
												if v509 {
													'b98: {
														v512 = i072899d0afb58e7a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v508, a0, a1, v44, v426, v493);
														v513 = ceq_r(v512, R([vdupq_n_u32(0); 1]));
														v514 = v513;
														v515 = bic_r(v508, v514);
														v516 = any(&v515);
														if v516 {
															v519 = i11750b89a6e7e61e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v515, a0, a1, v44, v493, (-1i64 as i32));
															v521 = bsl_r(v515, ceq_r(v519, R([vdupq_n_u32(0); 1])), v513);
															v524 = v521;
															break 'b98;
														} else {
															v524 = v513;
															break 'b98;
														}
													}
													'b113: {
														v525 = v524;
														v526 = and_r(v508, v525);
														v527 = bic_r(v508, v526);
														v528 = bic_r(v527, v494);
														v529 = any(&v528);
														if v529 {
															v531 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v528, a0, a1, v493, v460, a3, a4, v495);
															v532 = bsl_r(v528, v531, v495);
															if a2 {
																v541 = bsl_r(v528, v531, v496);
																v542 = orr_r(v494, v528);
																(v535, v536, v537) = (v542, v532, v541);
																break 'b113;
															} else {
																(v535, v536, v537) = (v494, v532, v496);
																break 'b113;
															}
														} else {
															(v535, v536, v537) = (v494, v495, v496);
															break 'b113;
														}
													}
													v538 = bic_r(v508, v535);
													v539 = any(&v538);
													if v539 {
														v545 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v538, v483);
														(v492, v493, v494, v495, v496) = (v538, v545, v535, v536, v537);
														continue 'l64;
													} else {
														(v499, v500, v501) = (v535, v536, v537);
														break 'b84;
													}
												} else {
													(v499, v500, v501) = (v494, v495, v496);
													break 'b84;
												}
											} else {
												(v499, v500, v501) = (v494, v495, v496);
												break 'b84;
											}
										}
										v502 = bic_r(v473, v499);
										v503 = bsl_r(v502, v500, v501);
										v504 = orr_r(v499, v502);
										(v477, v478, v479) = (v504, v500, v503);
										break 'b57;
									}
								} else {
									(v477, v478, v479) = (v472, v322, v471);
									break 'b57;
								}
							} else {
								(v477, v478, v479) = (v415, v322, v414);
								break 'b57;
							}
						}
						v480 = bic_r(v416, v477);
						v481 = any(&v480);
						if v481 {
							'b87: {
								v548 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v480, a0);
								v549 = v459;
								v550 = and_r(v480, v549);
								v551 = bic_r(v480, v549);
								v552 = any(&v550);
								if v552 {
									v555 = bic_r(v550, v463);
									v556 = any(&v555);
									if v556 {
										v562 = fla((cx.fp as u64).wrapping_add(43264), 80);
										i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v555, a0, v432);
										v564 = fla((cx.fp as u64).wrapping_add(55296), 80);
										cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v555, 80);
										v567 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v568 = bsl_r(v555, v567, splat(0u32 as u32));
										v559 = v568;
										break 'b87;
									} else {
										v559 = splat(0u32 as u32);
										break 'b87;
									}
								} else {
									v559 = splat(v14 as u32);
									break 'b87;
								}
							}
							v560 = bsl_r(v551, v448, v559);
							(v571, v572, v573, v574, v575) = (v480, v448, v477, v478, v479);
							'l94: loop {
								'b109: {
									v576 = any(&v571);
									if v576 {
										v585 = clt_r(v572, v560);
										v586 = and_r(v571, v585);
										v587 = any(&v586);
										if v587 {
											'b122: {
												if ((v548 != 0u64)) {
													{ let b = bits(&v586); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b122;
												} else {
													break 'b122;
												}
											}
											'b130: {
												v597 = i1e37859a5b497009(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v586, a0, v432, v572);
												v598 = ceq_r(v597, R([vdupq_n_u32(0); 1]));
												v599 = v598;
												v600 = bic_r(v586, v599);
												v601 = any(&v600);
												if v601 {
													v603 = i072899d0afb58e7a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v600, a0, a1, v44, v432, v572);
													v605 = bsl_r(v600, ceq_r(v603, R([vdupq_n_u32(0); 1])), v598);
													v608 = v605;
													break 'b130;
												} else {
													v608 = v598;
													break 'b130;
												}
											}
											'b138: {
												v609 = v608;
												v610 = bic_r(v586, v609);
												v611 = any(&v610);
												if v611 {
													v613 = i11750b89a6e7e61e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v610, a0, a1, v44, v572, (1i64 as i32));
													v615 = bsl_r(v610, ceq_r(v613, R([vdupq_n_u32(0); 1])), v608);
													v618 = v615;
													break 'b138;
												} else {
													v618 = v608;
													break 'b138;
												}
											}
											'b147: {
												v619 = v618;
												v620 = and_r(v586, v619);
												v621 = bic_r(v586, v620);
												v622 = bic_r(v621, v573);
												v623 = any(&v622);
												if v623 {
													v625 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v622, a0, a1, v572, v458, a3, a4, v574);
													v626 = bsl_r(v622, v625, v574);
													if a2 {
														v635 = bsl_r(v622, v625, v575);
														v636 = orr_r(v573, v622);
														(v629, v630, v631) = (v636, v626, v635);
														break 'b147;
													} else {
														(v629, v630, v631) = (v573, v626, v575);
														break 'b147;
													}
												} else {
													(v629, v630, v631) = (v573, v574, v575);
													break 'b147;
												}
											}
											v632 = bic_r(v586, v629);
											v633 = any(&v632);
											if v633 {
												v639 = add_r(v572, splat(1u32 as u32));
												(v571, v572, v573, v574, v575) = (v632, v639, v629, v630, v631);
												continue 'l94;
											} else {
												(v578, v579, v580) = (v629, v630, v631);
												break 'b109;
											}
										} else {
											(v578, v579, v580) = (v573, v574, v575);
											break 'b109;
										}
									} else {
										(v578, v579, v580) = (v573, v574, v575);
										break 'b109;
									}
								}
								v581 = bic_r(v480, v578);
								v582 = any(&v581);
								if v582 {
									v644 = orr_r(v433, ceq_r(v461, R([vdupq_n_u32(0); 1])));
									v645 = and_r(v581, v644);
									v646 = bsl_r(v645, v579, v580);
									v647 = orr_r(v578, v645);
									v648 = bic_r(v581, v647);
									v649 = any(&v648);
									if v649 {
										(v654, v655) = (v648, v432);
										'l129: loop {
											'b137: {
												v656 = any(&v654);
												if v656 {
													v663 = cne_r(v655, splat(4294967295u32 as u32));
													v666 = and_r(v663, cne_r(v655, v426));
													v667 = and_r(v654, v666);
													v668 = any(&v667);
													if v668 {
														v671 = fla((cx.fp as u64).wrapping_add(13312), 80);
														i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v667, a0, v655);
														v673 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v667, 80);
														v676 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v677 = bsl_r(v667, v676, v655);
														v678 = bic_r(v667, v647);
														(v654, v655) = (v678, v677);
														continue 'l129;
													} else {
														break 'b137;
													}
												} else {
													break 'b137;
												}
											}
											'b144: {
												v659 = ceq_r(v655, v426);
												v660 = and_r(v648, v659);
												v661 = any(&v660);
												if v661 {
													v681 = bsl_r(v660, v432, v655);
													(v690, v691, v692, v693, v694, v695) = (v660, v681, splat(v14 as u32), v647, v579, v646);
													'l143: loop {
														'b156: {
															v696 = any(&v690);
															if v696 {
																v703 = cne_r(v691, v426);
																v704 = and_r(v690, v703);
																v705 = any(&v704);
																if v705 {
																	v708 = fla((cx.fp as u64).wrapping_add(13312), 80);
																	v709 = fla((cx.fp as u64).wrapping_add(15872), 80);
																	i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v704, a0, v691);
																	v711 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v704, 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v704, 80);
																	v715 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v716 = bsl_r(v704, v715, v692);
																	v717 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v704, v708);
																	(v720, v721, v722, v723, v724) = (v704, 0u32, v693, v694, v695);
																	'l158: loop {
																		'b168: {
																			v725 = any(&v720);
																			if v725 {
																				v734 = clt_r(splat(v721 as u32), v717);
																				v735 = and_r(v720, v734);
																				v736 = any(&v735);
																				if v736 {
																					'b174: {
																						if ((v548 != 0u64)) {
																							{ let b = bits(&v735); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b174;
																						} else {
																							break 'b174;
																						}
																					}
																					'b180: {
																						v746 = i34b8ecb3e1c06378(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v735, splat64(a0 as u64), v708, splat(v721 as u32));
																						v747 = ceq_r(v746, splat(4294967295u32 as u32));
																						v749 = orr_r(v747, cge_r(v746, v448));
																						v750 = v749;
																						v751 = bic_r(v735, v750);
																						v752 = any(&v751);
																						if v752 {
																							v754 = i1e37859a5b497009(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v751, a0, v716, v746);
																							v756 = bsl_r(v751, ceq_r(v754, R([vdupq_n_u32(0); 1])), v749);
																							v759 = v756;
																							break 'b180;
																						} else {
																							v759 = v749;
																							break 'b180;
																						}
																					}
																					'b186: {
																						v760 = v759;
																						v761 = bic_r(v735, v760);
																						v762 = any(&v761);
																						if v762 {
																							v764 = i072899d0afb58e7a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v761, a0, a1, v44, v426, v746);
																							v766 = bsl_r(v761, ceq_r(v764, R([vdupq_n_u32(0); 1])), v759);
																							v769 = v766;
																							break 'b186;
																						} else {
																							v769 = v759;
																							break 'b186;
																						}
																					}
																					'b192: {
																						v770 = v769;
																						v771 = bic_r(v735, v770);
																						v772 = any(&v771);
																						if v772 {
																							v774 = i11750b89a6e7e61e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v771, a0, a1, v44, v746, (-1i64 as i32));
																							v776 = bsl_r(v771, ceq_r(v774, R([vdupq_n_u32(0); 1])), v769);
																							v779 = v776;
																							break 'b192;
																						} else {
																							v779 = v769;
																							break 'b192;
																						}
																					}
																					'b202: {
																						v780 = v779;
																						v781 = and_r(v735, v780);
																						v782 = bic_r(v735, v781);
																						v783 = bic_r(v782, v722);
																						v784 = any(&v783);
																						if v784 {
																							v786 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v783, a0, a1, v746, v460, a3, a4, v723);
																							v787 = bsl_r(v783, v786, v723);
																							if a2 {
																								v796 = bsl_r(v783, v786, v724);
																								v797 = orr_r(v722, v783);
																								(v790, v791, v792) = (v797, v787, v796);
																								break 'b202;
																							} else {
																								(v790, v791, v792) = (v722, v787, v724);
																								break 'b202;
																							}
																						} else {
																							(v790, v791, v792) = (v722, v723, v724);
																							break 'b202;
																						}
																					}
																					v793 = bic_r(v735, v790);
																					v794 = any(&v793);
																					if v794 {
																						v800 = v721.wrapping_add(1u32);
																						(v720, v721, v722, v723, v724) = (v793, v800, v790, v791, v792);
																						continue 'l158;
																					} else {
																						(v727, v728, v729) = (v790, v791, v792);
																						break 'b168;
																					}
																				} else {
																					(v727, v728, v729) = (v722, v723, v724);
																					break 'b168;
																				}
																			} else {
																				(v727, v728, v729) = (v722, v723, v724);
																				break 'b168;
																			}
																		}
																		v730 = bic_r(v704, v727);
																		v731 = bsl_r(v730, v716, v691);
																		(v690, v691, v692, v693, v694, v695) = (v730, v731, v716, v727, v728, v729);
																		continue 'l143;
																	}
																} else {
																	break 'b156;
																}
															} else {
																break 'b156;
															}
														}
														v698 = bic_r(v660, v693);
														v699 = bsl_r(v698, v694, v695);
														v700 = orr_r(v693, v698);
														(v684, v685, v686) = (v700, v694, v699);
														break 'b144;
													}
												} else {
													(v684, v685, v686) = (v647, v579, v646);
													break 'b144;
												}
											}
											v687 = bic_r(v648, v684);
											v688 = any(&v687);
											if v688 {
												(v805, v806, v807, v808, v809) = (v687, 0u32, v684, v685, v686);
												'l157: loop {
													'b165: {
														v810 = any(&v805);
														if v810 {
															v819 = clt_r(splat(v806 as u32), v448);
															v820 = and_r(v805, v819);
															v821 = any(&v820);
															if v821 {
																'b173: {
																	if ((v548 != 0u64)) {
																		{ let b = bits(&v820); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b173;
																	} else {
																		break 'b173;
																	}
																}
																'b179: {
																	v831 = idfeaa0a670a216e3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v820, a0, v426, v806);
																	v832 = ceq_r(v831, R([vdupq_n_u32(0); 1]));
																	v833 = v832;
																	v834 = bic_r(v820, v833);
																	v835 = any(&v834);
																	if v835 {
																		v837 = idfeaa0a670a216e3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v834, a0, v432, v806);
																		v838 = bsl_r(v834, v837, v832);
																		v841 = v838;
																		break 'b179;
																	} else {
																		v841 = v832;
																		break 'b179;
																	}
																}
																'b185: {
																	v842 = v841;
																	v843 = bic_r(v820, v842);
																	v844 = any(&v843);
																	if v844 {
																		v846 = i8da7cfe4f29cc397(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v843, a0, a1, v44, v426, v806);
																		v848 = bsl_r(v843, ceq_r(v846, R([vdupq_n_u32(0); 1])), v841);
																		v851 = v848;
																		break 'b185;
																	} else {
																		v851 = v841;
																		break 'b185;
																	}
																}
																'b191: {
																	v852 = v851;
																	v853 = bic_r(v820, v852);
																	v854 = any(&v853);
																	if v854 {
																		v856 = i9091d56d1ffec310(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v853, a0, a1, v44, v806, (-1i64 as i32));
																		v858 = bsl_r(v853, ceq_r(v856, R([vdupq_n_u32(0); 1])), v851);
																		v861 = v858;
																		break 'b191;
																	} else {
																		v861 = v851;
																		break 'b191;
																	}
																}
																'b199: {
																	v862 = v861;
																	v863 = and_r(v820, v862);
																	v864 = bic_r(v820, v863);
																	v865 = bic_r(v864, v807);
																	v866 = any(&v865);
																	if v866 {
																		v868 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v865, a0, a1, splat(v806 as u32), v460, a3, a4, v808);
																		v869 = bsl_r(v865, v868, v808);
																		if a2 {
																			v878 = bsl_r(v865, v868, v809);
																			v879 = orr_r(v807, v865);
																			(v872, v873, v874) = (v879, v869, v878);
																			break 'b199;
																		} else {
																			(v872, v873, v874) = (v807, v869, v809);
																			break 'b199;
																		}
																	} else {
																		(v872, v873, v874) = (v807, v808, v809);
																		break 'b199;
																	}
																}
																v875 = bic_r(v820, v872);
																v876 = any(&v875);
																if v876 {
																	v882 = v806.wrapping_add(1u32);
																	(v805, v806, v807, v808, v809) = (v875, v882, v872, v873, v874);
																	continue 'l157;
																} else {
																	(v812, v813, v814) = (v872, v873, v874);
																	break 'b165;
																}
															} else {
																(v812, v813, v814) = (v807, v808, v809);
																break 'b165;
															}
														} else {
															(v812, v813, v814) = (v807, v808, v809);
															break 'b165;
														}
													}
													v815 = bic_r(v687, v812);
													v816 = bsl_r(v815, v813, v814);
													v63 = v816;
													break 'b5;
												}
											} else {
												v63 = v686;
												break 'b5;
											}
										}
									} else {
										v63 = v646;
										break 'b5;
									}
								} else {
									v63 = v580;
									break 'b5;
								}
							}
						} else {
							v63 = v479;
							break 'b5;
						}
					} else {
						v63 = v414;
						break 'b5;
					}
				} else {
					v63 = v321;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd0fb192a01d4851(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v183: u32;
	let mut v184: bool;
	let mut v131: u64;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v151: R<1>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v164: i64;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u32;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: u64;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v262: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v268: bool;
	let mut v264: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v281: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v518: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v299: u64;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v325: R<2>;
	let mut v329: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v361: R<1>;
	let mut v334: u64;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v368: bool;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v502: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v390: R<1>;
	let mut v400: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v418: bool;
	let mut v408: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v453: R<1>;
	let mut v429: R<2>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: u64;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v459: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v448: u32;
	let mut v499: u32;
	let mut v484: u32;
	let mut v470: R<2>;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v471: R<2>;
	let mut v478: u32;
	let mut v482: R<1>;
	let mut v466: i64;
	let mut v468: R<2>;
	let mut v490: u32;
	let mut v493: u32;
	'b3: {
		v12 = k;
		v51 = fla((cx.fp as u64).wrapping_add(512), 80);
		v52 = fla((cx.fp as u64).wrapping_add(3072), 80);
		ia9ecd16a4d8f395e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
		v54 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
		v58 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v60 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v62 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v64 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v66 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v70 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v72 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v74 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
		v75 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v12) & 7] as *const u8, (v75 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words1(v70)[last(&v12)] as u32));
		v81 = a0.wrapping_add(328u64);
		(((v81 as u64)) as *mut u32).write_unaligned((words1(v66)[last(&v12)] as u32));
		v83 = a0.wrapping_add(332u64);
		(((v83 as u64)) as *mut u32).write_unaligned((words1(v68)[last(&v12)] as u32));
		v85 = a0.wrapping_add(320u64);
		(((v85 as u64)) as *mut u32).write_unaligned(2u32);
		v87 = ceq_r(v68, v66);
		v88 = v87;
		v89 = bic_r(v12, v88);
		v90 = a0.wrapping_add(304u64);
		v91 = (((base_on(&v89, (v90 as u64)) as u64)) as *const u32).read_unaligned();
		v92 = (v91 == 0u32);
		if v92 {
			v95 = (((base_on(&v89, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v97 = bsl_r(v89, splat(if ((v95 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
			v100 = v97;
			break 'b3;
		} else {
			v100 = splat(if v92 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v102 = orr_r(v87, v100);
	v103 = and_r(v12, v102);
	v104 = bic_r(v12, v103);
	v105 = any(&v104);
	if v105 {
		'b10: {
			v107 = v74;
			v108 = and_r(v104, v107);
			v109 = any(&v108);
			if v109 {
				v112 = (((v90 as u64)) as *const u32).read_unaligned();
				if ((v112 == 0u32)) {
					v120 = orr_r(v103, v108);
					v116 = v120;
					break 'b10;
				} else {
					if v109 {
						'b19: {
							v123 = a0.wrapping_add(280u64);
							v124 = (((v123 as u64)) as *const u64).read_unaligned();
							if ((((((v124.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v131 = (((v123 as u64)) as *const u64).read_unaligned();
								v139 = lda_u64(add64(v58, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v131.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v108);
								v142 = v139;
								break 'b19;
							} else {
								v142 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v144 = eq64(v142, splat64(0u64 as u64));
						v145 = and_r(v108, v144);
						v146 = orr_r(v103, v145);
						v147 = bic_r(v108, v146);
						v148 = any(&v147);
						if v148 {
							v151 = lda_u32(add64(v58, splat64(632u64 as u64)), v147);
							(((v85 as u64)) as *mut u32).write_unaligned(3u32);
							v153 = a0.wrapping_add(344u64);
							v155 = v142;
							(((v153 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v155, mul64(splat64(4u64 as u64), add64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v147)] as u64));
							v164 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v147, a0, 0u32);
							v177 = lda_u32(add64(v58, add64(v142, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v164 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v151)), R([vdupq_n_u32(0); 1])))), v147);
							(((v81 as u64)) as *mut u32).write_unaligned((words1(v177)[last(&v147)] as u32));
							(((v83 as u64)) as *mut u32).write_unaligned(0u32);
							v180 = orr_r(v146, v147);
							v116 = v180;
							break 'b10;
						} else {
							v116 = v146;
							break 'b10;
						}
					} else {
						v116 = v103;
						break 'b10;
					}
				}
			} else {
				v116 = v103;
				break 'b10;
			}
		}
		v117 = bic_r(v104, v116);
		v118 = any(&v117);
		if v118 {
			'b20: {
				v183 = (((v90 as u64)) as *const u32).read_unaligned();
				v184 = (v183 != 0u32);
				if v184 {
					v187 = i93b841f0524a2625(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, a1);
					v188 = ceq_r(v187, R([vdupq_n_u32(0); 1]));
					v191 = v188;
					break 'b20;
				} else {
					v191 = splat(if v184 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v192 = v191;
				v193 = and_r(v117, v192);
				v194 = any(&v193);
				if v194 {
					v196 = (((v81 as u64)) as *const u32).read_unaligned();
					(((v83 as u64)) as *mut u32).write_unaligned(v196);
					v198 = orr_r(v116, v193);
					v201 = v198;
					break 'b25;
				} else {
					v201 = v116;
					break 'b25;
				}
			}
			v202 = bic_r(v117, v201);
			v203 = any(&v202);
			if v203 {
				v205 = if1437552d4263f76(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v202, splat64(a0 as u64), v51);
				v206 = v205;
				v207 = and_r(v202, v206);
				v208 = orr_r(v201, v207);
				v209 = bic_r(v202, v208);
				v210 = any(&v209);
				if v210 {
					v213 = (((v90 as u64)) as *const u32).read_unaligned();
					if ((v213 == 0u32)) {
						return ;
					} else {
						if v210 {
							(v221, v222) = (v209, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v223 = any(&v221);
									if v223 {
										'b40: {
											v225 = (((v90 as u64)) as *const u32).read_unaligned();
											v226 = clt_r(v222, splat(v225 as u32));
											v228 = and_r(v226, clt_r(v222, v72));
											v229 = v228;
											v230 = and_r(v221, v229);
											v231 = any(&v230);
											if v231 {
												v236 = lda_u8(add64(v60, cat_w(v222, R([vdupq_n_u32(0); 1]))), v230);
												v237 = v236;
												v239 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v246 = bsl_r(v230, ceq_r(v237, and_r((lo::<1, 2>(shrv64(splat64(v239 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v222), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v228);
												v249 = v246;
												break 'b40;
											} else {
												v249 = v228;
												break 'b40;
											}
										}
										v250 = v249;
										v251 = and_r(v221, v250);
										v252 = any(&v251);
										if v252 {
											v255 = bsl_r(v251, add_r(v222, splat(1u32 as u32)), v222);
											v256 = bic_r(v251, v208);
											(v221, v222) = (v256, v255);
											continue 'l34;
										} else {
											(v259, v260, v261) = (v209, 0u32, v208);
											break 'b39;
										}
									} else {
										(v259, v260, v261) = (v209, 0u32, v208);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v262 = any(&v259);
										if v262 {
											'b48: {
												v268 = (v260 < 2u32);
												if v268 {
													v271 = (((v90 as u64)) as *const u32).read_unaligned();
													v273 = bsl_r(v259, clt_r(v222, splat(v271 as u32)), splat(if v268 { u32::MAX } else { 0 }));
													v276 = v273;
													break 'b48;
												} else {
													v276 = splat(if v268 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v277 = v276;
											v278 = and_r(v259, v277);
											v279 = any(&v278);
											if v279 {
												'b58: {
													v281 = (v260 == 1u32);
													if v281 {
														v284 = (((v90 as u64)) as *const u32).read_unaligned();
														v286 = bsl_r(v278, splat(if ((v284 == 1u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
														v289 = v286;
														break 'b58;
													} else {
														v289 = splat(if v281 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v291 = and_r(v289, ne64(v62, splat64(0u64 as u64)));
													v294 = and_r(v291, cne_r(v64, splat(2u32 as u32)));
													v295 = and_r(v278, v294);
													v296 = any(&v295);
													if v296 {
														v299 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v303 = i2335d2297696ed9a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v295, v62, splat(((((v299.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v305 = ne64(v303, splat64(0u64 as u64));
														v306 = and_r(v295, v305);
														v307 = any(&v306);
														if v307 {
															'b73: {
																v314 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v315 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, a0, 0u32);
																v316 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v317 = (l64(v303)[first(&v306) & 7] as u64);
																v319 = eq64(v303, splat64(v317 as u64));
																v320 = bic_r(v306, v319);
																v321 = any(&v320);
																if v321 {
																	i24b9d1c835c8b5d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v303, splat64(v315 as u64));
																	v325 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																} else {
																	i6d9bd31146c082b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v317, v315);
																	v329 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v306, 8);
															(((v85 as u64)) as *mut u32).write_unaligned(5u32);
															v334 = a0.wrapping_add(340u64);
															v336 = add64(v303, splat64(136u64 as u64));
															v338 = sub64(v336, v62);
															(((v334 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v338); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v306)] as u32));
															v342 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v81 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v306)] as u32));
															v344 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v345 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v83 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v306)] as u32));
															v347 = orr_r(v261, v306);
															v310 = v347;
															break 'b68;
														} else {
															v310 = v261;
															break 'b68;
														}
													} else {
														v310 = v261;
														break 'b68;
													}
												}
												'b75: {
													v311 = bic_r(v278, v310);
													v312 = any(&v311);
													if v312 {
														v349 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v311, 80);
														v351 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v352 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v353 = v352;
														v354 = bic_r(v311, v353);
														v355 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
														v358 = bsl_r(v354, v357, splat(0u32 as u32));
														(v365, v366, v367) = (v311, 0u32, v310);
														'l74: loop {
															v368 = any(&v365);
															if v368 {
																v371 = clt_r(splat(v366 as u32), v358);
																v372 = and_r(v365, v371);
																v373 = any(&v372);
																if v373 {
																	'b84: {
																		v376 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v372, v51, v366);
																		v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v372);
																		v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v372);
																		v381 = (v260 == 0u32);
																		if v381 {
																			v384 = ceq_r(v380, splat(2u32 as u32));
																			v385 = v384;
																			v386 = and_r(v372, v385);
																			v387 = (((base_on(&v386, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v390 = and_r(and_r(v384, cge_r(v378, splat(v387 as u32))), splat(1));
																			v400 = v390;
																			break 'b84;
																		} else {
																			v392 = ceq_r(v380, splat(0u32 as u32));
																			v393 = v392;
																			v394 = and_r(v372, v393);
																			v395 = (((base_on(&v394, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v398 = and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1));
																			v400 = v398;
																			break 'b84;
																		}
																	}
																	v401 = cne_r(v400, R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v372, 0u32, v401);
																	'l85: loop {
																		'b90: {
																			v406 = any(&v403);
																			if v406 {
																				'b91: {
																					v417 = (((v90 as u64)) as *const u32).read_unaligned();
																					v418 = (v404 < v417);
																					if v418 {
																						v421 = bsl_r(v403, v405, splat(if v418 { u32::MAX } else { 0 }));
																						v424 = v421;
																						break 'b91;
																					} else {
																						v424 = splat(if v418 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v425 = v424;
																				v426 = and_r(v403, v425);
																				v427 = any(&v426);
																				if v427 {
																					v429 = add64(v376, splat64(8u64 as u64));
																					v433 = lda_u16(add64(v429, splat64(((2u32.wrapping_mul(v404) as u64)) as u64)), v426);
																					v434 = v433;
																					v436 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v443 = bsl_r(v426, ceq_r(v434, splat(((((v436.wrapping_shr(((4u32.wrapping_mul(v404) as u64)) as u32) as u32)) & 15u32)) as u32)), v405);
																					v444 = bic_r(v426, v367);
																					v445 = any(&v444);
																					if v445 {
																						v448 = v404.wrapping_add(1u32);
																						(v403, v404, v405) = (v444, v448, v443);
																						continue 'l85;
																					} else {
																						v408 = v443;
																						break 'b90;
																					}
																				} else {
																					v408 = v405;
																					break 'b90;
																				}
																			} else {
																				v408 = v405;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v409 = bic_r(v372, v367);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v367);
																			v415 = any(&v414);
																			if v415 {
																				if v381 {
																					(((v85 as u64)) as *mut u32).write_unaligned(4u32);
																					i858d3d2bc1668003(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, splat64(a0 as u64), v376);
																					v459 = orr_r(v367, v414);
																					v453 = v459;
																					break 'b98;
																				} else {
																					if v415 {
																						'b109: {
																							if v415 {
																								v484 = (((v90 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v484)) {
																									(v464, v465) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v466 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, a0, v465);
																										v468 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v464, splat64(((v466 as u64)) as u64));
																										if v415 {
																											v490 = v465.wrapping_add(1u32);
																											if v415 {
																												v493 = (((v90 as u64)) as *const u32).read_unaligned();
																												if ((v490 < v493)) {
																													(v464, v465) = (v468, v490);
																													continue 'l110;
																												} else {
																													v470 = v468;
																													break 'b109;
																												}
																											} else {
																												v470 = v468;
																												break 'b109;
																											}
																										} else {
																											v470 = v468;
																											break 'b109;
																										}
																									}
																								} else {
																									v470 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v470 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v471 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v366, v470);
																						(((v85 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v366);
																						(((v81 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v471, (32u64 as u32) % 64))))[last(&v414)] as u32));
																						v478 = (((v81 as u64)) as *const u32).read_unaligned();
																						(((v83 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v478 as u32), (lo::<1, 2>(v471))))[last(&v414)] as u32));
																						v482 = orr_r(v367, v414);
																						v453 = v482;
																						break 'b98;
																					} else {
																						v453 = v367;
																						break 'b98;
																					}
																				}
																			} else {
																				v453 = v367;
																				break 'b98;
																			}
																		}
																		v454 = bic_r(v372, v453);
																		v455 = any(&v454);
																		if v455 {
																			v499 = v366.wrapping_add(1u32);
																			(v365, v366, v367) = (v454, v499, v453);
																			continue 'l74;
																		} else {
																			v361 = v453;
																			break 'b75;
																		}
																	}
																} else {
																	v361 = v367;
																	break 'b75;
																}
															} else {
																v361 = v367;
																break 'b75;
															}
														}
													} else {
														v361 = v310;
														break 'b75;
													}
												}
												v362 = bic_r(v278, v361);
												v363 = any(&v362);
												if v363 {
													v502 = v260.wrapping_add(1u32);
													(v259, v260, v261) = (v362, v502, v361);
													continue 'l39;
												} else {
													v264 = v361;
													break 'b47;
												}
											} else {
												v264 = v261;
												break 'b47;
											}
										} else {
											v264 = v261;
											break 'b47;
										}
									}
									v265 = bic_r(v209, v264);
									v266 = any(&v265);
									if v266 {
										v506 = ceq_r(v222, splat(0u32 as u32));
										v507 = and_r(v265, v506);
										v508 = orr_r(v264, v507);
										v509 = bic_r(v265, v508);
										v510 = any(&v509);
										if v510 {
											(v515, v516, v517) = (v509, v66, v68);
											'l57: loop {
												'b65: {
													v518 = any(&v515);
													if v518 {
														v526 = clt_r(v516, v517);
														v527 = and_r(v515, v526);
														v528 = any(&v527);
														if v528 {
															v532 = R(core::array::from_fn(|r| vshlq_u32(add_r(v516, v517).0[r], vdupq_n_s32(-1))));
															v533 = i19dfd0fd042a66c5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v527, splat64(a0 as u64), v51, v532, v222);
															v535 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v533.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v536 = and_r(v527, v535);
															v537 = bic_r(v527, v535);
															v539 = bsl_r(v536, add_r(v532, splat(1u32 as u32)), v516);
															v540 = bsl_r(v537, v532, v517);
															v541 = bic_r(v527, v508);
															(v515, v516, v517) = (v541, v539, v540);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v85 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v222)[last(&v509)] as u32));
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v516)[last(&v509)] as u32));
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
}

/// `ix_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd4fde3dcdd79661(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v10 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v17 = lda_u32(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 1]))), v2);
	v21 = lo::<1, 2>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd89b4b438e4f154(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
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
		v4 = k;
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd950ddf34382993(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v38: bool;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: bool;
	let mut v44: bool;
	let mut v72: bool;
	let mut v106: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v56: u32;
	let mut v68: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v64: u32;
	let mut v65: bool;
	let mut v66: bool;
	let mut v126: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v165: u32;
	let mut v76: u32;
	let mut v90: bool;
	let mut v127: u64;
	let mut v128: u32;
	let mut v131: u64;
	let mut v170: u32;
	let mut v213: u64;
	let mut v79: bool;
	let mut v91: u64;
	let mut v92: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v157: u32;
	let mut v84: bool;
	let mut v182: u64;
	let mut v183: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v198: u32;
	let mut v200: u32;
	let mut v217: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v225: u32;
	let mut v205: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v259: u32;
	let mut v236: u32;
	let mut v237: bool;
	let mut v240: bool;
	let mut v262: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v249: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(6912);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, false);
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						'b16: {
							v47 = v21.wrapping_add(56u64);
							v48 = (((v21 as u64)) as *const u32).read_unaligned();
							v52 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v29, v47.wrapping_add((((v48 as u64)).wrapping_mul(32u64))));
							v53 = (v52 == v24);
							v54 = (0u32 < v52);
							if v54 {
								v72 = v53;
								break 'b16;
							} else {
								v72 = v54;
								break 'b16;
							}
						}
						'b31: {
							if v72 {
								v56 = 0u32;
								'l30: loop {
									v57 = (((v21 as u64)) as *const u32).read_unaligned();
									v60 = v47.wrapping_add((((v57 as u64)).wrapping_mul(32u64)));
									v64 = (((v60.wrapping_add((((v56 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v65 = (v64 == v56);
									v66 = any(&v4);
									if v66 {
										v76 = v56.wrapping_add(1u32);
										if v66 {
											'b65: {
												v79 = (v76 < v52);
												if v79 {
													v84 = v65;
													break 'b65;
												} else {
													v84 = v79;
													break 'b65;
												}
											}
											if v84 {
												v56 = v76;
												continue 'l30;
											} else {
												v68 = v65;
												break 'b31;
											}
										} else {
											v68 = v65;
											break 'b31;
										}
									} else {
										v68 = v65;
										break 'b31;
									}
								}
							} else {
								v68 = v53;
								break 'b31;
							}
						}
						'b48: {
							if v30 {
								v90 = v30;
								break 'b48;
							} else {
								v90 = v68;
								break 'b48;
							}
						}
						v91 = v21.wrapping_add(36u64);
						v92 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v91.wrapping_add((((v92 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v97 = v21.wrapping_add(16u64);
						v98 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v21 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(1u32));
						(((v97.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v52);
						v43 = v90;
						break 'b9;
					}
				}
				v44 = any(&v4);
				if v44 {
					v106 = v29.wrapping_add(1u32);
					if v44 {
						if ((v106 < v26)) {
							(v29, v30) = (v106, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = false;
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b19: {
			if ((v24 <= 8u32)) {
				if ((!v38)) {
					'b34: {
						if v39 {
							if ((0u32 < v24)) {
								v126 = 0u32;
								'l42: loop {
									v127 = v21.wrapping_add(56u64);
									v128 = (((v21 as u64)) as *const u32).read_unaligned();
									v131 = v127.wrapping_add((((v128 as u64)).wrapping_mul(32u64)));
									(((v131.wrapping_add((((v126 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v126);
									if v39 {
										v157 = v126.wrapping_add(1u32);
										if v39 {
											if ((v157 < v24)) {
												v126 = v157;
												continue 'l42;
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
					v137 = v21.wrapping_add(36u64);
					v138 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v21.wrapping_add(16u64);
					v144 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v21 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v24);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v122 = (cx.fp as u64).wrapping_add(6916);
			v123 = (((v21 as u64)) as *const u32).read_unaligned();
			(((v122 as u64)) as *mut u32).write_unaligned(v123);
			if v39 {
				if v27 {
					v165 = 0u32;
					'l43: loop {
						'b59: {
							v170 = (((v20.wrapping_add(((64u32.wrapping_add(v165.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v170 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v39 {
									v182 = v21.wrapping_add(36u64);
									v183 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v182.wrapping_add((((v183 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v170);
									v188 = v21.wrapping_add(16u64);
									v189 = (((v21 as u64)) as *const u32).read_unaligned();
									v192 = v188.wrapping_add((((v189 as u64)).wrapping_mul(4u64)));
									v193 = v21.wrapping_add(56u64);
									v194 = (((v21 as u64)) as *const u32).read_unaligned();
									v198 = iea442454eaee5492(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v165, v193.wrapping_add((((v194 as u64)).wrapping_mul(32u64))));
									(((v192 as u64)) as *mut u32).write_unaligned(v198);
									v200 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v21 as u64)) as *mut u32).write_unaligned(v200.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v39 {
							v205 = v165.wrapping_add(1u32);
							if v39 {
								if ((v205 < v26)) {
									v165 = v205;
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v39 {
			'b64: {
				v213 = (cx.fp as u64).wrapping_add(6924);
				(((v213 as u64)) as *mut u32).write_unaligned(0u32);
				if v39 {
					if v27 {
						v217 = 0u32;
						'l70: loop {
							'b82: {
								v219 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 != 0u32);
								if v220 {
									v236 = (((v20.wrapping_add(((64u32.wrapping_add(v217.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v237 = (v236 == 32u32);
									v240 = v237;
									break 'b82;
								} else {
									v240 = v220;
									break 'b82;
								}
							}
							'b85: {
								if v240 {
									v244 = 1u32;
									break 'b85;
								} else {
									v244 = 0u32;
									break 'b85;
								}
							}
							v245 = (((v213 as u64)) as *const u32).read_unaligned();
							(((v213 as u64)) as *mut u32).write_unaligned(v245.wrapping_add(v244));
							if v39 {
								v249 = v217.wrapping_add(1u32);
								if v39 {
									if ((v249 < v26)) {
										v217 = v249;
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v222 = (cx.fp as u64).wrapping_add(6920);
				v223 = (((v213 as u64)) as *const u32).read_unaligned();
				v225 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v225 == 3u32)) {
					v259 = v24;
					break 'b79;
				} else {
					v259 = 0u32;
					break 'b79;
				}
			}
			(((v222 as u64)) as *mut u32).write_unaligned(v223.wrapping_add(v259));
			v262 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v21 as u64) as *const u8, (v262 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

