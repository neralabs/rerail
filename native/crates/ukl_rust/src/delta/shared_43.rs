//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_seed_open_items_inner`, called.
pub(super) unsafe fn ibc4e548f98571141(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum`'s chunk of every lane.
pub(super) unsafe fn ibc6d10db9cdb4d48(cx: Cx) {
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
	ie3bc193b575c7ba2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_write_items_inner`, called.
pub(super) unsafe fn ibc97bcdbf1d9b87a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words2(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words2(v154)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_refer`, called.
pub(super) unsafe fn ibca5d2225b8f8e18(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v49: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = 8u32.wrapping_mul(v21);
							v44 = a0.wrapping_add(((72u32.wrapping_add(v41) as u64)));
							v45 = (((v25 as u64)) as *const u32).read_unaligned();
							(((v44 as u64)) as *mut u32).write_unaligned(v45);
							v49 = a0.wrapping_add(((76u32.wrapping_add(v41) as u64)));
							v54 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							(((v49 as u64)) as *mut u32).write_unaligned(v54);
							v56 = v21.wrapping_add(1u32);
							v34 = v56;
							break 'b9;
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v58 = v20.wrapping_add(1u32);
					if v35 {
						if ((v58 < a2)) {
							(v20, v21) = (v58, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `same_cols`, called.
pub(super) unsafe fn ibcb3abfb8157bbb0(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v44: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v13 = false;
		if ((0u32 < a5)) {
			(v16, v17, v18, v19, v20) = (v2, 0u32, splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v21 = i5ae6047e3b9e4f1a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, a1, a2);
				v22 = fla((cx.fp as u64).wrapping_add(14080), 80);
				i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, a0, v21);
				v24 = fla((cx.fp as u64).wrapping_add(26112), 80);
				cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v16, 80);
				v26 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v16, v22, a2, splat(v17 as u32));
				v27 = bsl_w(v16, v26, v18);
				v28 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v16, a3, a4, v17);
				v30 = ne64(v27, v28);
				v31 = and_r(v16, v30);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v19);
				v33 = orr_r(v20, v31);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v17.wrapping_add(1u32);
					if v35 {
						if ((v44 < a5)) {
							(v16, v17, v18, v19, v20) = (v34, v44, v27, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v10, splat(if v13 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v2, v37);
	return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
}

/// `house_clear`'s chunk of every lane.
pub(super) unsafe fn ibd27cf0cfd44ad1d(cx: Cx) {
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
	i575ddf3f6d03b3c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_start`, called.
pub(super) unsafe fn ibd61c29152bd4256(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 400u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `wv_first`, called.
pub(super) unsafe fn ibd78dc02279ee410(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(32u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = if9a2481b73c3d1aa(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `i128_max`, called.
pub(super) unsafe fn ibda879da03b85e9f(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v10;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v8;
			break 'b11;
		} else {
			v27 = v6;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `merge_pscan_items_n`, called.
pub(super) unsafe fn ibdd3e967da288b32(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v15 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `digest_before`, called.
pub(super) unsafe fn ibdf0b1e5aafe7e63(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v12 = lda_u64(a0, v1);
		v14 = lda_u32(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 2]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `anti_rows_clear_items_inner`, called.
pub(super) unsafe fn ibe4cef11a6774418(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i2497cebae41db9e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of_key`, called.
pub(super) unsafe fn ibe72628c6fb6f9dc(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: u32) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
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
	i7e53e5f11431755c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, splat64(v21 as u64), splat(a4 as u32));
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
	v26 = fla((cx.fp as u64).wrapping_add(18432), 352);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn ibe913b17d0806be2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = ibffddd52e206e1a2(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `sk_group_emit`, called.
pub(super) unsafe fn ibe9359b9fae45d7b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v9: R<2>;
	let mut v17: u32;
	let mut v25: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v123: u64;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v107: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v142: R<2>;
	let mut v153: bool;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v155: R<2>;
	let mut v174: R<2>;
	let mut v165: R<2>;
	let mut v156: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v169: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v190: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v344: u64;
	let mut v345: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v347: bool;
	let mut v208: u32;
	let mut v211: bool;
	let mut v353: bool;
	let mut v545: u64;
	let mut v549: u64;
	let mut v547: u64;
	let mut v215: u64;
	let mut v223: u32;
	let mut v224: R<2>;
	let mut v238: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v355: R<2>;
	let mut v225: u64;
	let mut v228: u64;
	let mut v230: i64;
	let mut v232: i64;
	let mut v233: i64;
	let mut v236: u64;
	let mut v364: u64;
	let mut v367: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v356: u32;
	let mut v553: u32;
	let mut v246: u32;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v242: u32;
	let mut v243: u64;
	let mut v248: i64;
	let mut v249: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v559: bool;
	let mut v244: u32;
	let mut v268: u32;
	let mut v302: R<2>;
	let mut v397: R<2>;
	let mut v399: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v561: R<2>;
	let mut v256: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v270: R<2>;
	let mut v305: R<2>;
	let mut v341: R<2>;
	let mut v402: u64;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v562: u32;
	let mut v266: u32;
	let mut v285: u32;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v309: R<4>;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v277: u64;
	let mut v310: u64;
	let mut v313: u64;
	let mut v315: i64;
	let mut v317: i64;
	let mut v318: i64;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v325: i64;
	let mut v327: R<2>;
	let mut v407: u32;
	let mut v410: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v333: u32;
	let mut v415: u64;
	let mut v423: u32;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: u64;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v604: i64;
	let mut v606: i64;
	let mut v607: i64;
	let mut v611: R<2>;
	let mut v600: u64;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v470: bool;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v616: u32;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v472: R<2>;
	let mut v517: R<2>;
	let mut v622: u64;
	let mut v631: i64;
	let mut v633: i64;
	let mut v634: i64;
	let mut v637: u64;
	let mut v641: u32;
	let mut v484: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v491: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v647: u32;
	let mut v648: u64;
	let mut v644: u32;
	let mut v645: R<2>;
	let mut v488: R<4>;
	let mut v494: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v527: R<2>;
	let mut v528: R<4>;
	let mut v530: R<2>;
	let mut v649: u32;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v496: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v653: u64;
	let mut v508: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v537: u32;
	let mut v512: R<4>;
	'b4: {
		v9 = k;
		v17 = 0u32;
		v25 = 0u64;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i1e58a7a20921dce2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 2])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words2(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
		} else {
			break 'b20;
		}
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111, v112, v113) = (0u32, splat64(v25 as u64), splat(v17 as u32), splat(v84 as u32));
	'l23: loop {
		'b30: {
			v114 = add_r(splat(v110 as u32), a3);
			v115 = clt_r(v114, splat(256u32 as u32));
			v116 = v115;
			v117 = and_r(v9, v116);
			v118 = bic_r(v9, v116);
			v119 = any(&v117);
			if v119 {
				v123 = a0.wrapping_add(336u64);
				v127 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v117, v114), 4);
				v128 = sx64(v127);
				v129 = shl64(v128, ((1i64 as i64) as u32) % 64);
				v133 = bsl_w(v117, eor_r(v129, sar64(v128, ((63i64 as i64) as u32) % 64)), v111);
				v136 = v133;
				break 'b30;
			} else {
				v136 = v111;
				break 'b30;
			}
		}
		'b34: {
			v137 = bsl_w(v118, splat64(0u64 as u64), v136);
			v138 = fla((cx.fp as u64).wrapping_add(2816), 8);
			if v119 {
				(v150, v151, v152) = (v117, v137, splat(1u32 as u32));
				'l33: loop {
					'b41: {
						v153 = any(&v150);
						if v153 {
							v159 = ge64(v151, splat64(128u64 as u64));
							v160 = and_r(v150, v159);
							v161 = any(&v160);
							if v161 {
								v165 = bsl_r(v160, add_r(v152, splat(1u32 as u32)), v152);
								if v161 {
									v169 = bsl_w(v160, shr64(v151, (7u64 as u32) % 64), v151);
									(v150, v151, v152) = (v160, v169, v165);
									continue 'l33;
								} else {
									v155 = v165;
									break 'b41;
								}
							} else {
								v155 = v152;
								break 'b41;
							}
						} else {
							v155 = v152;
							break 'b41;
						}
					}
					v156 = bsl_r(v117, v155, v112);
					v142 = v156;
					break 'b34;
				}
			} else {
				v142 = v112;
				break 'b34;
			}
		}
		'b42: {
			v143 = bsl_r(v118, splat(0u32 as u32), v142);
			v144 = fla((cx.fp as u64).wrapping_add(3072), 8);
			i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v143, a3, a4, a5);
			v146 = fla((cx.fp as u64).wrapping_add(7680), 8);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v174 = v115;
				break 'b42;
			} else {
				v174 = splat(if v48 { u32::MAX } else { 0 });
				break 'b42;
			}
		}
		'b47: {
			v175 = v174;
			v176 = and_r(v9, v175);
			v177 = any(&v176);
			if v177 {
				v179 = add_r(splat(a2 as u32), v113);
				v180 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v182 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v176, a1, add_r(v179, v180), v137);
				break 'b47;
			} else {
				break 'b47;
			}
		}
		'b52: {
			v185 = fla((cx.fp as u64).wrapping_add(2820), 8);
			v186 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v187 = add_r(v113, v186);
			v188 = any(&v9);
			if v188 {
				v190 = v110.wrapping_add(a4);
				if v188 {
					if ((v190 < 256u32)) {
						(v110, v111, v112, v113) = (v190, v137, v143, v187);
						continue 'l23;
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
		'b127: {
			if ((v37 == 0u32)) {
				'b62: {
					v199 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v200 = (v199 as u32);
					v201 = (v200 as u64);
					if ((v201 >= 128u64)) {
						(v206, v207) = (1u32, v201);
						'l61: loop {
							v208 = v206.wrapping_add(1u32);
							if v188 {
								v215 = v207.wrapping_shr(7u64 as u32);
								if v188 {
									if ((v215 >= 128u64)) {
										(v206, v207) = (v208, v215);
										continue 'l61;
									} else {
										v210 = v208;
										break 'b62;
									}
								} else {
									v210 = v208;
									break 'b62;
								}
							} else {
								v210 = v208;
								break 'b62;
							}
						}
					} else {
						v210 = 1u32;
						break 'b62;
					}
				}
				'b76: {
					v211 = (0u32 < v200);
					if v211 {
						(v223, v224) = (0u32, splat(v210 as u32));
						'l75: loop {
							'b95: {
								v225 = a0.wrapping_add(1360u64);
								v228 = v225.wrapping_add((((v223 as u64)).wrapping_mul(16u64)));
								v230 = (((v228.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v232 = (((v230 as u64)) as i64);
								v233 = v232.wrapping_shl((1i64 as i64) as u32);
								v236 = (((v233 ^ v232.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v188 {
									if ((v236 >= 128u64)) {
										(v242, v243) = (1u32, v236);
										'l99: loop {
											v244 = v242.wrapping_add(1u32);
											if v188 {
												v256 = v243.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v256 >= 128u64)) {
														(v242, v243) = (v244, v256);
														continue 'l99;
													} else {
														v246 = v244;
														break 'b95;
													}
												} else {
													v246 = v244;
													break 'b95;
												}
											} else {
												v246 = v244;
												break 'b95;
											}
										}
									} else {
										v246 = 1u32;
										break 'b95;
									}
								} else {
									v246 = 1u32;
									break 'b95;
								}
							}
							'b112: {
								v248 = (((v228.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v249 = (v248 as u64);
								if v188 {
									if ((v249 >= 128u64)) {
										(v264, v265) = (1u32, v249);
										'l122: loop {
											v266 = v264.wrapping_add(1u32);
											if v188 {
												v277 = v265.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v277 >= 128u64)) {
														(v264, v265) = (v266, v277);
														continue 'l122;
													} else {
														v268 = v266;
														break 'b112;
													}
												} else {
													v268 = v266;
													break 'b112;
												}
											} else {
												v268 = v266;
												break 'b112;
											}
										}
									} else {
										v268 = 1u32;
										break 'b112;
									}
								} else {
									v268 = 1u32;
									break 'b112;
								}
							}
							v270 = add_r(v224, splat(v246.wrapping_add(v268) as u32));
							if v188 {
								v285 = v223.wrapping_add(1u32);
								if v188 {
									if ((v285 < v200)) {
										(v223, v224) = (v285, v270);
										continue 'l75;
									} else {
										v238 = v270;
										break 'b76;
									}
								} else {
									v238 = v270;
									break 'b76;
								}
							} else {
								v238 = v270;
								break 'b76;
							}
						}
					} else {
						v238 = splat(v210 as u32);
						break 'b76;
					}
				}
				'b96: {
					if v48 {
						v293 = ceq_r(a3, splat(0u32 as u32));
						v296 = v293;
						break 'b96;
					} else {
						v296 = splat(if v48 { u32::MAX } else { 0 });
						break 'b96;
					}
				}
				'b115: {
					v297 = v296;
					v298 = and_r(v9, v297);
					v299 = any(&v298);
					if v299 {
						v302 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, add_r(splat(a2 as u32), v187), splat64(v201 as u64));
						if v299 {
							if v211 {
								(v307, v308, v309) = (v302, 0u32, splat64(v25 as u64));
								'l140: loop {
									v310 = a0.wrapping_add(1360u64);
									v313 = v310.wrapping_add((((v308 as u64)).wrapping_mul(16u64)));
									v315 = (((v313.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v317 = (((v315 as u64)) as i64);
									v318 = v317.wrapping_shl((1i64 as i64) as u32);
									v322 = bsl_w(v298, splat64(((((v318 ^ v317.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64), v309);
									v323 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, v307, v322);
									v325 = (((v313.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v327 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, v323, splat64(((v325 as u64)) as u64));
									if v299 {
										v333 = v308.wrapping_add(1u32);
										if v299 {
											if ((v333 < v200)) {
												(v307, v308, v309) = (v327, v333, v322);
												continue 'l140;
											} else {
												break 'b115;
											}
										} else {
											break 'b115;
										}
									} else {
										break 'b115;
									}
								}
							} else {
								break 'b115;
							}
						} else {
							break 'b115;
						}
					} else {
						break 'b115;
					}
				}
				v305 = add_r(v187, v238);
				v341 = v305;
				break 'b127;
			} else {
				if ((v37 == 2u32)) {
					v344 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v345 = (v344 as u32);
					(v349, v350, v351, v352) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l63: loop {
						'b79: {
							v353 = any(&v349);
							if v353 {
								v359 = clt_r(v350, splat(v345 as u32));
								v360 = and_r(v349, v359);
								v361 = any(&v360);
								if v361 {
									v364 = a0.wrapping_add(18768u64);
									v367 = add64(splat64(v364 as u64), mul64(cat_w(v350, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v369 = ld_u64((0u64.wrapping_add((v364 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v360, v350), 16);
									v370 = ne64(v369, splat64((-1i64 as i64) as u64));
									v371 = v370;
									v372 = and_r(v360, v371);
									v374 = ld_u64(base_on(&v372, 0u64.wrapping_add((v364 as u64)).wrapping_add(8u64)), ix_on(v372, v350), 16);
									v377 = and_r(v370, lt64s(splat64((0i64 as i64) as u64), v374));
									v378 = and_r(v360, v377);
									v379 = bic_r(v360, v377);
									v381 = bsl_r(v379, splat(0u32 as u32), bsl_r(v378, splat(1u32 as u32), v351));
									v383 = bsl_r(v360, add_r(v352, v381), v352);
									if v361 {
										v386 = add_r(v350, splat(a4 as u32));
										(v349, v350, v351, v352) = (v360, v386, v381, v383);
										continue 'l63;
									} else {
										v355 = v383;
										break 'b79;
									}
								} else {
									v355 = v352;
									break 'b79;
								}
							} else {
								v355 = v352;
								break 'b79;
							}
						}
						'b97: {
							v356 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v355, a3, a4, a5);
							if v48 {
								v389 = ceq_r(a3, splat(0u32 as u32));
								v392 = v389;
								break 'b97;
							} else {
								v392 = splat(if v48 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b116: {
							v393 = v392;
							v394 = and_r(v9, v393);
							v395 = any(&v394);
							if v395 {
								v397 = add_r(splat(a2 as u32), v187);
								v399 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v394, a1, v397, splat64(((v356 as u64)) as u64));
								break 'b116;
							} else {
								break 'b116;
							}
						}
						'b142: {
							v402 = (v356 as u64);
							if ((v402 >= 128u64)) {
								(v405, v406) = (1u32, v402);
								'l141: loop {
									v407 = v405.wrapping_add(1u32);
									if v188 {
										v415 = v406.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v415 >= 128u64)) {
												(v405, v406) = (v407, v415);
												continue 'l141;
											} else {
												v409 = v407;
												break 'b142;
											}
										} else {
											v409 = v407;
											break 'b142;
										}
									} else {
										v409 = v407;
										break 'b142;
									}
								}
							} else {
								v409 = 1u32;
								break 'b142;
							}
						}
						v410 = add_r(v187, splat(v409 as u32));
						if ((0u32 < v345)) {
							(v423, v424, v425, v426, v427) = (0u32, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), v410);
							'l162: loop {
								'b175: {
									v428 = add_r(splat(v423 as u32), a3);
									v429 = clt_r(v428, splat(v345 as u32));
									v430 = v429;
									v431 = and_r(v9, v430);
									v432 = a0.wrapping_add(18768u64);
									v435 = add64(splat64(v432 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v436 = add64(v435, splat64(0u64 as u64));
									v437 = ld_u64(base_on(&v431, 0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)), ix_on(v431, v428), 16);
									v439 = and_r(v429, ne64(v437, splat64((-1i64 as i64) as u64)));
									v440 = v439;
									v441 = and_r(v9, v440);
									v442 = add64(v435, splat64(8u64 as u64));
									v443 = ld_u64(base_on(&v441, 0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)), ix_on(v441, v428), 16);
									v445 = and_r(v439, lt64s(splat64((0i64 as i64) as u64), v443));
									v446 = fla((cx.fp as u64).wrapping_add(3328), 8);
									v447 = v445;
									v448 = and_r(v9, v447);
									v449 = bic_r(v9, v447);
									v450 = any(&v448);
									if v450 {
										v454 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v448, v428), 16);
										v455 = v454;
										(v467, v468, v469) = (v448, v455, splat(1u32 as u32));
										'l174: loop {
											'b188: {
												v470 = any(&v467);
												if v470 {
													v478 = ge64(v468, splat64(128u64 as u64));
													v479 = and_r(v467, v478);
													v480 = any(&v479);
													if v480 {
														v484 = bsl_r(v479, add_r(v469, splat(1u32 as u32)), v469);
														if v480 {
															v488 = bsl_w(v479, shr64(v468, (7u64 as u32) % 64), v468);
															(v467, v468, v469) = (v479, v488, v484);
															continue 'l174;
														} else {
															v472 = v484;
															break 'b188;
														}
													} else {
														v472 = v469;
														break 'b188;
													}
												} else {
													v472 = v469;
													break 'b188;
												}
											}
											v473 = bsl_r(v448, v472, v424);
											v474 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v448, v428), 16);
											v475 = v474;
											(v491, v492, v493) = (v448, v475, splat(1u32 as u32));
											'l197: loop {
												'b210: {
													v494 = any(&v491);
													if v494 {
														v502 = ge64(v492, splat64(128u64 as u64));
														v503 = and_r(v491, v502);
														v504 = any(&v503);
														if v504 {
															v508 = bsl_r(v503, add_r(v493, splat(1u32 as u32)), v493);
															if v504 {
																v512 = bsl_w(v503, shr64(v492, (7u64 as u32) % 64), v492);
																(v491, v492, v493) = (v503, v512, v508);
																continue 'l197;
															} else {
																v496 = v508;
																break 'b210;
															}
														} else {
															v496 = v493;
															break 'b210;
														}
													} else {
														v496 = v493;
														break 'b210;
													}
												}
												v497 = bsl_r(v448, v496, v425);
												v499 = bsl_r(v448, add_r(v473, v497), v426);
												(v458, v459, v460) = (v499, v473, v497);
												break 'b175;
											}
										}
									} else {
										(v458, v459, v460) = (v426, v424, v425);
										break 'b175;
									}
								}
								'b189: {
									v461 = bsl_r(v449, splat(0u32 as u32), v458);
									v462 = fla((cx.fp as u64).wrapping_add(3584), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v461, a3, a4, a5);
									cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v517 = v445;
										break 'b189;
									} else {
										v517 = splat(if v48 { u32::MAX } else { 0 });
										break 'b189;
									}
								}
								'b205: {
									v518 = v517;
									v519 = and_r(v9, v518);
									v520 = any(&v519);
									if v520 {
										v522 = add_r(splat(a2 as u32), v427);
										v523 = ld_u32(((cx.fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v524 = add_r(v522, v523);
										v525 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v519, v428), 16);
										v527 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v519, a1, v524, v525);
										v528 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v519, v428), 16);
										v530 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v519, a1, v527, v528);
										break 'b205;
									} else {
										break 'b205;
									}
								}
								v533 = fla((cx.fp as u64).wrapping_add(3332), 8);
								v534 = ld_u32(((cx.fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v535 = add_r(v427, v534);
								if v188 {
									v537 = v423.wrapping_add(a4);
									if v188 {
										if ((v537 < v345)) {
											(v423, v424, v425, v426, v427) = (v537, v459, v460, v461, v535);
											continue 'l162;
										} else {
											v341 = v535;
											break 'b127;
										}
									} else {
										v341 = v535;
										break 'b127;
									}
								} else {
									v341 = v535;
									break 'b127;
								}
							}
						} else {
							v341 = v410;
							break 'b127;
						}
					}
				} else {
					'b72: {
						v347 = (v37 == 1u32);
						if v347 {
							v545 = a0.wrapping_add(2384u64);
							v549 = v545;
							break 'b72;
						} else {
							v547 = a0.wrapping_add(51536u64);
							v549 = v547;
							break 'b72;
						}
					}
					'b92: {
						if v347 {
							v553 = 4096u32;
							break 'b92;
						} else {
							v553 = 8192u32;
							break 'b92;
						}
					}
					(v555, v556, v557, v558) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l98: loop {
						'b119: {
							v559 = any(&v555);
							if v559 {
								v565 = clt_r(v556, splat(v553 as u32));
								v566 = and_r(v555, v565);
								v567 = any(&v566);
								if v567 {
									v573 = ld_u32((0u64.wrapping_add((v549 as u64))) as *const u8, ix_on(v566, v556), 4);
									v575 = cne_r(v573, splat(0u32 as u32));
									v576 = and_r(v566, v575);
									v577 = bic_r(v566, v575);
									v579 = bsl_r(v577, splat(0u32 as u32), bsl_r(v576, splat(1u32 as u32), v557));
									v581 = bsl_r(v566, add_r(v558, v579), v558);
									if v567 {
										v584 = add_r(v556, splat(a4 as u32));
										(v555, v556, v557, v558) = (v566, v584, v579, v581);
										continue 'l98;
									} else {
										v561 = v581;
										break 'b119;
									}
								} else {
									v561 = v558;
									break 'b119;
								}
							} else {
								v561 = v558;
								break 'b119;
							}
						}
						'b143: {
							v562 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v561, a3, a4, a5);
							if v48 {
								v587 = ceq_r(a3, splat(0u32 as u32));
								v590 = v587;
								break 'b143;
							} else {
								v590 = splat(if v48 { u32::MAX } else { 0 });
								break 'b143;
							}
						}
						'b165: {
							v591 = v590;
							v592 = and_r(v9, v591);
							v593 = any(&v592);
							if v593 {
								v595 = add_r(splat(a2 as u32), v187);
								v597 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v592, a1, v595, splat64(((v562 as u64)) as u64));
								if v347 {
									v604 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v606 = (((v604 as u64)) as i64);
									v607 = v606.wrapping_shl((1i64 as i64) as u32);
									v611 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v592, a1, v597, splat64(((((v607 ^ v606.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64));
									break 'b165;
								} else {
									break 'b165;
								}
							} else {
								break 'b165;
							}
						}
						'b177: {
							v600 = (v562 as u64);
							if ((v600 >= 128u64)) {
								(v614, v615) = (1u32, v600);
								'l176: loop {
									v616 = v614.wrapping_add(1u32);
									if v188 {
										v622 = v615.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v622 >= 128u64)) {
												(v614, v615) = (v616, v622);
												continue 'l176;
											} else {
												v618 = v616;
												break 'b177;
											}
										} else {
											v618 = v616;
											break 'b177;
										}
									} else {
										v618 = v616;
										break 'b177;
									}
								}
							} else {
								v618 = 1u32;
								break 'b177;
							}
						}
						'b194: {
							if v347 {
								v631 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v633 = (((v631 as u64)) as i64);
								v634 = v633.wrapping_shl((1i64 as i64) as u32);
								v637 = (((v634 ^ v633.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v637 >= 128u64)) {
									(v647, v648) = (1u32, v637);
									'l202: loop {
										v649 = v647.wrapping_add(1u32);
										if v188 {
											v653 = v648.wrapping_shr(7u64 as u32);
											if v188 {
												if ((v653 >= 128u64)) {
													(v647, v648) = (v649, v653);
													continue 'l202;
												} else {
													v641 = v649;
													break 'b194;
												}
											} else {
												v641 = v649;
												break 'b194;
											}
										} else {
											v641 = v649;
											break 'b194;
										}
									}
								} else {
									v641 = 1u32;
									break 'b194;
								}
							} else {
								v641 = 0u32;
								break 'b194;
							}
						}
						v644 = (words2(add_r(v187, splat(v618.wrapping_add(v641) as u32)))[first(&v9) & 7] as u32);
						v645 = i4f8864dedff7ff44(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v549, v553, a1, a2, v644, a3, a4, a5);
						v341 = v645;
						break 'b127;
					}
				}
			}
		}
		return v341;
	}
}

/// `phase_ixhash`, called.
pub(super) unsafe fn ibea1f59d39fcd6c7(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 472);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v1, 472);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 472);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
		v19 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 2])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 472);
			v35 = i36c15e6b983f7891(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v19);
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
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(v50); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 2]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = ide1ee540c3052764(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64(v26, v1, v64);
	return ;
}

/// `bloom_x`, called.
pub(super) unsafe fn ibea289d30c594df7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v64: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v1, 0u32, splat(v6 as u32), a1, splat(v6 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v22);
					if v28 {
						v36 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v38 = clt_r(splat(v23 as u32), v36);
						v39 = and_r(v22, v38);
						v40 = any(&v39);
						if v40 {
							v47 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v39);
							v48 = bsl_r(v39, v47, v24);
							v49 = ceq_r(v48, splat(16u32 as u32));
							v50 = v49;
							v51 = and_r(v39, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v39, v56);
							v58 = bsl_r(v57, splat(v23 as u32), v26);
							v59 = orr_r(v27, v57);
							v60 = bic_r(v39, v59);
							v61 = any(&v60);
							if v61 {
								v64 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26, v27) = (v60, v64, v48, v53, v58, v59);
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
			v18 = id6a965b73ad84410(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `consolidate_enc_inner`, called.
pub(super) unsafe fn ibea5b61767542cdb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = (cx.fp as u64).wrapping_add(19968);
			v108 = (cx.fp as u64).wrapping_add(26624);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, true);
			v110 = (cx.fp as u64).wrapping_add(75776);
			core::ptr::copy((v110 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
			core::ptr::copy((v108 as u64) as *const u8, (v107 as u64) as *mut u8, 208);
			v114 = (((v108.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v118, splat(v114 as u32));
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i52731383dc0380b3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			id9595516f11ddbea(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v107 as u64), v115, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i8af63fef6cfc295b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wave_join_write_items_inner`, called.
pub(super) unsafe fn ibf067288c6623f9d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words2(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words2(v154)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_rowsout_items`'s chunk of every lane.
pub(super) unsafe fn ibf0ef9a6a93f7f81(cx: Cx) {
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
	ic5435e2d0e87c064(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe fn ibf14e6b437a5e36d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `clif_f16_width`, called.
#[inline]
pub(super) unsafe fn ibf19862febecc379(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `consolidate_segments_items_inner`, called.
pub(super) unsafe fn ibf20bb8bb3f6efe0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i020e6ef17d269600(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_claim`, called.
pub(super) unsafe fn ibf68183e601ebeb9(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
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
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 2]);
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
			(v28, v29) = (v7, v6);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `phase_open`, called.
pub(super) unsafe fn ibfbaf08eceeff136(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
	let mut v13: R<2>;
	let mut v22: u32;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<4>;
	let mut v107: u64;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v58: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v124: u32;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v243: u64;
	let mut v246: u64;
	let mut v249: u64;
	let mut v254: u32;
	let mut v262: u32;
	let mut v270: u32;
	let mut v273: u64;
	let mut v274: R<4>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: u32;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: u64;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	v13 = k;
	v22 = 0u32;
	v41 = add64(a0, splat64(184u64 as u64));
	v42 = lda_u64(v41, v13);
	v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v13);
	v45 = lda_u64(a1, v13);
	v47 = lda_u32(add64(v45, splat64(0u64 as u64)), v13);
	v48 = lda_u64(a1, v13);
	v50 = lda_u32(add64(v48, splat64(4u64 as u64)), v13);
	v51 = sub_r(v47, v50);
	(v53, v54, v55) = (v13, 0u32, splat(v22 as u32));
	'l1: loop {
		'b6: {
			v56 = any(&v53);
			if v56 {
				v100 = clt_r(splat(v54 as u32), v44);
				v101 = and_r(v53, v100);
				v102 = any(&v101);
				if v102 {
					v105 = fla((cx.fp as u64).wrapping_add(13824), 64);
					v107 = ((v54 as u64)).wrapping_mul(4u64);
					v108 = add64(v105, splat64(v107 as u64));
					v109 = lda_u64(v41, v101);
					v113 = lda_u8(add64(v109, splat64(((32u32.wrapping_add(v54) as u64)) as u64)), v101);
					v116 = ceq_r(v113, splat(1u32 as u32));
					v117 = and_r(v101, v116);
					v118 = bic_r(v101, v116);
					v120 = bsl_r(v118, splat(65540u32 as u32), bsl_r(v117, splat(8u32 as u32), v55));
					{ let i = words2(iota(0)); stj_u32(v101, v120, |j| (((cx.fp as u64).wrapping_add(13824).wrapping_add((v107 as u64))).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v102 {
						v124 = v54.wrapping_add(1u32);
						(v53, v54, v55) = (v101, v124, v120);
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
		v58 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::write_bytes((v58 as u64) as *mut u8, 0, 24);
		(((v58 as u64)) as *mut u32).write_unaligned(65540u32);
		v61 = (cx.fp as u64).wrapping_add(15876);
		(((v61 as u64)) as *mut u32).write_unaligned(8u32);
		v63 = (cx.fp as u64).wrapping_add(15880);
		(((v63 as u64)) as *mut u32).write_unaligned(4u32);
		v65 = (cx.fp as u64).wrapping_add(15884);
		(((v65 as u64)) as *mut u32).write_unaligned(4u32);
		v67 = (cx.fp as u64).wrapping_add(15888);
		(((v67 as u64)) as *mut u32).write_unaligned(4u32);
		v69 = (cx.fp as u64).wrapping_add(15892);
		(((v69 as u64)) as *mut u32).write_unaligned(4u32);
		v71 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::write_bytes((v71 as u64) as *mut u8, 0, 8);
		(((v71 as u64)) as *mut u32).write_unaligned(65540u32);
		v74 = (cx.fp as u64).wrapping_add(16644);
		(((v74 as u64)) as *mut u32).write_unaligned(4u32);
		v76 = fla((cx.fp as u64).wrapping_add(13824), 64);
		v77 = lda_u64(v41, v13);
		v79 = lda_u8(add64(v77, splat64(48u64 as u64)), v13);
		v80 = v79;
		v81 = (words2(v44)[first(&v13) & 7] as u32);
		v82 = (words2(v80)[first(&v13) & 7] as u32);
		v83 = (words2(v50)[first(&v13) & 7] as u32);
		v84 = i89f4d335b5f19d27(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a2, a5, 1u32, v76, v81, v82, v83);
		v85 = (words2(v47)[first(&v13) & 7] as u32);
		v86 = i4902a23d12d5ec96(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a2, a5, 1u32, v58, 6u32, 0u32, v85);
		v87 = (words2(v51)[first(&v13) & 7] as u32);
		v88 = i4902a23d12d5ec96(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a2, a5, 1u32, v71, 2u32, 0u32, v87);
		v89 = ceq_r(v84, splat(4294967295u32 as u32));
		v91 = orr_r(v89, ceq_r(v86, splat(4294967295u32 as u32)));
		v94 = orr_r(v91, ceq_r(v88, splat(4294967295u32 as u32)));
		v95 = and_r(v13, v94);
		v96 = bic_r(v13, v95);
		v97 = any(&v96);
		if v97 {
			'b13: {
				v127 = add64(a0, splat64(200u64 as u64));
				v128 = lda_u32(v127, v96);
				v130 = cne_r(v128, splat(4294967295u32 as u32));
				v131 = and_r(v96, v130);
				v132 = any(&v131);
				if v132 {
					v135 = lda_u32(v127, v131);
					v136 = fla((cx.fp as u64).wrapping_add(20224), 80);
					ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v131, a0, v135);
					v138 = fla((cx.fp as u64).wrapping_add(34304), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(34304), &v131, 80);
					v141 = ld_u32(((cx.fp as u64).wrapping_add(20224).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v142 = lda_u32(v127, v131);
					v143 = lda_u32(v127, v131);
					v144 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v131, a0, v143);
					v146 = lda_u64(add64(v144, splat64(336u64 as u64)), v131);
					v147 = lo::<2, 4>(v146);
					v148 = add_r(v84, splat(8u32 as u32));
					{ let i = words2(v148); stj_u32(v131, v141, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = add_r(v84, splat(208u32 as u32));
					{ let i = words2(v152); stj_u32(v131, v142, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v156 = add_r(v84, splat(144u32 as u32));
					v158 = add64(splat64(a2 as u64), cat_w(v156, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v156); stj_u64(v131, cat_w(v147, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v161 = add_r(v84, splat(4u32 as u32));
					v163 = add64(splat64(a2 as u64), cat_w(v161, R([vdupq_n_u32(0); 2])));
					v164 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v131, v161), 1);
					{ let i = words2(v161); stj_u32(v131, orr_r(v164, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v169 = fla((cx.fp as u64).wrapping_add(17664), 216);
				i449e386843d53b48(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a0);
				v171 = fla((cx.fp as u64).wrapping_add(40960), 216);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(40960), &v96, 216);
				v173 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 216);
				v174 = (((cx.fp as u64).wrapping_add(17664).wrapping_add(first(&v96) as u64 * 216)) as *const u32).read_unaligned();
				v175 = i31a15575169eaee5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v96, a2, a5, 1u32, v84, v174, true);
				v176 = ceq_r(v175, R([vdupq_n_u32(0); 2]));
				v177 = v176;
				v178 = bic_r(v96, v177);
				v179 = any(&v178);
				if v179 {
					v181 = i31a15575169eaee5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v178, a2, a5, 1u32, v86, 0u32, false);
					v183 = bsl_r(v178, ceq_r(v181, R([vdupq_n_u32(0); 2])), v176);
					v186 = v183;
					break 'b16;
				} else {
					v186 = v176;
					break 'b16;
				}
			}
			'b19: {
				v187 = v186;
				v188 = bic_r(v96, v187);
				v189 = any(&v188);
				if v189 {
					v191 = i31a15575169eaee5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v188, a2, a5, 1u32, v88, 0u32, false);
					v193 = bsl_r(v188, ceq_r(v191, R([vdupq_n_u32(0); 2])), v186);
					v196 = v193;
					break 'b19;
				} else {
					v196 = v186;
					break 'b19;
				}
			}
			v197 = v196;
			v198 = and_r(v96, v197);
			v199 = orr_r(v95, v198);
			v200 = bic_r(v96, v199);
			v201 = any(&v200);
			if v201 {
				'b24: {
					v203 = lda_u64(v41, v200);
					v205 = lda_u32(add64(v203, splat64(12u64 as u64)), v200);
					v206 = cne_r(v205, splat(0u32 as u32));
					v207 = ceq_r(v206, R([vdupq_n_u32(0); 2]));
					v208 = v207;
					v209 = and_r(v200, v208);
					v210 = any(&v209);
					if v210 {
						v213 = (words2(v50)[first(&v209) & 7] as u32);
						v214 = ie0fb2fe2f9ea19b5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v209, a2, a5, 1u32, v84, v213);
						v216 = bsl_r(v209, ceq_r(v214, R([vdupq_n_u32(0); 2])), v207);
						v219 = v216;
						break 'b24;
					} else {
						v219 = v207;
						break 'b24;
					}
				}
				'b27: {
					v220 = v219;
					v221 = bic_r(v200, v220);
					v222 = any(&v221);
					if v222 {
						v224 = (words2(v51)[first(&v221) & 7] as u32);
						v225 = ie0fb2fe2f9ea19b5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v221, a2, a5, 1u32, v88, v224);
						v227 = bsl_r(v221, ceq_r(v225, R([vdupq_n_u32(0); 2])), v219);
						v230 = v227;
						break 'b27;
					} else {
						v230 = v219;
						break 'b27;
					}
				}
				v231 = v230;
				v232 = and_r(v200, v231);
				v233 = orr_r(v199, v232);
				v234 = bic_r(v200, v233);
				v235 = any(&v234);
				if v235 {
					'b33: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v243 = a2.wrapping_add(336u64);
						(((v243 as u64)) as *mut u64).write_unaligned((l64(cat_w(v84, R([vdupq_n_u32(0); 2])))[last(&v234)] as u64));
						v246 = a2.wrapping_add(344u64);
						(((v246 as u64)) as *mut u64).write_unaligned((l64(cat_w(v86, R([vdupq_n_u32(0); 2])))[last(&v234)] as u64));
						v249 = a2.wrapping_add(352u64);
						(((v249 as u64)) as *mut u64).write_unaligned((l64(cat_w(v88, R([vdupq_n_u32(0); 2])))[last(&v234)] as u64));
						if v235 {
							v254 = 360u32;
							'l32: loop {
								(((a2.wrapping_add(((v254 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v235 {
									v262 = v254.wrapping_add(4u32);
									if v235 {
										if ((v262 < 432u32)) {
											v254 = v262;
											continue 'l32;
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								} else {
									break 'b33;
								}
							}
						} else {
							break 'b33;
						}
					}
					'b41: {
						if v235 {
							v270 = 0u32;
							'l40: loop {
								v273 = a2.wrapping_add(((432u32.wrapping_add(v270) as u64)));
								v274 = lda_u64(v41, v234);
								v277 = lda_u32(add64(v274, splat64(((v270 as u64)) as u64)), v234);
								(((v273 as u64)) as *mut u32).write_unaligned((words2(v277)[last(&v234)] as u32));
								if v235 {
									v286 = v270.wrapping_add(4u32);
									if v235 {
										if ((v286 < 128u32)) {
											v270 = v286;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					'b52: {
						v280 = v206;
						v281 = and_r(v234, v280);
						v282 = any(&v281);
						if v282 {
							v294 = (words2(v50)[first(&v281) & 7] as u32);
							v295 = i934ccec2952a1445(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v281, a0, a2, v294, a5);
							v297 = ceq_r(v295, splat(4294967295u32 as u32));
							v298 = and_r(v281, v297);
							v299 = orr_r(v233, v298);
							v300 = bic_r(v281, v299);
							v301 = any(&v300);
							if v301 {
								v308 = a2.wrapping_add(392u64);
								(((v308 as u64)) as *mut u64).write_unaligned((l64(cat_w(v295, R([vdupq_n_u32(0); 2])))[last(&v300)] as u64));
								v304 = v299;
								break 'b52;
							} else {
								v304 = v299;
								break 'b52;
							}
						} else {
							v304 = v233;
							break 'b52;
						}
					}
					v305 = bic_r(v234, v304);
					v306 = any(&v305);
					if v306 {
						v314 = lda_u32(add64(a3, splat64(32u64 as u64)), v305);
						v316 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v305, a5, a4, cat_w(v314, R([vdupq_n_u32(0); 2])));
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

/// `clif_t_hop`, called.
pub(super) unsafe fn ibfcac2853e825135(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

/// `clif_t_ld`, called.
pub(super) unsafe fn ibffddd52e206e1a2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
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

/// `clif_rows_get`, called.
pub(super) unsafe fn ibfff05cf104e1626(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

