//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i00ac02df1cba402a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i00eeff4b0697fd97(cx: Cx) {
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
	ia2b2406c9cebe5b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i00f24337d5b2621a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ife2787b18c585524(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i013ab81619e4511e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v144: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v157: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v193: u32;
	let mut v194: bool;
	let mut v245: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v295: R<2>;
	let mut v296: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v260: bool;
	let mut v297: bool;
	let mut v210: u32;
	let mut v214: u32;
	let mut v215: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v265: u32;
	let mut v270: u32;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v345: R<2>;
	let mut v346: u32;
	let mut v233: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v306: u32;
	let mut v310: u32;
	let mut v311: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v317: u32;
	let mut v319: bool;
	let mut v347: bool;
	let mut v238: R<2>;
	let mut v240: u32;
	let mut v284: u32;
	let mut v322: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v356: u32;
	let mut v360: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v387: bool;
	let mut v292: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v402: u32;
	let mut v405: u32;
	let mut v409: u32;
	let mut v413: u32;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v342: u32;
	let mut v377: u32;
	let mut v422: bool;
	let mut v433: R<2>;
	let mut v434: u32;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v440: bool;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v575: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v550: u32;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v453: u32;
	let mut v457: u32;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v471: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v477: u32;
	let mut v592: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v603: u32;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v611: R<2>;
	let mut v612: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v617: u64;
	let mut v619: i64;
	let mut v620: i32;
	let mut v622: u32;
	let mut v625: i64;
	let mut v626: u32;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v931: u64;
	let mut v932: u32;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v650: bool;
	let mut v664: R<2>;
	let mut v665: u32;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v973: u64;
	let mut v975: u32;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: bool;
	let mut v547: u32;
	let mut v498: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v674: bool;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v983: u64;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v928: u32;
	let mut v523: u32;
	let mut v527: u32;
	let mut v528: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v534: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v682: u32;
	let mut v687: u32;
	let mut v691: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v710: u32;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v716: u32;
	let mut v540: bool;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v545: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v738: u64;
	let mut v739: u32;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v744: R<2>;
	let mut v925: u32;
	let mut v745: bool;
	let mut v773: bool;
	let mut v747: R<2>;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v748: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v762: u64;
	let mut v763: u32;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: u32;
	let mut v768: R<2>;
	let mut v769: u32;
	let mut v771: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v785: bool;
	let mut v888: R<2>;
	let mut v889: u32;
	let mut v890: R<2>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v832: bool;
	let mut v793: u32;
	let mut v795: R<2>;
	let mut v798: R<2>;
	let mut v891: bool;
	let mut v837: u32;
	let mut v838: u32;
	let mut v839: bool;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v845: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v893: R<2>;
	let mut v851: bool;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v805: u32;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v861: R<2>;
	let mut v867: R<2>;
	let mut v914: u32;
	let mut v917: R<2>;
	let mut v919: R<4>;
	let mut v920: R<2>;
	let mut v868: bool;
	let mut v873: R<2>;
	let mut v875: R<2>;
	let mut v881: R<2>;
	let mut v883: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (cx.fp as u64).wrapping_add(7936);
	v89 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v27, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v27, v133);
		v135 = bic_r(v27, v134);
		v136 = any(&v135);
		if v136 {
			v148 = cne_r(v116, splat(0u32 as u32));
			v149 = and_r(v135, v148);
			v150 = orr_r(v134, v149);
			v151 = bic_r(v135, v150);
			v152 = any(&v151);
			if v152 {
				v155 = (cx.fp as u64).wrapping_add(26880);
				idca692cf6ee881ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				v160 = (((v155.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v162 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v163 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v162);
				v164 = id6ef84928ce932ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v166 = (((v163.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v167 = v163.wrapping_add(504u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				(v171, v172) = (v151, 0u32);
				'l13: loop {
					'b18: {
						v173 = any(&v171);
						if v173 {
							v176 = splat(if ((v172 < v164)) { u32::MAX } else { 0 });
							v177 = and_r(v171, v176);
							v178 = any(&v177);
							if v178 {
								'b23: {
									v182 = 2784u32.wrapping_add(16u32.wrapping_mul(v172));
									v185 = (((v163.wrapping_add(((v182 as u64))) as u64)) as *const u32).read_unaligned();
									v189 = (((v163.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v193 = (((v163.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (v193 == 0u32);
									if v194 {
										v198 = bsl_r(v177, splat(if ((v189 > 0u32)) { u32::MAX } else { 0 }), splat(if v194 { u32::MAX } else { 0 }));
										v201 = v198;
										break 'b23;
									} else {
										v201 = splat(if v194 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v202 = v201;
									v203 = and_r(v177, v202);
									v204 = any(&v203);
									if v204 {
										'b40: {
											v210 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
											v214 = (((v163.wrapping_add(((v210.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (v214 != 0u32);
											v216 = splat(if v215 { u32::MAX } else { 0 });
											v217 = and_r(v203, v216);
											v218 = any(&v217);
											if v218 {
												v233 = i82956a2cc830246d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v217, v163, v210);
												v234 = bsl_r(v217, splat(if v233 { u32::MAX } else { 0 }), splat(if v215 { u32::MAX } else { 0 }));
												v237 = v234;
												break 'b40;
											} else {
												v237 = splat(if v215 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v238 = bsl_r(v203, v237, splat(if false { u32::MAX } else { 0 }));
										v221 = v238;
										break 'b35;
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v224 = v163.wrapping_add(((v182.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v177, v225);
								v228 = (words2(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[first(&v177) & 7] as u32);
								(((v224 as u64)) as *mut u32).write_unaligned(v228);
								v230 = bic_r(v177, v150);
								v231 = any(&v230);
								if v231 {
									v240 = v172.wrapping_add(1u32);
									(v171, v172) = (v230, v240);
									continue 'l13;
								} else {
									(v243, v244) = (v151, 0u32);
									break 'b18;
								}
							} else {
								(v243, v244) = (v151, 0u32);
								break 'b18;
							}
						} else {
							(v243, v244) = (v151, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v245 = any(&v243);
							if v245 {
								v248 = splat(if ((v244 < v164)) { u32::MAX } else { 0 });
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									'b36: {
										v254 = 2784u32.wrapping_add(16u32.wrapping_mul(v244));
										v257 = v163.wrapping_add(((v254.wrapping_add(8u32) as u64)));
										v258 = (((v257 as u64)) as *const u32).read_unaligned();
										v260 = (((v258 & 1u32)) != 0u32);
										if v260 {
											v265 = (((v163.wrapping_add(((v254 as u64))) as u64)) as *const u32).read_unaligned();
											v270 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v265)) as u64))) as u64)) as *const u32).read_unaligned();
											v274 = (((v163.wrapping_add(((v270.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v275 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v249, v163, v164, v166, v274, v274);
											v276 = bsl_r(v249, splat(if v275 { u32::MAX } else { 0 }), splat(if v260 { u32::MAX } else { 0 }));
											v279 = v276;
											break 'b36;
										} else {
											v279 = splat(if v260 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v280 = v279;
										v281 = and_r(v249, v280);
										v282 = any(&v281);
										if v282 {
											v284 = (((v257 as u64)) as *const u32).read_unaligned();
											(((v257 as u64)) as *mut u32).write_unaligned(((v284 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v289 = bic_r(v249, v150);
									v290 = any(&v289);
									if v290 {
										v292 = v244.wrapping_add(1u32);
										(v243, v244) = (v289, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v151, 0u32);
										break 'b26;
									}
								} else {
									(v295, v296) = (v151, 0u32);
									break 'b26;
								}
							} else {
								(v295, v296) = (v151, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = splat(if ((v296 < v164)) { u32::MAX } else { 0 });
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b50: {
											v306 = 2784u32.wrapping_add(16u32.wrapping_mul(v296));
											v310 = (((v163.wrapping_add(((v306.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = (v310 == 0u32);
											v312 = splat(if v311 { u32::MAX } else { 0 });
											v313 = and_r(v301, v312);
											v317 = (((base_on(&v313, (v163.wrapping_add(((v306.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v319 = (v311 & ((v317 > 0u32)));
											if v319 {
												v322 = ieb31bae5a8fe2545(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v301, v163, v164, v166, v296);
												v323 = bsl_r(v301, splat(if v322 { u32::MAX } else { 0 }), splat(if v319 { u32::MAX } else { 0 }));
												v326 = v323;
												break 'b50;
											} else {
												v326 = splat(if v319 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v327 = v326;
											v328 = and_r(v301, v327);
											v329 = any(&v328);
											if v329 {
												v333 = v163.wrapping_add(((v306.wrapping_add(8u32) as u64)));
												v334 = (((v333 as u64)) as *const u32).read_unaligned();
												(((v333 as u64)) as *mut u32).write_unaligned(((v334 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v339 = bic_r(v301, v150);
										v340 = any(&v339);
										if v340 {
											v342 = v296.wrapping_add(1u32);
											(v295, v296) = (v339, v342);
											continue 'l26;
										} else {
											(v345, v346) = (v151, 0u32);
											break 'b39;
										}
									} else {
										(v345, v346) = (v151, 0u32);
										break 'b39;
									}
								} else {
									(v345, v346) = (v151, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v347 = any(&v345);
									if v347 {
										v350 = splat(if ((v346 < v164)) { u32::MAX } else { 0 });
										v351 = and_r(v345, v350);
										v352 = any(&v351);
										if v352 {
											'b63: {
												v356 = 2784u32.wrapping_add(16u32.wrapping_mul(v346));
												v360 = (((v163.wrapping_add(((v356.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v363 = splat(if ((((v360 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v364 = and_r(v351, v363);
												v365 = any(&v364);
												if v365 {
													(((v163.wrapping_add(((v356.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v374 = bic_r(v351, v150);
											v375 = any(&v374);
											if v375 {
												v377 = v346.wrapping_add(1u32);
												(v345, v346) = (v374, v377);
												continue 'l39;
											} else {
												(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v387 = any(&v380);
										if v387 {
											v396 = splat(if ((v381 < v164)) { u32::MAX } else { 0 });
											v397 = and_r(v380, v396);
											v398 = any(&v397);
											if v398 {
												'b76: {
													v402 = 2784u32.wrapping_add(16u32.wrapping_mul(v381));
													v405 = (((v163.wrapping_add(((v402 as u64))) as u64)) as *const u32).read_unaligned();
													v409 = (((v163.wrapping_add(((v402.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v413 = (((v163.wrapping_add(((v402.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v415 = splat(if ((v413 != 0u32)) { u32::MAX } else { 0 });
													v416 = and_r(v397, v415);
													v417 = bic_r(v397, v416);
													v418 = bic_r(v417, v150);
													v419 = any(&v418);
													if v419 {
														v422 = i2515cbbca9e2199f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v418, v163, v164, v166, v381);
														(v433, v434, v435, v436, v437, v438, v439) = (v418, 0u32, v382, v383, v384, v385, v386);
														'l75: loop {
															v440 = any(&v433);
															if v440 {
																v443 = splat(if ((v434 < v409)) { u32::MAX } else { 0 });
																v444 = and_r(v433, v443);
																v445 = any(&v444);
																if v445 {
																	'b101: {
																		'b97: {
																			v453 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v405.wrapping_add(v434))) as u64))) as u64)) as *const u32).read_unaligned();
																			v457 = (((v163.wrapping_add(((v453.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v459 = splat(if ((v457 == 0u32)) { u32::MAX } else { 0 });
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = splat(if ((v457 == 2u32)) { u32::MAX } else { 0 });
																			v464 = and_r(v461, v463);
																			v465 = bsl_r(v464, splat(3u32 as u32), splat(0u32 as u32));
																			v466 = orr_r(v460, v464);
																			v467 = bic_r(v461, v466);
																			v471 = (((base_on(&v467, (v163.wrapping_add(((v453.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v473 = splat(if ((v471 == 4294967295u32)) { u32::MAX } else { 0 });
																			v474 = bic_r(v467, v473);
																			v477 = (words2(bsl_r(v467, bsl_r(v474, splat(2u32 as u32), splat(1u32 as u32)), v465))[first(&v444) & 7] as u32);
																			if v422 {
																				if ((v477 == 3u32)) {
																					(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v445 {
																			'b115: {
																				if ((v477 == 0u32)) {
																					v498 = bsl_r(v444, add_r(v435, splat(1u32 as u32)), v435);
																					(v502, v503, v504, v505) = (v498, v436, v437, v438);
																					break 'b115;
																				} else {
																					if ((v477 == 1u32)) {
																						v509 = bsl_r(v444, add_r(v436, splat(1u32 as u32)), v436);
																						(v502, v503, v504, v505) = (v435, v509, v437, v438);
																						break 'b115;
																					} else {
																						if ((v477 == 2u32)) {
																							v514 = bsl_r(v444, add_r(v437, splat(1u32 as u32)), v437);
																							(v502, v503, v504, v505) = (v435, v436, v514, v438);
																							break 'b115;
																						} else {
																							v517 = bsl_r(v444, add_r(v438, splat(1u32 as u32)), v438);
																							(v502, v503, v504, v505) = (v435, v436, v437, v517);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v506 = (v477 == 2u32);
																				if v506 {
																					'b133: {
																						v523 = (((v163.wrapping_add(((v453.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v527 = (((v163.wrapping_add(((v453.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v528 = (v523 == v527);
																						v529 = splat(if v528 { u32::MAX } else { 0 });
																						v530 = bic_r(v444, v529);
																						v531 = any(&v530);
																						if v531 {
																							v540 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v530, v163, v164, v166, v523, v527);
																							v541 = bsl_r(v530, splat(if v540 { u32::MAX } else { 0 }), splat(if v528 { u32::MAX } else { 0 }));
																							v544 = v541;
																							break 'b133;
																						} else {
																							v544 = splat(if v528 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v545 = bsl_r(v444, v544, splat(if v506 { u32::MAX } else { 0 }));
																					v534 = v545;
																					break 'b130;
																				} else {
																					v534 = splat(if v506 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v535 = v534;
																			v536 = and_r(v444, v535);
																			v538 = bsl_r(v536, add_r(v439, splat(1u32 as u32)), v439);
																			(v486, v487, v488, v489, v490) = (v502, v503, v504, v505, v538);
																			break 'b101;
																		} else {
																			(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																			break 'b101;
																		}
																	}
																	v491 = bic_r(v444, v150);
																	v492 = any(&v491);
																	if v492 {
																		v547 = v434.wrapping_add(1u32);
																		(v433, v434, v435, v436, v437, v438, v439) = (v491, v547, v486, v487, v488, v489, v490);
																		continue 'l75;
																	} else {
																		(v425, v426, v427, v428, v429) = (v486, v487, v488, v489, v490);
																		break 'b76;
																	}
																} else {
																	(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																	break 'b76;
																}
															} else {
																(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																break 'b76;
															}
														}
													} else {
														(v425, v426, v427, v428, v429) = (v382, v383, v384, v385, v386);
														break 'b76;
													}
												}
												v430 = bic_r(v397, v150);
												v431 = any(&v430);
												if v431 {
													v550 = v381.wrapping_add(1u32);
													(v380, v381, v382, v383, v384, v385, v386) = (v430, v550, v425, v426, v427, v428, v429);
													continue 'l53;
												} else {
													(v389, v390, v391, v392, v393) = (v425, v426, v427, v429, v428);
													break 'b66;
												}
											} else {
												(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
												break 'b66;
											}
										} else {
											(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
											break 'b66;
										}
									}
									if v152 {
										v554 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v389));
										v556 = add_r(v554, mul_r(splat(4u32 as u32), v390));
										v558 = add_r(v556, mul_r(splat(4u32 as u32), v391));
										(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v392, splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v575 = any(&v561);
												if v575 {
													v586 = splat(if ((v562 < v164)) { u32::MAX } else { 0 });
													v587 = and_r(v561, v586);
													v588 = any(&v587);
													if v588 {
														'b98: {
															v592 = 2784u32.wrapping_add(16u32.wrapping_mul(v562));
															v595 = (((v163.wrapping_add(((v592 as u64))) as u64)) as *const u32).read_unaligned();
															v599 = (((v163.wrapping_add(((v592.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v603 = (((v163.wrapping_add(((v592.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v605 = splat(if ((v603 != 0u32)) { u32::MAX } else { 0 });
															v606 = and_r(v587, v605);
															v607 = any(&v606);
															if v607 {
																v611 = bsl_r(v606, add_r(v563, splat(1u32 as u32)), v563);
																v612 = (cx.fp as u64).wrapping_add(44544);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v614 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																v615 = (cx.fp as u64).wrapping_add(50944);
																i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v614);
																v617 = (cx.fp as u64).wrapping_add(62976);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v619 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 0u32);
																v620 = (v619 as i32);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v622 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v622);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v625 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 1u32);
																v626 = (v625 as u32);
																v627 = ceq_r(v564, splat(0u32 as u32));
																v629 = orr_r(v627, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v620 as u32).0[r]), vreinterpretq_s32_u32(v565.0[r])))));
																v630 = ceq_r(splat(v620 as u32), v565);
																v634 = orr_r(v629, and_r(v630, clt_r(splat(v626 as u32), v566)));
																v635 = and_r(v606, v634);
																v636 = bsl_r(v635, splat(v620 as u32), v565);
																v637 = bsl_r(v635, splat(v626 as u32), v566);
																v638 = bsl_r(v635, splat(v603 as u32), v564);
																(v641, v642, v643, v644, v645) = (v606, v611, v638, v636, v637);
																break 'b98;
															} else {
																(v641, v642, v643, v644, v645) = (v58, v563, v564, v565, v566);
																break 'b98;
															}
														}
														'b112: {
															v646 = bic_r(v587, v641);
															v647 = bic_r(v646, v150);
															v648 = any(&v647);
															if v648 {
																v650 = i2515cbbca9e2199f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v647, v163, v164, v166, v562);
																(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v647, 0u32, v567, v568, v569, v570, v571, v572, v573, v574);
																'l111: loop {
																	v674 = any(&v664);
																	if v674 {
																		v677 = splat(if ((v665 < v599)) { u32::MAX } else { 0 });
																		v678 = and_r(v664, v677);
																		v679 = any(&v678);
																		if v679 {
																			'b137: {
																				'b136: {
																					v682 = v595.wrapping_add(v665);
																					v687 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v682)) as u64))) as u64)) as *const u32).read_unaligned();
																					v691 = (((v163.wrapping_add(((v687.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v692 = v687.wrapping_add(48u32);
																					v696 = (((v163.wrapping_add(((v687.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v698 = splat(if ((v696 == 0u32)) { u32::MAX } else { 0 });
																					v699 = and_r(v678, v698);
																					v700 = bic_r(v678, v699);
																					v702 = splat(if ((v696 == 2u32)) { u32::MAX } else { 0 });
																					v703 = and_r(v700, v702);
																					v704 = bsl_r(v703, splat(3u32 as u32), splat(0u32 as u32));
																					v705 = orr_r(v699, v703);
																					v706 = bic_r(v700, v705);
																					v710 = (((base_on(&v706, (v163.wrapping_add(((v687.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v712 = splat(if ((v710 == 4294967295u32)) { u32::MAX } else { 0 });
																					v713 = bic_r(v706, v712);
																					v716 = (words2(bsl_r(v706, bsl_r(v713, splat(2u32 as u32), splat(1u32 as u32)), v704))[first(&v678) & 7] as u32);
																					if v650 {
																						if ((v716 == 3u32)) {
																							(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v679 {
																					v738 = v163.wrapping_add(((v687.wrapping_add(8u32) as u64)));
																					v739 = (((v738 as u64)) as *const u32).read_unaligned();
																					(v742, v743, v744) = (v678, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v745 = any(&v742);
																							if v745 {
																								'b148: {
																									v773 = (v743 < 8u32);
																									if v773 {
																										v777 = bsl_r(v742, ceq_r(v744, splat(4294967295u32 as u32)), splat(if v773 { u32::MAX } else { 0 }));
																										v780 = v777;
																										break 'b148;
																									} else {
																										v780 = splat(if v773 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v781 = v780;
																								v782 = and_r(v742, v781);
																								v783 = any(&v782);
																								if v783 {
																									'b161: {
																										v785 = (v739 != 0u32);
																										if v785 {
																											v793 = (((v163.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v743))) as u64))) as u64)) as *const u32).read_unaligned();
																											v795 = bsl_r(v782, splat(if ((v793 == v739)) { u32::MAX } else { 0 }), splat(if v785 { u32::MAX } else { 0 }));
																											v798 = v795;
																											break 'b161;
																										} else {
																											v798 = splat(if v785 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v799 = v798;
																									v800 = and_r(v782, v799);
																									v801 = bsl_r(v800, splat(v743 as u32), v744);
																									v802 = bic_r(v782, v150);
																									v803 = any(&v802);
																									if v803 {
																										v805 = v743.wrapping_add(1u32);
																										(v742, v743, v744) = (v802, v805, v801);
																										continue 'l142;
																									} else {
																										v747 = v801;
																										break 'b147;
																									}
																								} else {
																									v747 = v744;
																									break 'b147;
																								}
																							} else {
																								v747 = v744;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v748 = bic_r(v678, v150);
																							if any(&v748) { (((v163.wrapping_add(((v687.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v747)[last(&v748)] as u32)); }
																							v753 = ceq_r(v747, splat(4294967295u32 as u32));
																							v754 = (v716 == 0u32);
																							v756 = and_r(v753, splat(if v754 { u32::MAX } else { 0 }));
																							v757 = and_r(v748, v756);
																							v759 = bsl_r(v757, add_r(v666, splat(1u32 as u32)), v666);
																							v762 = v163.wrapping_add(((v687.wrapping_add(28u32) as u64)));
																							v763 = (((base_on(&v748, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v765 = cgt_r(splat(v763 as u32), v667);
																							v766 = and_r(v748, v765);
																							v767 = (((base_on(&v766, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v768 = bsl_r(v766, splat(v767 as u32), v667);
																							v769 = if081202b281e0fbc(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v748, v163, v687);
																							v771 = bsl_r(v748, add_r(v668, splat(v769 as u32)), v668);
																							if v754 {
																								v809 = bsl_r(v748, add_r(v669, splat(1u32 as u32)), v669);
																								v811 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v669));
																								{ let i = words2(v811); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v818, v819, v820, v821, v822) = (v809, v670, v671, v672, v673);
																								break 'b153;
																							} else {
																								if ((v716 == 1u32)) {
																									v825 = bsl_r(v748, add_r(v670, splat(1u32 as u32)), v670);
																									v827 = add_r(v554, mul_r(splat(4u32 as u32), v670));
																									{ let i = words2(v827); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v818, v819, v820, v821, v822) = (v669, v825, v671, v672, v673);
																									break 'b153;
																								} else {
																									'b166: {
																										v832 = (v716 == 2u32);
																										if v832 {
																											'b172: {
																												v837 = (((base_on(&v748, (v163.wrapping_add(((v692.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v838 = (((base_on(&v748, (v738 as u64)) as u64)) as *const u32).read_unaligned();
																												v839 = (v837 == v838);
																												v840 = splat(if v839 { u32::MAX } else { 0 });
																												v841 = bic_r(v748, v840);
																												v842 = any(&v841);
																												if v842 {
																													v851 = i7f8808af1332058f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v841, v163, v164, v166, v837, v838);
																													v852 = bsl_r(v841, splat(if v851 { u32::MAX } else { 0 }), splat(if v839 { u32::MAX } else { 0 }));
																													v855 = v852;
																													break 'b172;
																												} else {
																													v855 = splat(if v839 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v856 = bsl_r(v748, v855, splat(if v832 { u32::MAX } else { 0 }));
																											v845 = v856;
																											break 'b166;
																										} else {
																											v845 = splat(if v832 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v846 = v845;
																										v847 = and_r(v748, v846);
																										v848 = bic_r(v748, v846);
																										v849 = any(&v847);
																										if v849 {
																											v859 = bsl_r(v847, add_r(v671, splat(1u32 as u32)), v671);
																											v861 = add_r(v556, mul_r(splat(4u32 as u32), v671));
																											{ let i = words2(v861); stj_u32(v847, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v867 = v859;
																											break 'b179;
																										} else {
																											v867 = v671;
																											break 'b179;
																										}
																									}
																									v868 = any(&v848);
																									if v868 {
																										if v832 {
																											v873 = bsl_r(v848, add_r(v672, splat(1u32 as u32)), v672);
																											v875 = add_r(v556, mul_r(splat(4u32 as u32), v672));
																											{ let i = words2(v875); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v873, v673);
																											break 'b153;
																										} else {
																											v881 = bsl_r(v848, add_r(v673, splat(1u32 as u32)), v673);
																											v883 = add_r(v558, mul_r(splat(4u32 as u32), v673));
																											{ let i = words2(v883); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v881);
																											break 'b153;
																										}
																									} else {
																										(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v673);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v888, v889, v890) = (v748, 0u32, splat(v692 as u32));
																						'l158: loop {
																							'b171: {
																								v891 = any(&v888);
																								if v891 {
																									v896 = splat(if ((v889 < v691)) { u32::MAX } else { 0 });
																									v897 = and_r(v888, v896);
																									v898 = any(&v897);
																									if v898 {
																										v901 = add_r(v890, splat(8u32 as u32));
																										v904 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v897, v901), 1);
																										v909 = bsl_r(v897, add_r(v890, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v904)))), v890);
																										v910 = bic_r(v897, v150);
																										v911 = any(&v910);
																										if v911 {
																											v914 = v889.wrapping_add(1u32);
																											(v888, v889, v890) = (v910, v914, v909);
																											continue 'l158;
																										} else {
																											v893 = v909;
																											break 'b171;
																										}
																									} else {
																										v893 = v890;
																										break 'b171;
																									}
																								} else {
																									v893 = v890;
																									break 'b171;
																								}
																							}
																							if v650 {
																								v917 = add_r(v893, splat(12u32 as u32));
																								v919 = add64(splat64(v163 as u64), cat_w(v917, R([vdupq_n_u32(0); 2])));
																								v920 = ld_u32(base_on(&v748, 0u64.wrapping_add((v163 as u64))), ix_on(v748, v917), 1);
																								{ let i = words2(v917); stj_u32(v748, orr_r(v920, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							} else {
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																					break 'b137;
																				}
																			}
																			v733 = bic_r(v678, v150);
																			v734 = any(&v733);
																			if v734 {
																				v925 = v665.wrapping_add(1u32);
																				(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v733, v925, v725, v726, v727, v728, v729, v730, v731, v732);
																				continue 'l111;
																			} else {
																				(v653, v654, v655, v656, v657, v658, v659, v660) = (v725, v726, v727, v728, v729, v730, v731, v732);
																				break 'b112;
																			}
																		} else {
																			(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																			break 'b112;
																		}
																	} else {
																		(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																		break 'b112;
																	}
																}
															} else {
																(v653, v654, v655, v656, v657, v658, v659, v660) = (v567, v568, v569, v570, v571, v572, v573, v574);
																break 'b112;
															}
														}
														v661 = bic_r(v587, v150);
														v662 = any(&v661);
														if v662 {
															v928 = v562.wrapping_add(1u32);
															(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v661, v928, v642, v643, v644, v645, v653, v654, v655, v656, v657, v658, v659, v660);
															continue 'l77;
														} else {
															(v577, v578, v579, v580, v581, v582, v583) = (v642, v654, v653, v655, v643, v644, v645);
															break 'b88;
														}
													} else {
														(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
														break 'b88;
													}
												} else {
													(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
													break 'b88;
												}
											}
											if v152 {
												'b106: {
													v931 = v163.wrapping_add(476u64);
													v932 = id55172bcdb7215b7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v163, v164);
													(((v931 as u64)) as *mut u32).write_unaligned(v932);
													(((v163.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v577)[last(&v151)] as u32));
													(((v163.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v578)[last(&v151)] as u32));
													(((v163.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v389)[last(&v151)] as u32));
													(((v167 as u64)) as *mut u32).write_unaligned(v168);
													(((v163.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v390)[last(&v151)] as u32));
													(((v163.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v554)[last(&v151)] as u32));
													(((v163.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v391)[last(&v151)] as u32));
													(((v163.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v556)[last(&v151)] as u32));
													(((v163.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v393)[last(&v151)] as u32));
													(((v163.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v558)[last(&v151)] as u32));
													(((v163.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v579)[last(&v151)] as u32));
													(((v163.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v392)[last(&v151)] as u32));
													(((v163.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v580)[last(&v151)] as u32));
													v960 = cne_r(v581, splat(0u32 as u32));
													v961 = and_r(v151, v960);
													v962 = any(&v961);
													if v962 {
														(((v163.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v581)[last(&v961)] as u32));
														(((v163.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v582)[last(&v961)] as i32));
														(((v163.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v583)[last(&v961)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v973 = v113.wrapping_add(412u64);
												v975 = (((v163.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v973 as u64)) as *mut u32).write_unaligned(v975.wrapping_sub(320u32));
												v979 = cne_r(v577, splat(0u32 as u32));
												v980 = and_r(v151, v979);
												v981 = any(&v980);
												if v981 {
													v983 = v113.wrapping_add(360u64);
													(((v983 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v581))[last(&v980)] as u32));
													return ;
												} else {
													return ;
												}
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							}
						}
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i013fd734ac241b65(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i01707e7beed66216(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v164: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v166: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v167: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<2>;
	let mut v185: R<2>;
	let mut v192: bool;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v194: R<2>;
	let mut v288: R<2>;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v248: R<2>;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v271: bool;
	let mut v285: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v282: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a5, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i4c7506acf17ed8a3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v62, v28, a2, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a1, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = id2d37891a97fc434(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v28, a2, a3, a4, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((cx.fp as u64).wrapping_add(11776), 368);
					v141 = fla((cx.fp as u64).wrapping_add(23552), 368);
					i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, a0, a5);
					v143 = fla((cx.fp as u64).wrapping_add(55296), 368);
					cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v32, 368);
					cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v32, 368);
					v146 = fla((cx.fp as u64).wrapping_add(12080), 368);
					{ let i = words2(iota(0)); stj_u32(v32, v48, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v148 = fla((cx.fp as u64).wrapping_add(12056), 368);
					v149 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v32, orr_r(v149, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v154 = fla((cx.fp as u64).wrapping_add(12040), 368);
					{ let i = words2(iota(0)); stj_u64(v32, v51, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v156 = fla((cx.fp as u64).wrapping_add(12048), 368);
					{ let i = words2(iota(0)); stj_u64(v32, v52, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v158 = ie10c09f108d8f973(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, v140);
					(v161, v162, v163) = (v32, v158, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v164 = any(&v161);
							if v164 {
								v170 = cne_r(v162, splat(4294967295u32 as u32));
								v171 = and_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b32: {
										v176 = cge_r(v162, v163);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v31);
										v180 = any(&v179);
										if v180 {
											(v189, v190, v191) = (v179, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v192 = any(&v189);
													if v192 {
														v199 = add_r(a1, splat(8u32 as u32));
														v202 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v189, v199), 1);
														v205 = and_r(clt_r(splat(v190 as u32), v202), v191);
														v206 = and_r(v189, v205);
														v207 = any(&v206);
														if v207 {
															'b42: {
																v212 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v190)));
																v213 = add_r(a1, splat(v212 as u32));
																v216 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v206, v213), 1);
																v218 = ceq_r(v216, splat(3u32 as u32));
																v219 = and_r(v206, v218);
																v220 = bic_r(v206, v218);
																v221 = any(&v219);
																if v221 {
																	v224 = id2d37891a97fc434(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v219, a0, v28, a2, a5, v162, v190);
																	v225 = add_r(v213, splat(4u32 as u32));
																	v228 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v219, v225), 1);
																	v231 = ic481edc8fbd0aa52(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v219, a0, v28, a2, a5, v162, and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v233 = bsl_r(v219, eq64(v224, v231), v191);
																	v236 = v233;
																	break 'b42;
																} else {
																	v236 = v191;
																	break 'b42;
																}
															}
															'b47: {
																v237 = any(&v220);
																if v237 {
																	'b48: {
																		v239 = ceq_r(v216, splat(4u32 as u32));
																		v242 = orr_r(v239, ceq_r(v216, splat(5u32 as u32)));
																		v243 = and_r(v220, v242);
																		v244 = bic_r(v220, v242);
																		v245 = any(&v243);
																		if v245 {
																			v252 = id2d37891a97fc434(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v243, a0, v28, a2, a5, v162, v190);
																			v253 = add_r(v213, splat(8u32 as u32));
																			v256 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v253), 1);
																			v257 = cat_w(v256, R([vdupq_n_u32(0); 2]));
																			v258 = add_r(v213, splat(12u32 as u32));
																			v261 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v258), 1);
																			v267 = bsl_r(v243, eq64(v252, orr_r(v257, shl64(cat_w(v261, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v236);
																			v270 = v267;
																			break 'b48;
																		} else {
																			v270 = v236;
																			break 'b48;
																		}
																	}
																	v271 = any(&v244);
																	if v271 {
																		v274 = ceq_r(v216, splat(1u32 as u32));
																		v275 = and_r(v244, v274);
																		v276 = any(&v275);
																		if v276 {
																			v279 = id2d37891a97fc434(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v275, a0, v28, a2, a5, v162, v190);
																			v280 = id2d37891a97fc434(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v275, a0, v28, a2, a3, a4, v190);
																			v282 = bsl_r(v275, eq64(v279, v280), v270);
																			v248 = v282;
																			break 'b47;
																		} else {
																			v248 = v270;
																			break 'b47;
																		}
																	} else {
																		v248 = v270;
																		break 'b47;
																	}
																} else {
																	v248 = v236;
																	break 'b47;
																}
															}
															v249 = bic_r(v206, v31);
															v250 = any(&v249);
															if v250 {
																v285 = v190.wrapping_add(1u32);
																(v189, v190, v191) = (v249, v285, v248);
																continue 'l31;
															} else {
																v194 = v248;
																break 'b39;
															}
														} else {
															v194 = v191;
															break 'b39;
														}
													} else {
														v194 = v191;
														break 'b39;
													}
												}
												v195 = v194;
												v196 = and_r(v179, v195);
												v197 = bsl_r(v196, v162, v163);
												v185 = v197;
												break 'b32;
											}
										} else {
											v185 = v163;
											break 'b32;
										}
									}
									v186 = bic_r(v171, v31);
									v187 = any(&v186);
									if v187 {
										v288 = ie10c09f108d8f973(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v186, v140);
										(v161, v162, v163) = (v186, v288, v185);
										continue 'l17;
									} else {
										v166 = v185;
										break 'b27;
									}
								} else {
									v166 = v163;
									break 'b27;
								}
							} else {
								v166 = v163;
								break 'b27;
							}
						}
						v167 = bsl_r(v32, v166, splat(4294967295u32 as u32));
						v37 = v167;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i019f7b1a9c980704(cx: Cx) {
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
	i224c0411ed2df510(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i01f9ffabd75820e3(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	'b3: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 8]; let xs = words2(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v6, v7);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i01fc33f8d3f24f51(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v149: u64;
	let mut v151: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v109 = cne_r(v77, splat(0u32 as u32));
			v110 = and_r(v96, v109);
			v111 = orr_r(v95, v110);
			v112 = bic_r(v96, v111);
			v113 = any(&v112);
			if v113 {
				v116 = (cx.fp as u64).wrapping_add(19968);
				v117 = (cx.fp as u64).wrapping_add(26880);
				ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v63, v66, false);
				v119 = (cx.fp as u64).wrapping_add(76800);
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
				core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
				v123 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
				v124 = (cx.fp as u64).wrapping_add(33792);
				v125 = v63.wrapping_add(4u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				v127 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v126);
				v128 = (cx.fp as u64).wrapping_add(35840);
				icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v127, v123);
				v130 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
				core::ptr::copy((v128 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v133 = (((v125 as u64)) as *const u32).read_unaligned();
				v134 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v133);
				v135 = (cx.fp as u64).wrapping_add(38144);
				v137 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v49, v137);
				v139 = (cx.fp as u64).wrapping_add(56832);
				core::ptr::copy((v124 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
				v141 = (((v139 as u64)) as *const u64).read_unaligned();
				v143 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = (cx.fp as u64).wrapping_add(41472);
				i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v138, v116, v143);
				v146 = (cx.fp as u64).wrapping_add(82944);
				core::ptr::copy((v146 as u64) as *const u8, (v144 as u64) as *mut u8, 104);
				core::ptr::copy((v144 as u64) as *const u8, (v135 as u64) as *mut u8, 104);
				v149 = (cx.fp as u64).wrapping_add(44800);
				i44f946d24e5dd1c0(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v116, v124, v134, v135);
				v151 = (cx.fp as u64).wrapping_add(89088);
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 360);
				ic971e38e6cad3633(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v112, v149, v134, v74);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `fx_hi`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i021643b640cda452(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	v0 = k;
	v14 = add64(a0, splat64(8u64 as u64));
	v15 = lda_u64(v14, v0);
	v21 = lda_u32(add64(v15, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
	v24 = ceq_r(v23, splat(2u32 as u32));
	v25 = v24;
	v26 = and_r(v0, v25);
	v28 = lda_u32(add64(a0, splat64(44u64 as u64)), v26);
	v30 = and_r(v24, ceq_r(v28, splat(1u32 as u32)));
	v31 = v30;
	v32 = and_r(v0, v31);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v32);
	v37 = and_r(v30, cne_r(v34, splat(0u32 as u32)));
	v38 = and_r(v0, v37);
	v39 = bic_r(v0, v37);
	v40 = lda_u64(v14, v38);
	v45 = lda_u32(add64(v40, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v38);
	return sub_r(v21, bsl_r(v39, splat(0u32 as u32), v45));
}

/// `ch_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i02355be4e87975e5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v71: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v91: R<4>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v122: R<4>;
	let mut v126: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(184u64 as u64));
			v20 = lda_u32(v19, v1);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v1, v22);
			v24 = bic_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((cx.fp as u64).wrapping_add(8192), 368);
					v32 = lda_u32(v19, v24);
					v33 = fla((cx.fp as u64).wrapping_add(39680), 368);
					v34 = fla((cx.fp as u64).wrapping_add(51456), 368);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v24, a0, v32);
						v43 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					} else {
						i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v24, v35, v32);
						v47 = fla((cx.fp as u64).wrapping_add(93184), 368);
						cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v24, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v24, 368);
				v51 = fla((cx.fp as u64).wrapping_add(39984), 368);
				{ let i = words2(iota(0)); stj_u32(v24, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v53 = fla((cx.fp as u64).wrapping_add(39960), 368);
				{ let i = words2(iota(0)); stj_u64(v24, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v55 = fla((cx.fp as u64).wrapping_add(39944), 368);
				{ let i = words2(iota(0)); stj_u64(v24, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v57 = fla((cx.fp as u64).wrapping_add(39952), 368);
				{ let i = words2(iota(0)); stj_u64(v24, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
				v59 = fla((cx.fp as u64).wrapping_add(63488), 368);
				cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v24, 368);
				v61 = fla((cx.fp as u64).wrapping_add(19968), 368);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v24, 368);
				cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v24, 368);
				v64 = ie10c09f108d8f973(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v24, v31);
				(v66, v67, v68) = (v24, v64, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(4294967295u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								'b17: {
									v80 = lda_u32(v19, v76);
									v81 = icd94f7992473602b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, a0, v80, v67);
									v82 = fla((cx.fp as u64).wrapping_add(39168), 80);
									v83 = (l64(a0)[first(&v76) & 7] as u64);
									v85 = eq64(a0, splat64(v83 as u64));
									v86 = bic_r(v76, v85);
									v87 = any(&v86);
									if v87 {
										i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, a0, v81);
										v91 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v76, 80);
										break 'b17;
									} else {
										i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, v83, v81);
										v95 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v76, 80);
										break 'b17;
									}
								}
								'b22: {
									v98 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v76, v82, v67, splat(2u32 as u32));
									v99 = eq64(v98, a3);
									v100 = v99;
									v101 = and_r(v76, v100);
									v102 = any(&v101);
									if v102 {
										'b23: {
											v104 = lda_u32(v19, v101);
											v105 = icd94f7992473602b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, a0, v104, v67);
											v106 = (l64(a0)[first(&v101) & 7] as u64);
											v108 = eq64(a0, splat64(v106 as u64));
											v109 = bic_r(v101, v108);
											v110 = any(&v109);
											if v110 {
												i6ea621fbc88bcccd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, a0, v105);
												v122 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v101, 80);
												break 'b23;
											} else {
												i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, v106, v105);
												v126 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v101, 80);
												break 'b23;
											}
										}
										v129 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v101, v82, v67, splat(3u32 as u32));
										v131 = bsl_r(v101, eq64(v129, a4), v99);
										v113 = v131;
										break 'b22;
									} else {
										v113 = v99;
										break 'b22;
									}
								}
								v114 = v113;
								v115 = and_r(v76, v114);
								v117 = bsl_r(v115, add_r(v68, splat(1u32 as u32)), v68);
								v118 = bic_r(v76, v23);
								v119 = any(&v118);
								if v119 {
									v133 = ie10c09f108d8f973(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v118, v31);
									(v66, v67, v68) = (v118, v133, v117);
									continue 'l9;
								} else {
									v71 = v117;
									break 'b14;
								}
							} else {
								v71 = v68;
								break 'b14;
							}
						} else {
							v71 = v68;
							break 'b14;
						}
					}
					v72 = bsl_r(v24, v71, splat(0u32 as u32));
					v29 = v72;
					break 'b5;
				}
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i799add3d1d398391(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, a1, a2, a3, a4);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `rl_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0236d588b614a445(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v46: u64;
	let mut v47: R<4>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: u32;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i2aed593c571aae8e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = id544577566c0a100(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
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
					v43 = 0u32;
					'l9: loop {
						v44 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v46 = ((v43 as u64)).wrapping_mul(8u64);
						v47 = add64(v44, splat64(v46 as u64));
						v48 = 11u32.wrapping_add(v43);
						v49 = id544577566c0a100(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v50 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i19ba7d5fdcfa69fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v49);
						v52 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v54 = i1ba14a977e037652(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v50, splat(a4 as u32), splat(v48 as u32));
						{ let i = words2(iota(0)); stj_u64(v36, v54, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v77 = v43.wrapping_add(1u32);
							if v37 {
								if ((v77 < 4u32)) {
									v43 = v77;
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
			v63 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v64 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v65 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v66 = i6cb08620cb216291(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), splat(v63 as u32), v64, v65);
			v68 = ceq_r(v66, R([vdupq_n_u32(0); 2]));
			v69 = and_r(v36, v68);
			v70 = bsl_w(v69, splat64((0i64 as i64) as u64), v35);
			v71 = orr_r(v34, v69);
			v72 = bic_r(v36, v71);
			v73 = any(&v72);
			if v73 {
				v85 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v86 = iad08665a72842e74(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v72, a0, v85);
				v87 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v88 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v92 = lda_u32(add64(v86, cat_w(add_r(v88, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
				v94 = bsl_w(v72, cat_w(v92, R([vdupq_n_u32(0); 2])), v70);
				v41 = v94;
				break 'b8;
			} else {
				v41 = v70;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `po_free`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0239f17253b4d2e2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = ibeaa16188dd25dfe(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let o = ld64n((cx.fp as u64).wrapping_add(9984) as u64); st64n((cx.fp as u64).wrapping_add(9984) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = i8a1bc4ab5a48d4e3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, a0, a1, a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `po_kf`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i02452c25c78a7478(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
		v32 = (cx.fp as u64).wrapping_add(8624);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64).wrapping_add(8628);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64).wrapping_add(8632);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64).wrapping_add(8636);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64).wrapping_add(8640);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64).wrapping_add(8644);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64).wrapping_add(8648);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64).wrapping_add(8652);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64).wrapping_add(8656);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64).wrapping_add(15360);
	core::ptr::copy((v30 as u64) as *const u8, (v104 as u64) as *mut u8, 216);
	return ;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i026ab69c6e031a7e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

