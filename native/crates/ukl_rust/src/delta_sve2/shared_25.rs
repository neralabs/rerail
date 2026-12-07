//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `atom_is`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5480055907d3a222(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: bool;
	let mut v122: bool;
	let mut v125: bool;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v84: u8;
	let mut v85: u32;
	let mut v86: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v78: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: u32;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = if850e9f16921dc56(cx, fp.wrapping_add(4096), v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = if850e9f16921dc56(cx, fp.wrapping_add(4096), v2, a0, a1);
		v38 = (fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (fp as u64).wrapping_add(2560);
		v41 = i0f88ce094599383f(cx, fp.wrapping_add(4096), v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v57 = (v41 != 4294967295u32);
			v60 = v57;
			break 'b6;
		} else {
			v60 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v60 {
			(v44, v45, v46, v47) = (v41, v36, v8, v14);
			'l9: loop {
				'b16: {
					if ((0u32 < v44)) {
						(v64, v65, v66, v67) = (v45, 0u32, v46, v47);
						'l15: loop {
							'b27: {
								'b22: {
									if ((v64 >= v37)) {
										break 'b22;
									} else {
										v84 = (((v17.wrapping_add(((v29.wrapping_add(v64) as u64))) as u64)) as *const u8).read_unaligned();
										v85 = (v84 as u32);
										v86 = (((v40 as u64)) as *const u32).read_unaligned();
										if ((v85 != ((v86.wrapping_shr(8u32.wrapping_mul(v65) as u32) & 255u32)))) {
											break 'b22;
										} else {
											(v94, v95) = (v66, v67);
											break 'b27;
										}
									}
								}
								v78 = orr_r(v66, v2);
								(v94, v95) = (v78, false);
								break 'b27;
							}
							v96 = bic_r(v2, v94);
							v97 = any(&v96);
							if v97 {
								v99 = v65.wrapping_add(1u32);
								v101 = if any(&v96) { v64.wrapping_add(1u32) } else { v64 };
								if v97 {
									if ((v99 < v44)) {
										(v64, v65, v66, v67) = (v101, v99, v94, v95);
										continue 'l15;
									} else {
										(v70, v71, v72) = (v94, v101, v95);
										break 'b16;
									}
								} else {
									(v70, v71, v72) = (v94, v101, v95);
									break 'b16;
								}
							} else {
								(v70, v71, v72) = (v94, v64, v95);
								break 'b16;
							}
						}
					} else {
						(v70, v71, v72) = (v46, v45, v47);
						break 'b16;
					}
				}
				v73 = bic_r(v2, v70);
				v74 = any(&v73);
				if v74 {
					'b28: {
						v109 = i0f88ce094599383f(cx, fp.wrapping_add(4096), v73, a2, v38, v40);
						v110 = if any(&v73) { v109 } else { v44 };
						v111 = (v109 != 0u32);
						if v111 {
							v115 = if any(&v73) { ((v110 != 4294967295u32)) } else { v111 };
							v118 = v115;
							break 'b28;
						} else {
							v118 = v111;
							break 'b28;
						}
					}
					if v118 {
						(v44, v45, v46, v47) = (v110, v71, v70, v72);
						continue 'l9;
					} else {
						(v50, v51, v52, v53) = (v70, v110, v71, v72);
						break 'b10;
					}
				} else {
					(v50, v51, v52, v53) = (v70, v44, v71, v72);
					break 'b10;
				}
			}
		} else {
			(v50, v51, v52, v53) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b17: {
		v54 = bic_r(v2, v50);
		v55 = (v51 == 0u32);
		if v55 {
			v122 = (v52 == v37);
			v125 = v122;
			break 'b17;
		} else {
			v125 = v55;
			break 'b17;
		}
	}
	return (if any(&v54) { v125 } else { v53 });
}

/// `wv_known_mask`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i54f889aac936aee1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v20 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11))) as u32)), R([vdupq_n_u32(0); 2]))), v23);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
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
		return v15;
	}
}

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i550bd511293df993(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: R<4>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = a2.wrapping_add(((v82.wrapping_mul(v51) as u64)));
								v143 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v143 as u64) as *mut u8, 176);
								v145 = fla((fp as u64).wrapping_add(27904), 32);
								cpy(at((fp as u64).wrapping_add(27904), iota(0), 32), [(v142 as u64); 8], &v112, 32);
								v148 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v149 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v112, v143, v148);
								v150 = fla((fp as u64).wrapping_add(27920), 32);
								v151 = ld_u64(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 32);
								v152 = (((fp as u64).wrapping_add(27920).wrapping_add(first(&v112) as u64 * 32)) as *const u64).read_unaligned();
								v156 = (((v149.wrapping_add(((v152 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v159 = v156;
								break 'b25;
							} else {
								v159 = v44;
								break 'b25;
							}
						}
						v161 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v159 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v161);
						if v62 {
							v164 = v82.wrapping_add(1u32);
							if v62 {
								if ((v164 < v47)) {
									v82 = v164;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i550c9916c9c5af56(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64, a5: u64, a6: R<4>, a7: bool, a8: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v742: R<4>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: R<4>;
	let mut v746: R<4>;
	let mut v747: u64;
	let mut v748: u64;
	let mut v749: R<4>;
	let mut v750: R<4>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: R<4>;
	let mut v21: R<2>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<4>;
	let mut v58: u32;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v64: R<2>;
	let mut v70: bool;
	let mut v103: bool;
	let mut v72: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v128: bool;
	let mut v701: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v150: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v708: R<2>;
	let mut v161: R<4>;
	let mut v754: u64;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v712: u64;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v309: R<4>;
	let mut v770: u64;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v330: R<2>;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v307: R<2>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v732: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v277: u32;
	let mut v333: bool;
	let mut v196: R<4>;
	let mut v760: u64;
	let mut v197: R<4>;
	let mut v755: u64;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v335: R<2>;
	let mut v734: u32;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v346: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v359: R<2>;
	let mut v378: R<2>;
	let mut v379: u32;
	let mut v380: R<2>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v431: R<4>;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v251: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: bool;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v637: R<2>;
	let mut v638: R<4>;
	let mut v639: R<4>;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v375: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<4>;
	let mut v656: R<4>;
	let mut v658: R<4>;
	let mut v659: R<4>;
	let mut v662: R<4>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v663: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v615: u32;
	let mut v668: R<4>;
	let mut v671: R<2>;
	let mut v675: R<4>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v685: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v761: u64;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<4>;
	let mut v505: R<4>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v516: R<4>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v691: R<4>;
	let mut v693: R<4>;
	let mut v695: R<4>;
	let mut v697: R<2>;
	let mut v529: R<4>;
	let mut v769: u64;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v558: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v568: R<2>;
	let mut v559: R<2>;
	let mut v599: R<2>;
	let mut v602: R<4>;
	let mut v604: R<4>;
	let mut v606: R<4>;
	let mut v608: R<4>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v572: R<4>;
	let mut v574: R<4>;
	let mut v575: R<4>;
	let mut v576: R<4>;
	let mut v577: R<4>;
	let mut v578: R<4>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<4>;
	let mut v584: R<4>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v570: R<2>;
	let mut v597: R<2>;
	'b4: {
		v7 = k;
		v742 = fla((fp as u64).wrapping_add(0), 4);
		v743 = (fp as u64).wrapping_add(0);
		v744 = a4.wrapping_sub(v743);
		v745 = add64(v742, splat64(v744 as u64));
		v746 = fla((fp as u64).wrapping_add(0), 4);
		v747 = (fp as u64).wrapping_add(0);
		v748 = a5.wrapping_sub(v747);
		v749 = add64(v746, splat64(v748 as u64));
		v750 = fla((fp as u64).wrapping_add(0), 4);
		v751 = (fp as u64).wrapping_add(0);
		v752 = a8.wrapping_sub(v751);
		v753 = add64(v750, splat64(v752 as u64));
		v21 = R([vdupq_n_u32(0); 2]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v44 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v45 = add64(a1, splat64(52u64 as u64));
		v46 = lda_u32(v45, v7);
		v48 = ceq_r(v46, splat(64u32 as u32));
		v49 = bic_r(v7, v48);
		v50 = lda_u32(v45, v49);
		v54 = bsl_w(v49, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v50, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v58 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v58 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v64 = add_r(v44, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v64, splat(4u32.wrapping_mul(v58) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v70 = any(&v7);
				if v70 {
					v72 = v58.wrapping_add(1u32);
					if v70 {
						if ((v72 < 64u32)) {
							v58 = v72;
							continue 'l3;
						} else {
							(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v103 = any(&v80);
			if v103 {
				v109 = ne64(v81, v54);
				v110 = and_r(v80, v109);
				v111 = any(&v110);
				if v111 {
					(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v110, 0u32, v81, v82, v83, v84, v85, v86, v87, v88, v89, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v128 = any(&v116);
							if v128 {
								v143 = lda_u32(v45, v116);
								v145 = clt_r(splat(v117 as u32), v143);
								v146 = and_r(v116, v145);
								v147 = any(&v146);
								if v147 {
									'b37: {
										v150 = (v117 as u64);
										v154 = ne64(and_r(shr64(v118, (v150 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v155 = and_r(v146, v154);
										v156 = bic_r(v146, v155);
										v157 = bic_r(v156, v119);
										v158 = any(&v157);
										if v158 {
											'b43: {
												v161 = fla((fp as u64).wrapping_add(15104), 4);
												v754 = (fp as u64).wrapping_add(15104);
												v162 = i3742e34deabf29dd(cx, fp.wrapping_add(22016), v157, a0, a1, splat(v117 as u32), v118, v754);
												v163 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r))));
												v164 = ceq_r(v163, splat(0u32 as u32));
												v165 = v164;
												v166 = bic_r(v157, v165);
												v167 = any(&v166);
												if v167 {
													v183 = ie7c209d370c1d73b(cx, fp.wrapping_add(22016), v166, a0, a1, splat(v117 as u32), v118);
													v185 = bsl_r(v166, ceq_r(v183, R([vdupq_n_u32(0); 2])), v164);
													v188 = v185;
													break 'b43;
												} else {
													v188 = v164;
													break 'b43;
												}
											}
											v189 = v188;
											v190 = and_r(v157, v189);
											v191 = orr_r(v155, v190);
											v192 = bic_r(v157, v191);
											v193 = bic_r(v192, v119);
											v194 = any(&v193);
											if v194 {
												v196 = fla((fp as u64).wrapping_add(15360), 4);
												v760 = (fp as u64).wrapping_add(15360);
												v197 = fla((fp as u64).wrapping_add(33536), 4);
												v755 = (fp as u64).wrapping_add(33536);
												i55c71d2c9440b0e6(cx, fp.wrapping_add(36864), v193, a0, a1, splat(v117 as u32), v118, v755);
												v199 = fla((fp as u64).wrapping_add(35328), 4);
												cpyw((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(33536), &v193, 48);
												v201 = fla((fp as u64).wrapping_add(16896), 4);
												cpyw((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(35328), &v193, 48);
												cpyw((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(16896), &v193, 48);
												v205 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
												v207 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(768u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
												v209 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(1280u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v211 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v212 = bsl_w(v193, v205, v120);
												v213 = bsl_w(v193, v207, v121);
												v214 = bsl_r(v193, v209, v122);
												v215 = bsl_r(v193, v211, v123);
												v217 = ceq_r(v215, splat(0u32 as u32));
												v218 = and_r(v193, v217);
												v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v124);
												v220 = orr_r(v119, v218);
												v221 = bic_r(v193, v191);
												v222 = bic_r(v221, v220);
												v223 = any(&v222);
												if v223 {
													'b69: {
														v226 = iffe66e4935a8e304(cx, fp.wrapping_add(22016), v222, v760, v125, v126);
														v227 = bsl_w(v222, v226, v125);
														v228 = ge64(splat64(4294967295u64 as u64), v126);
														v231 = and_r(v228, ge64(splat64(4294967295u64 as u64), v212));
														v232 = and_r(v222, v231);
														v234 = shr64(mul64(v126, v212), (16u64 as u32) % 64);
														v235 = bic_r(v222, v191);
														v236 = bic_r(v235, v232);
														v237 = any(&v236);
														if v237 {
															v241 = ge64(v126, v212);
															v242 = bic_r(v236, v241);
															v243 = bsl_w(v242, v212, v126);
															v244 = bsl_w(v242, v126, v212);
															v246 = ida1944dd57e9d62b(cx, fp.wrapping_add(23552), v236, shr64(v243, (16u64 as u32) % 64), v244);
															v247 = bsl_w(v236, v246, v234);
															v250 = v247;
															break 'b69;
														} else {
															v250 = v234;
															break 'b69;
														}
													}
													'b81: {
														v251 = bsl_w(v222, v250, v126);
														if a7 {
															v256 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), splat(v117 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v256, v222, and_r(v214, splat(0xff)));
															v259 = add_r(v44, splat(152u32 as u32));
															v263 = add64(a6, cat_w(add_r(v259, splat(4u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 2])));
															v265 = lt64(splat64(4294967295u64 as u64), v213);
															v266 = bic_r(v222, v265);
															sta_u32(v263, v222, bsl_r(v266, (lo::<2, 4>(v213)), splat(4294967295u32 as u32)));
															break 'b81;
														} else {
															break 'b81;
														}
													}
													v274 = bsl_w(v222, orr_r(v118, splat64(1u64.wrapping_shl(v150 as u32) as u64)), v118);
													v275 = bsl_r(v222, splat(if true { u32::MAX } else { 0 }), v127);
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v274, v212, v213, v214, v215, v219, v227, v251, v275);
													break 'b37;
												} else {
													(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v220, v118, v212, v213, v214, v215, v219, v125, v126, v127);
													break 'b37;
												}
											} else {
												(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
												break 'b37;
											}
										} else {
											(v170, v171, v172, v173, v174, v175, v176, v177, v178, v179) = (v119, v118, v120, v121, v122, v123, v124, v125, v126, v127);
											break 'b37;
										}
									}
									v180 = bic_r(v146, v170);
									v181 = any(&v180);
									if v181 {
										v277 = v117.wrapping_add(1u32);
										(v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127) = (v180, v277, v171, v170, v172, v173, v174, v175, v176, v177, v178, v179);
										continue 'l16;
									} else {
										(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v170, v179, v172, v173, v171, v176, v177, v178, v174, v175);
										break 'b26;
									}
								} else {
									(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
									break 'b26;
								}
							} else {
								(v130, v131, v132, v133, v134, v135, v136, v137, v138, v139) = (v119, v127, v120, v121, v118, v124, v125, v126, v122, v123);
								break 'b26;
							}
						}
						'b40: {
							v140 = bic_r(v110, v130);
							v141 = any(&v140);
							if v141 {
								v280 = v131;
								v281 = and_r(v140, v280);
								v282 = bic_r(v140, v281);
								v283 = bic_r(v282, v130);
								v284 = any(&v283);
								if v284 {
									v309 = fla((fp as u64).wrapping_add(15104), 4);
									v770 = (fp as u64).wrapping_add(15104);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v311 = fla((fp as u64).wrapping_add(15360), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v313 = bsl_w(v283, splat64(0u64 as u64), v90);
									v314 = fla((fp as u64).wrapping_add(15616), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v316 = bsl_w(v283, splat64(0u64 as u64), v132);
									v317 = fla((fp as u64).wrapping_add(15872), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v319 = bsl_w(v283, splat64(0u64 as u64), v91);
									v320 = fla((fp as u64).wrapping_add(16128), 4);
									{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v322 = bsl_w(v283, splat64(0u64 as u64), v133);
									v323 = fla((fp as u64).wrapping_add(16384), 4);
									{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v325 = bsl_r(v283, splat(0u32 as u32), v92);
									v326 = fla((fp as u64).wrapping_add(16512), 4);
									{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v283, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v330, v331, v332) = (v283, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v333 = any(&v330);
											if v333 {
												v337 = lda_u32(v45, v330);
												v338 = clt_r(splat(v331 as u32), v337);
												v341 = and_r(v338, ceq_r(v332, R([vdupq_n_u32(0); 2])));
												v342 = and_r(v330, v341);
												v343 = any(&v342);
												if v343 {
													'b70: {
														v346 = (v331 as u64);
														v349 = eq64(and_r(shr64(v134, (v346 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v350 = v349;
														v351 = and_r(v342, v350);
														v352 = any(&v351);
														if v352 {
															v355 = i1c6b5b306c7c68cb(cx, fp.wrapping_add(22016), v351, a0, a1, splat(v331 as u32));
															v356 = bsl_r(v351, v355, v349);
															v359 = v356;
															break 'b70;
														} else {
															v359 = v349;
															break 'b70;
														}
													}
													'b82: {
														v360 = v359;
														v361 = and_r(v342, v360);
														v362 = any(&v361);
														if v362 {
															v364 = ie7c209d370c1d73b(cx, fp.wrapping_add(22016), v361, a0, a1, splat(v331 as u32), v134);
															v365 = bsl_r(v361, v364, v359);
															v368 = v365;
															break 'b82;
														} else {
															v368 = v359;
															break 'b82;
														}
													}
													v369 = v368;
													v370 = and_r(v342, v369);
													v371 = bsl_r(v370, splat(if true { u32::MAX } else { 0 }), v332);
													v372 = bic_r(v342, v130);
													v373 = any(&v372);
													if v373 {
														v375 = v331.wrapping_add(1u32);
														(v330, v331, v332) = (v372, v375, v371);
														continue 'l46;
													} else {
														v335 = v371;
														break 'b58;
													}
												} else {
													v335 = v332;
													break 'b58;
												}
											} else {
												v335 = v332;
												break 'b58;
											}
										}
										'b72: {
											if v284 {
												(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v283, 0u32, v130, v93, v94, v95, v96, v97, v98, v99, v135, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v313, v316, v319, v322, v325);
												'l71: loop {
													'b83: {
														v397 = ceq_r(a3, splat(2u32 as u32));
														v398 = and_r(v378, v397);
														v399 = bic_r(v378, v397);
														v401 = lda_u64(add64(a1, splat64(16u64 as u64)), v398);
														v406 = lda_u8(add64(v401, cat_w(add_r(add_r(v44, splat(24u32 as u32)), splat(v379 as u32)), R([vdupq_n_u32(0); 2]))), v398);
														v408 = bsl_r(v399, splat(v379 as u32), v406);
														v409 = lda_u32(v45, v378);
														v410 = cge_r(v408, v409);
														v415 = orr_r(v410, ne64(and_r(shrv64(v134, and_r(lo::<2, 4>(cat_w(v408, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v416 = v415;
														v417 = bic_r(v378, v416);
														v418 = any(&v417);
														if v418 {
															v441 = i1c6b5b306c7c68cb(cx, fp.wrapping_add(22016), v417, a0, a1, v408);
															v443 = bsl_r(v417, ceq_r(v441, R([vdupq_n_u32(0); 2])), v415);
															v446 = v443;
															break 'b83;
														} else {
															v446 = v415;
															break 'b83;
														}
													}
													'b94: {
														v447 = v446;
														v448 = and_r(v378, v447);
														v449 = bic_r(v378, v448);
														v450 = bic_r(v449, v380);
														v451 = any(&v450);
														if v451 {
															'b96: {
																v453 = v335;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = ie7c209d370c1d73b(cx, fp.wrapping_add(22016), v454, a0, a1, v408, v134);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 2])), v335);
																	v482 = v479;
																	break 'b96;
																} else {
																	v482 = v335;
																	break 'b96;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v380);
															v488 = any(&v487);
															if v488 {
																v490 = fla((fp as u64).wrapping_add(17664), 4);
																v491 = fla((fp as u64).wrapping_add(33536), 4);
																v761 = (fp as u64).wrapping_add(33536);
																i55c71d2c9440b0e6(cx, fp.wrapping_add(36864), v487, a0, a1, v408, v134, v761);
																v493 = fla((fp as u64).wrapping_add(35328), 4);
																cpyw((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(33536), &v487, 48);
																v495 = fla((fp as u64).wrapping_add(19200), 4);
																cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(35328), &v487, 48);
																cpyw((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(19200), &v487, 48);
																v499 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v501 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v503 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(512u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v505 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(768u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v507 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1024u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1024u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																v509 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1280u64)).wrapping_add(0) as *const u32).add(4 * r))));
																v511 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19200).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r))));
																v512 = bsl_w(v487, v499, v381);
																v513 = bsl_w(v487, v501, v382);
																v514 = bsl_w(v487, v503, v383);
																v515 = bsl_w(v487, v505, v384);
																v516 = bsl_w(v487, v507, v385);
																v517 = bsl_r(v487, v509, v386);
																v518 = bsl_r(v487, v511, v387);
																v520 = ceq_r(v518, splat(0u32 as u32));
																v521 = and_r(v487, v520);
																v522 = bsl_r(v521, splat(if false { u32::MAX } else { 0 }), v388);
																v523 = orr_r(v380, v521);
																v524 = bic_r(v487, v485);
																v525 = bic_r(v524, v523);
																v526 = any(&v525);
																if v526 {
																	'b114: {
																		v529 = fla((fp as u64).wrapping_add(20736), 4);
																		v769 = (fp as u64).wrapping_add(20736);
																		v530 = i3742e34deabf29dd(cx, fp.wrapping_add(22016), v525, a0, a1, v408, v134, v769);
																		v531 = cne_r(v530, splat(0u32 as u32));
																		v532 = and_r(v531, splat(1));
																		v534 = ceq_r(v389, splat(4294967295u32 as u32));
																		v535 = bic_r(v525, v534);
																		v536 = any(&v535);
																		if v536 {
																			'b117: {
																				v540 = cne_r(a3, splat(1u32 as u32));
																				v541 = bic_r(v535, v540);
																				v542 = any(&v541);
																				if v542 {
																					'b122: {
																						v552 = and_r(v531, ceq_r(v390, R([vdupq_n_u32(0); 2])));
																						v553 = v552;
																						v554 = bic_r(v541, v553);
																						v555 = any(&v554);
																						if v555 {
																							'b123: {
																								v562 = ceq_r(v532, and_r(v390, splat(1)));
																								v563 = v562;
																								v564 = and_r(v554, v563);
																								v565 = any(&v564);
																								if v565 {
																									v572 = fla((fp as u64).wrapping_add(22016), 4);
																									cpyw((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(17664), &v564, 48);
																									v574 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																									v575 = ida1944dd57e9d62b(cx, fp.wrapping_add(24064), v564, v574, splat64(65536u64 as u64));
																									v576 = fla((fp as u64).wrapping_add(22272), 4);
																									v577 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																									v578 = add64(v575, v577);
																									v580 = lt64(v578, v575);
																									v581 = bic_r(v564, v580);
																									v582 = bsl_w(v581, v578, splat64(18446744073709551615u64 as u64));
																									cpyw((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v564, 48);
																									v584 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																									v585 = ida1944dd57e9d62b(cx, fp.wrapping_add(24064), v564, v584, splat64(65536u64 as u64));
																									v586 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22272)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
																									v587 = add64(v585, v586);
																									v589 = lt64(v587, v585);
																									v590 = bic_r(v564, v589);
																									v593 = bsl_r(v564, lt64(v582, bsl_w(v590, v587, splat64(18446744073709551615u64 as u64))), v562);
																									v596 = v593;
																									break 'b123;
																								} else {
																									v596 = v562;
																									break 'b123;
																								}
																							}
																							v597 = bsl_r(v554, v596, v552);
																							v568 = v597;
																							break 'b122;
																						} else {
																							v568 = v552;
																							break 'b122;
																						}
																					}
																					v570 = bsl_r(v541, and_r(v568, splat(1)), splat((0i64 as i32) as u32));
																					v558 = v570;
																					break 'b117;
																				} else {
																					v558 = splat((0i64 as i32) as u32);
																					break 'b117;
																				}
																			}
																			v559 = bsl_r(v535, v558, splat((1i64 as i32) as u32));
																			v545 = v559;
																			break 'b114;
																		} else {
																			v545 = splat((1i64 as i32) as u32);
																			break 'b114;
																		}
																	}
																	v547 = cne_r(v545, R([vdupq_n_u32(0); 2]));
																	v548 = and_r(v525, v547);
																	v549 = any(&v548);
																	if v549 {
																		v599 = bsl_r(v548, v408, v389);
																		{ let v: R<4> = v512; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		{ let v: R<4> = v513; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v602 = bsl_w(v548, v513, v391);
																		{ let v: R<4> = v514; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v604 = bsl_w(v548, v514, v392);
																		{ let v: R<4> = v515; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v606 = bsl_w(v548, v515, v393);
																		{ let v: R<4> = v516; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
																		v608 = bsl_w(v548, v516, v394);
																		{ let v = v517; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v610 = bsl_r(v548, v517, v395);
																		{ let v = v518; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v548, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16512)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																		v612 = bsl_r(v548, v531, v390);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v599, v612, v602, v604, v606, v608, v610);
																		break 'b94;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																		break 'b94;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v523, v512, v513, v514, v515, v516, v517, v518, v522, v389, v390, v391, v392, v393, v394, v395);
																	break 'b94;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
																break 'b94;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395);
															break 'b94;
														}
													}
													v474 = bic_r(v378, v458);
													v475 = any(&v474);
													if v475 {
														v615 = v379.wrapping_add(1u32);
														if v475 {
															if ((v615 < 64u32)) {
																(v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391, v392, v393, v394, v395) = (v474, v615, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l71;
															} else {
																(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b72;
															}
														} else {
															(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b72;
														}
													} else {
														(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b72;
													}
												}
											} else {
												(v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v130, splat(4294967295u32 as u32), v135, splat(if false { u32::MAX } else { 0 }), v313, v325, v319, v316, v322, v93, v94, v95, v96, v97, v98, v99);
												break 'b72;
											}
										}
										v436 = bic_r(v283, v420);
										v437 = any(&v436);
										if v437 {
											v624 = ceq_r(v421, splat(4294967295u32 as u32));
											v625 = and_r(v436, v624);
											v626 = bsl_r(v625, splat(if false { u32::MAX } else { 0 }), v422);
											v627 = orr_r(v420, v625);
											v628 = bic_r(v436, v281);
											v629 = bic_r(v628, v627);
											v630 = any(&v629);
											if v630 {
												'b95: {
													v634 = ceq_r(v423, R([vdupq_n_u32(0); 2]));
													v635 = and_r(v629, v634);
													v637 = bsl_r(v635, add_r(v100, splat(1u32 as u32)), v100);
													v638 = iffe66e4935a8e304(cx, fp.wrapping_add(22016), v629, v770, v136, v137);
													v639 = bsl_w(v629, v638, v136);
													v640 = ge64(splat64(4294967295u64 as u64), v137);
													v643 = and_r(v640, ge64(splat64(4294967295u64 as u64), v424));
													v644 = and_r(v629, v643);
													v646 = shr64(mul64(v137, v424), (16u64 as u32) % 64);
													v647 = bic_r(v629, v281);
													v648 = bic_r(v647, v644);
													v649 = any(&v648);
													if v649 {
														v653 = ge64(v137, v424);
														v654 = bic_r(v648, v653);
														v655 = bsl_w(v654, v424, v137);
														v656 = bsl_w(v654, v137, v424);
														v658 = ida1944dd57e9d62b(cx, fp.wrapping_add(23552), v648, shr64(v655, (16u64 as u32) % 64), v656);
														v659 = bsl_w(v648, v658, v646);
														v662 = v659;
														break 'b95;
													} else {
														v662 = v646;
														break 'b95;
													}
												}
												'b105: {
													v663 = bsl_w(v629, v662, v137);
													if a7 {
														v668 = add64(a6, cat_w(add_r(add_r(v44, splat(88u32 as u32)), v421), R([vdupq_n_u32(0); 2])));
														sta_u8(v668, v629, and_r(v425, splat(0xff)));
														v671 = add_r(v44, splat(152u32 as u32));
														v675 = add64(a6, cat_w(add_r(v671, mul_r(splat(4u32 as u32), v421)), R([vdupq_n_u32(0); 2])));
														v677 = lt64(splat64(4294967295u64 as u64), v426);
														v678 = bic_r(v629, v677);
														sta_u32(v675, v629, bsl_r(v678, (lo::<2, 4>(v426)), splat(4294967295u32 as u32)));
														v685 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v101), R([vdupq_n_u32(0); 2])));
														sta_u8(v685, v629, and_r(v421, splat(0xff)));
														break 'b105;
													} else {
														break 'b105;
													}
												}
												v691 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v421, R([vdupq_n_u32(0); 2]))), splat(63)));
												v693 = bsl_w(v629, orr_r(v102, v691), v102);
												v695 = bsl_w(v629, orr_r(v134, v691), v134);
												v697 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v695, v427, v428, v626, v639, v663, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v637, v697, v693);
												break 'b40;
											} else {
												(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v627, v134, v427, v428, v626, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
												break 'b40;
											}
										} else {
											(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v420, v134, v427, v428, v422, v136, v137, v424, v426, v425, v429, v430, v431, v432, v433, v434, v435, v100, v101, v102);
											break 'b40;
										}
									}
								} else {
									(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
									break 'b40;
								}
							} else {
								(v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306) = (v130, v134, v132, v133, v135, v136, v137, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102);
								break 'b40;
							}
						}
						v307 = bic_r(v110, v287);
						(v80, v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102) = (v307, v288, v287, v289, v290, v138, v139, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v105 = bic_r(v7, v82);
			v106 = any(&v105);
			if v106 {
				'b29: {
					if a7 {
						if v106 {
							(v710, v711) = (0u32, v101);
							'l34: loop {
								'b47: {
									v712 = (v710 as u64);
									v716 = eq64(and_r(shr64(v102, (v712 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v717 = and_r(v105, v716);
									v718 = any(&v717);
									if v718 {
										v725 = add64(a6, cat_w(add_r(add_r(v44, splat(24u32 as u32)), v711), R([vdupq_n_u32(0); 2])));
										sta_u8(v725, v717, splat(((v710 as u8)) as u32));
										v729 = bsl_r(v717, add_r(v711, splat(1u32 as u32)), v711);
										v732 = v729;
										break 'b47;
									} else {
										v732 = v711;
										break 'b47;
									}
								}
								if v106 {
									v734 = v710.wrapping_add(1u32);
									if v106 {
										if ((v734 < 64u32)) {
											(v710, v711) = (v734, v732);
											continue 'l34;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				{ let v: R<4> = v88; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v100; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v105, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v708 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v87);
				v701 = v708;
				break 'b23;
			} else {
				v701 = v87;
				break 'b23;
			}
		}
		return v701;
	}
}

/// `k0_free_count`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5524bd7429f976f6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i55353618199e5268(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(14336);
	ie53d3025947d15ff(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	ieb18acef1b9e67bd(cx, fp.wrapping_add(26624), v3, v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v31);
	v33 = i4b5ab4a6667dd87f(cx, fp.wrapping_add(26624), v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v35);
	v38 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v40 = i7e778346a79e589a(cx, fp.wrapping_add(26624), v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i555f0639ed32beed(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v36: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v115: u32;
	let mut v134: R<2>;
	let mut v121: u32;
	let mut v123: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v211: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v312: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v310: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v362: R<2>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v348: R<2>;
	let mut v349: R<2>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(25088), v5);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(25088), v5, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = v82.wrapping_add(360u64);
			v84 = (((v83 as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v5, v104);
			v106 = bic_r(v5, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (((v74 as u64)) as *const u32).read_unaligned();
					v111 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v113 = 320u32.wrapping_add(4u32.wrapping_mul(v109));
					v115 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v113 > v115)) {
						v134 = splat(4u32 as u32);
						break 'b12;
					} else {
						v121 = 320u32.wrapping_add(4u32.wrapping_mul(v111));
						v123 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v121 > v123)) {
							v134 = splat(4u32 as u32);
							break 'b12;
						} else {
							v128 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v129 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v106, v57, v128);
							v131 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v132 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v106, v57, v131);
							(v136, v137, v138, v139, v140) = (v106, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
							'l17: loop {
								v141 = any(&v136);
								if v141 {
									v144 = clt_r(v137, splat(v109 as u32));
									v145 = and_r(v136, v144);
									v146 = any(&v145);
									if v146 {
										'b28: {
											v150 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v137));
											v153 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v145, v150), 1);
											v154 = ceq_r(v153, splat(1u32 as u32));
											v155 = ceq_r(v153, splat(2u32 as u32));
											v156 = orr_r(v154, v155);
											v157 = ceq_r(v153, splat(3u32 as u32));
											v159 = orr_r(v156, v157);
											v160 = and_r(v145, v159);
											v161 = any(&v160);
											if v161 {
												v164 = add_r(v137, splat(1u32 as u32));
												v166 = cge_r(v164, splat(v109 as u32));
												v167 = and_r(v160, v166);
												v168 = bsl_r(v167, splat(2u32 as u32), v138);
												v169 = orr_r(v139, v167);
												v170 = bic_r(v160, v169);
												v171 = bic_r(v170, v105);
												v172 = any(&v171);
												if v172 {
													'b35: {
														v186 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v164));
														v189 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v171, v186), 1);
														v191 = bsl_r(v171, add_r(v137, splat(2u32 as u32)), v137);
														v192 = v157;
														v193 = and_r(v171, v192);
														v194 = bic_r(v171, v192);
														v195 = any(&v193);
														if v195 {
															v199 = ceq_r(v140, splat(0u32 as u32));
															v200 = and_r(v193, v199);
															v201 = bsl_r(v200, splat(3u32 as u32), v168);
															v202 = orr_r(v169, v200);
															v203 = bic_r(v193, v202);
															v204 = bic_r(v203, v105);
															v205 = any(&v204);
															if v205 {
																v214 = bsl_r(v204, sub_r(v140, splat(1u32 as u32)), v140);
																v216 = cge_r(v189, splat(v111 as u32));
																v217 = and_r(v204, v216);
																v218 = bsl_r(v217, splat(4u32 as u32), v201);
																v219 = orr_r(v202, v217);
																v220 = bic_r(v204, v219);
																v221 = bic_r(v220, v105);
																v222 = any(&v221);
																if v222 {
																	v226 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v228 = add64(splat64(v132 as u64), cat_w(v226, R([vdupq_n_u32(0); 2])));
																	v229 = fla((fp as u64).wrapping_add(21248), 4);
																	v231 = mul64(cat_w(v214, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v233 = lda_u32(add64(v229, shl64(v231, (5u64 as u32) % 64)), v221);
																	{ let i = words2(v226); stj_u32(v221, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																} else {
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																}
															} else {
																(v208, v209, v210) = (v140, v201, v202);
																break 'b35;
															}
														} else {
															(v208, v209, v210) = (v140, v168, v169);
															break 'b35;
														}
													}
													'b48: {
														v211 = any(&v194);
														if v211 {
															v238 = ceq_r(v208, splat(16u32 as u32));
															v239 = and_r(v194, v238);
															v240 = bsl_r(v239, splat(3u32 as u32), v209);
															v241 = orr_r(v210, v239);
															v242 = bic_r(v194, v241);
															v243 = bic_r(v242, v105);
															v244 = any(&v243);
															if v244 {
																v255 = and_r(v155, cge_r(v189, splat(v111 as u32)));
																v256 = and_r(v243, v255);
																v257 = bsl_r(v256, splat(4u32 as u32), v240);
																v258 = orr_r(v241, v256);
																v259 = bic_r(v243, v258);
																v260 = bic_r(v259, v105);
																v261 = any(&v260);
																if v261 {
																	v264 = fla((fp as u64).wrapping_add(21248), 4);
																	v266 = mul64(cat_w(v208, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v267 = add64(v264, shl64(v266, (5u64 as u32) % 64));
																	v268 = v154;
																	v269 = bic_r(v260, v268);
																	v271 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v274 = ld_u32(base_on(&v269, 0u64.wrapping_add((v132 as u64))), ix_on(v269, v271), 1);
																	{ let v = bsl_r(v269, v274, v189); sta_u32(v267, v260, v); }
																	v278 = bsl_r(v260, add_r(v208, splat(1u32 as u32)), v208);
																	(v247, v248, v249) = (v258, v278, v257);
																	break 'b48;
																} else {
																	(v247, v248, v249) = (v258, v208, v257);
																	break 'b48;
																}
															} else {
																(v247, v248, v249) = (v241, v208, v240);
																break 'b48;
															}
														} else {
															(v247, v248, v249) = (v210, v208, v209);
															break 'b48;
														}
													}
													v250 = bic_r(v171, v247);
													v251 = bic_r(v250, v105);
													(v175, v176, v177, v178, v179) = (v247, v251, v191, v248, v249);
													break 'b28;
												} else {
													(v175, v176, v177, v178, v179) = (v169, v36, v137, v140, v168);
													break 'b28;
												}
											} else {
												(v175, v176, v177, v178, v179) = (v139, v36, v137, v140, v138);
												break 'b28;
											}
										}
										'b38: {
											v180 = bic_r(v145, v175);
											v181 = bic_r(v180, v176);
											v182 = bic_r(v181, v105);
											v183 = any(&v182);
											if v183 {
												'b45: {
													v282 = bsl_r(v182, add_r(v177, splat(1u32 as u32)), v177);
													v284 = ceq_r(v153, splat(19u32 as u32));
													v285 = and_r(v182, v284);
													v286 = bic_r(v182, v284);
													v287 = any(&v285);
													if v287 {
														v298 = ceq_r(v178, splat(0u32 as u32));
														v299 = and_r(v285, v298);
														v300 = bsl_r(v299, splat(3u32 as u32), v179);
														v301 = orr_r(v175, v299);
														v302 = bic_r(v285, v301);
														v303 = bic_r(v302, v176);
														v304 = bic_r(v303, v105);
														v305 = any(&v304);
														if v305 {
															v312 = fla((fp as u64).wrapping_add(21248), 4);
															v315 = mul64(cat_w(sub_r(v178, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
															v316 = add64(v312, shl64(v315, (5u64 as u32) % 64));
															v317 = lda_u32(v316, v304);
															v319 = ceq_r(v317, splat(0u32 as u32));
															v320 = bic_r(v304, v319);
															{ let v = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32)); sta_u32(v316, v304, v); }
															(v308, v309) = (v300, v301);
															break 'b45;
														} else {
															(v308, v309) = (v300, v301);
															break 'b45;
														}
													} else {
														(v308, v309) = (v179, v175);
														break 'b45;
													}
												}
												v310 = any(&v286);
												if v310 {
													'b57: {
														v325 = cge_r(v153, splat(4u32 as u32));
														v328 = and_r(v325, cle_r(v153, splat(18u32 as u32)));
														v329 = and_r(v286, v328);
														v330 = bic_r(v286, v328);
														v331 = any(&v329);
														if v331 {
															v335 = clt_r(v178, splat(2u32 as u32));
															v336 = and_r(v329, v335);
															v337 = bsl_r(v336, splat(3u32 as u32), v308);
															v338 = orr_r(v309, v336);
															v339 = bic_r(v329, v338);
															v340 = bic_r(v339, v176);
															v341 = bic_r(v340, v105);
															v342 = any(&v341);
															if v342 {
																v352 = bsl_r(v341, sub_r(v178, splat(1u32 as u32)), v178);
																v353 = fla((fp as u64).wrapping_add(21248), 4);
																v356 = mul64(cat_w(sub_r(v352, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																v357 = add64(v353, shl64(v356, (5u64 as u32) % 64));
																v358 = lda_u32(v357, v341);
																v360 = mul64(cat_w(v352, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																v362 = lda_u32(add64(v353, shl64(v360, (5u64 as u32) % 64)), v341);
																v363 = (words2(v153)[first(&v341) & 7] as u32);
																v364 = (words2(v358)[first(&v341) & 7] as u32);
																v365 = (words2(v362)[first(&v341) & 7] as u32);
																v366 = id45ee7afdb2a8cae(cx, fp.wrapping_add(25088), v341, v363, v364, v365);
																{ let v = splat(v366 as u32); sta_u32(v357, v341, v); }
																(v345, v346, v347) = (v337, v338, v352);
																break 'b57;
															} else {
																(v345, v346, v347) = (v337, v338, v178);
																break 'b57;
															}
														} else {
															(v345, v346, v347) = (v308, v309, v178);
															break 'b57;
														}
													}
													v348 = bsl_r(v330, splat(1u32 as u32), v345);
													v349 = orr_r(v346, v330);
													(v290, v291, v292, v293) = (v349, v282, v348, v347);
													break 'b38;
												} else {
													(v290, v291, v292, v293) = (v309, v282, v308, v178);
													break 'b38;
												}
											} else {
												(v290, v291, v292, v293) = (v175, v177, v179, v178);
												break 'b38;
											}
										}
										v294 = bic_r(v145, v290);
										v295 = bic_r(v294, v105);
										(v136, v137, v138, v139, v140) = (v295, v291, v292, v290, v293);
										continue 'l17;
									} else {
										v134 = v138;
										break 'b12;
									}
								} else {
									v134 = v138;
									break 'b12;
								}
							}
						}
					}
				}
				if v107 {
					v371 = cne_r(v134, splat(0u32 as u32));
					v372 = and_r(v106, v371);
					v373 = any(&v372);
					if v373 {
						(((v83 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v134))[last(&v372)] as u32));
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
		}
	}
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i556e9cca306747f9(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i69bc672097b02e11(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i55ad5afd33da7586(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<4>;
	let mut v220: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v227: R<4>;
	let mut v229: u64;
	let mut v266: u32;
	let mut v268: R<4>;
	let mut v273: R<4>;
	let mut v274: i32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v284: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v315: R<2>;
	let mut v320: u32;
	let mut v321: u64;
	let mut v323: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(32256), v8);
	v67 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ia215259217eebe44(cx, fp.wrapping_add(32256), v8, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i6506bd37c82c5674(cx, fp.wrapping_add(32256), v8, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v8, v111);
			v113 = bic_r(v8, v112);
			v114 = any(&v113);
			if v114 {
				v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v118 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v113, v64, v117);
				v120 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v113, v64, v120);
				v123 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v125 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = i0d82ea11f5321395(cx, fp.wrapping_add(32256), v113, v118, v121, v104, v123, v125);
				v127 = mul_r(splat(8u32 as u32), v104);
				v130 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(3u32 as u32))));
				v133 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v130), 1);
				v134 = ceq_r(v126, splat(4294967295u32 as u32));
				v137 = orr_r(v134, ceq_r(v133, splat(268435455u32 as u32)));
				v138 = and_r(v113, v137);
				v139 = orr_r(v112, v138);
				v140 = bic_r(v113, v139);
				v141 = any(&v140);
				if v141 {
					v146 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(5u32 as u32))));
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
					v149 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v146), 1);
					v152 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(0u32 as u32))));
					v155 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v152), 1);
					v156 = mul_r(splat(8u32 as u32), v155);
					v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v156, splat(2u32 as u32))));
					v162 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v140, v159), 1);
					v165 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(1u32 as u32))));
					v168 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v165), 1);
					v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v156, splat(1u32 as u32))));
					v174 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v140, v171), 1);
					v175 = cne_r(v149, splat(6u32 as u32));
					v176 = ceq_r(v149, splat(6u32 as u32));
					v177 = ceq_r(v149, splat(7u32 as u32));
					v178 = orr_r(v176, v177);
					v179 = v177;
					v180 = and_r(v140, v179);
					v181 = bic_r(v140, v179);
					v184 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(6u32 as u32))));
					v187 = ldg_u32_o(base_on(&v180, 0u64.wrapping_add((v121 as u64))), ix_on(v180, v184), 1);
					v188 = bsl_r(v181, v133, v187);
					v190 = ceq_r(v188, splat(268435455u32 as u32));
					v191 = and_r(v140, v190);
					v192 = orr_r(v139, v191);
					v193 = bic_r(v140, v192);
					v194 = any(&v193);
					if v194 {
						v197 = add_r(splat(2u32 as u32), v126);
						v201 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v78 as u64))) as *const u32, v197.0[r], v193.0[r])));
						v202 = i936ffcc34030fcc5(cx, fp.wrapping_add(32256), v193, v64, v201);
						(v205, v206) = (v193, 0u32);
						'l14: loop {
							'b19: {
								v207 = any(&v205);
								if v207 {
									v214 = clt_r(splat(v206 as u32), v174);
									v215 = and_r(v205, v214);
									v216 = any(&v215);
									if v216 {
										'b24: {
											v219 = i4b0aa27bfdbcd29b(cx, fp.wrapping_add(32256), v215, v64, v162, v168, v206);
											v220 = v206.wrapping_add(1u32);
											v222 = clt_r(splat(v220 as u32), v174);
											v223 = and_r(v215, v222);
											v224 = any(&v223);
											if v224 {
												v227 = fla((fp as u64).wrapping_add(23808), 128);
												v229 = ((v206 as u64)).wrapping_mul(8u64);
												stj_u64(v223, v219, |j| (((fp as u64).wrapping_add(23808).wrapping_add((v229 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
												break 'b24;
											} else {
												break 'b24;
											}
										}
										'b30: {
											v234 = v175;
											v235 = and_r(v215, v234);
											v236 = any(&v235);
											if v236 {
												ia79a9d610da05e71(cx, fp.wrapping_add(32256), v235, v202, v133, splat(v206 as u32), v219);
												break 'b30;
											} else {
												break 'b30;
											}
										}
										'b36: {
											v241 = v178;
											v242 = and_r(v215, v241);
											v243 = any(&v242);
											if v243 {
												v246 = ceq_r(splat(v220 as u32), v174);
												v247 = and_r(v242, v246);
												v248 = bic_r(v242, v246);
												v251 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(2u32 as u32))));
												v254 = ld_u32(base_on(&v247, 0u64.wrapping_add((v121 as u64))), ix_on(v247, v251), 1);
												ia79a9d610da05e71(cx, fp.wrapping_add(32256), v242, v202, v188, splat(v206 as u32), bsl_w(v248, v219, cat_w(sub_r(splat(4294967295u32 as u32), v254), R([vdupq_n_u32(0); 2]))));
												break 'b36;
											} else {
												break 'b36;
											}
										}
										v261 = bic_r(v215, v192);
										v262 = any(&v261);
										if v262 {
											(v205, v206) = (v261, v220);
											continue 'l14;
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
							'b25: {
								v209 = v175;
								v210 = and_r(v193, v209);
								v211 = any(&v210);
								if v211 {
									v266 = ((-1i64 as i32) as u32);
									v268 = lda_u64(add64(v202, splat64(600u64 as u64)), v210);
									v273 = add64(v202, add64(v268, cat_w(mul_r(splat(4u32 as u32), v133), R([vdupq_n_u32(0); 2]))));
									v274 = (v266 as i32);
									sta_u32_o(v273, v210, splat(v274 as u32));
									i232a440dfe0fdfd0(cx, fp.wrapping_add(33792), v210, v202, v133, splat(v274 as u32));
									break 'b25;
								} else {
									break 'b25;
								}
							}
							'b31: {
								v279 = v178;
								v280 = and_r(v193, v279);
								v281 = any(&v280);
								if v281 {
									v284 = lda_u64(add64(v202, splat64(600u64 as u64)), v280);
									sta_u32_o(add64(v202, add64(v284, cat_w(mul_r(splat(4u32 as u32), v188), R([vdupq_n_u32(0); 2])))), v280, splat((1i64 as i32) as u32));
									i232a440dfe0fdfd0(cx, fp.wrapping_add(33792), v280, v202, v188, splat((1i64 as i32) as u32));
									break 'b31;
								} else {
									break 'b31;
								}
							}
							if ((v125 != 4u32)) {
								return ;
							} else {
								if v194 {
									v298 = (fp as u64).wrapping_add(27904);
									v299 = v78.wrapping_add(40u64);
									v300 = (((v299 as u64)) as *const u32).read_unaligned();
									v301 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v193, v64, v300);
									v302 = (fp as u64).wrapping_add(29696);
									i2eaf1d84988a9335(cx, fp.wrapping_add(32256), v193, v78, v121, v301, 2u32, v123, v125, 0u64);
									v304 = (fp as u64).wrapping_add(35840);
									core::ptr::copy((v304 as u64) as *const u8, (v302 as u64) as *mut u8, 56);
									core::ptr::copy((v302 as u64) as *const u8, (v298 as u64) as *mut u8, 56);
									v307 = (((v299 as u64)) as *const u32).read_unaligned();
									v308 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v193, v64, v307);
									v309 = fla((fp as u64).wrapping_add(23808), 128);
									v310 = sub_r(v174, splat(1u32 as u32));
									v311 = R(core::array::from_fn(|r| vshlq_u32(v126.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
									i5cdd1b98240cb6b4(cx, fp.wrapping_add(32256), v193, splat64(v64 as u64), splat64(v118 as u64), splat64(v298 as u64), splat64(v308 as u64), v126, v309, v310, splat(if true { u32::MAX } else { 0 }), orr_r(v311, add_r(v188, splat(1u32 as u32))));
									v315 = bic_r(v193, v279);
									{ let i = words2(v146); stj_u32(v193, bsl_r(v315, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v281 {
										v320 = (((v299 as u64)) as *const u32).read_unaligned();
										v321 = if4d177b29973b08b(cx, fp.wrapping_add(32256), v280, v64, v320);
										v323 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i1547656c7d1c0432(cx, fp.wrapping_add(32256), v280, splat64(v321 as u64), splat(v323 as u32), v126, v202, v188);
										return ;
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
		}
	}
}

/// `po_price_into`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i55c71d2c9440b0e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: u64) {
	let mut v0: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v23: R<4>;
	'b3: {
		v0 = k;
		v28 = fla((fp as u64).wrapping_add(0), 4);
		v29 = (fp as u64).wrapping_add(0);
		v30 = a4.wrapping_sub(v29);
		v31 = add64(v28, splat64(v30 as u64));
		v6 = fla((fp as u64).wrapping_add(11776), 4);
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			i76a40c3421de081e(cx, fp.wrapping_add(13824), v0, a0, a1, a2, a3);
			v19 = fla((fp as u64).wrapping_add(31744), 4);
			cpyw((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(31744), &v0, 48);
			break 'b3;
		} else {
			ief4da555d53b42ae(cx, fp.wrapping_add(13824), v0, v7, v11, a2, a3);
			v23 = fla((fp as u64).wrapping_add(31744), 4);
			cpyw((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(31744), &v0, 48);
			break 'b3;
		}
	}
	cpyw((fp as u64).wrapping_add(0).wrapping_add((v30 as u64)), (fp as u64).wrapping_add(11776), &v0, 48);
	return ;
}

/// `st_grouped`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i55dd0b8c395e4084(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = add_r(a1, splat(12u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v9), 1);
	v14 = R(core::array::from_fn(|r| vshlq_u32(and_r(v12, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
	v18 = ceq_r(v17, splat(6u32 as u32));
	v19 = ceq_r(v14, splat(1u32 as u32));
	return and_r(v18, orr_r(v19, ceq_r(v14, splat(2u32 as u32))));
}

/// `wv_chain_part`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5652748907fd7d96(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v36: R<2>;
	'b3: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v1);
			v22 = lda_u32_o(add64(a0, cat_w(add_r(v17, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v26 = lda_u32_o(add64(a0, cat_w(add_r(v22, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v28 = ceq_r(v26, splat(3u32 as u32));
			v29 = bic_r(v1, v28);
			v31 = ceq_r(v26, splat(4u32 as u32));
			v32 = bic_r(v29, v31);
			v34 = bsl_r(v29, bsl_r(v32, splat(0u32 as u32), splat(2u32 as u32)), splat(1u32 as u32));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i4b992fa50972d8c8(cx, fp.wrapping_add(0), v1, v10, a1);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `desc_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i568c2492325f5d93(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i95f9a844d73fabbb(cx, fp.wrapping_add(0), v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

