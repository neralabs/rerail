//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_header_items_inner`, called.
pub(super) unsafe fn i4c5400e77e2485ae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `wave_head_count_items`'s chunk of every lane.
pub(super) unsafe fn i4c5a81b70714ec76(cx: Cx) {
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
	id4def53391056301(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_item`, called.
pub(super) unsafe fn i4c887abb54279d7a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v95: u32;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = 2u32.wrapping_mul(a3);
	v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v53);
	v55 = (((a5 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	i59bd42bd6e897cf9(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 168);
	core::ptr::copy((v56 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v61 = a4.wrapping_add(168u64);
	v62 = (((a5 as u64)) as *const u32).read_unaligned();
	v69 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v62).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v61 as u64)) as *mut i64).write_unaligned(((v69 as i64)));
	v72 = a4.wrapping_add(176u64);
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v72 as u64)) as *mut i64).write_unaligned(((v74 as i64)));
	v77 = a4.wrapping_add(184u64);
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v77 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(192u64);
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v95 = (((v27.wrapping_add(((v89.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v95;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe fn i4c8a45e99e23fe2e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v298: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: u64;
	let mut v458: u32;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v347: R<2>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v311: u32;
	let mut v312: R<4>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v357: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v319: R<2>;
	let mut v322: R<4>;
	let mut v365: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v488: R<2>;
	let mut v494: R<2>;
	let mut v500: R<2>;
	let mut v506: R<2>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v332: R<4>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v534: R<2>;
	let mut v535: R<4>;
	let mut v537: R<4>;
	let mut v539: R<4>;
	let mut v540: R<2>;
	let mut v543: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v389: u32;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v367: R<2>;
	let mut v369: u32;
	let mut v371: R<4>;
	let mut v376: R<4>;
	let mut v377: i32;
	let mut v381: R<2>;
	let mut v406: bool;
	let mut v402: R<2>;
	let mut v548: R<2>;
	let mut v550: R<4>;
	let mut v555: R<2>;
	let mut v561: R<2>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v583: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v397: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v566: u32;
	let mut v567: u64;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v588: bool;
	let mut v426: u32;
	let mut v427: R<4>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v576: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v434: R<2>;
	let mut v600: u32;
	let mut v601: R<4>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v630: R<2>;
	let mut v632: R<4>;
	let mut v637: R<4>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v644: u32;
	let mut v645: u64;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v661: u32;
	let mut v662: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v666: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = i040e627893afe532(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = ie33df322426dc27b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b19: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, v171);
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = (cx.fp as u64).wrapping_add(23552);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = (cx.fp as u64).wrapping_add(25088);
						i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
						v214 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v214 as u64) as *const u8, (v212 as u64) as *mut u8, 48);
						core::ptr::copy((v212 as u64) as *const u8, (v205 as u64) as *mut u8, 48);
						v218 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v220 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
						v226 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v223), 1);
						v227 = cne_r(v226, splat(0u32 as u32));
						v228 = i7429d79168640a6e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v230 = cne_r(v228, splat(4294967295u32 as u32));
						v231 = and_r(v187, v230);
						v232 = any(&v231);
						if v232 {
							v235 = i854df2eae2a43f4c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v231, v76, v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
							v237 = ceq_r(v235, splat(4294967295u32 as u32));
							v238 = and_r(v231, v237);
							v239 = orr_r(v186, v238);
							v240 = bic_r(v231, v239);
							v241 = any(&v240);
							if v241 {
								'b25: {
									v248 = mul_r(splat(4u32 as u32), v235);
									v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
									v254 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v251), 1);
									v255 = cat_w(v254, R([vdupq_n_u32(0); 2]));
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v258), 1);
									v264 = add64(v255, sx64(v261));
									v265 = cne_r(v200, splat(268435455u32 as u32));
									v268 = and_r(v265, cne_r(v200, splat(268435454u32 as u32)));
									v269 = and_r(v240, v268);
									v270 = any(&v269);
									if v270 {
										v273 = add_r(splat(5u32 as u32), v175);
										v277 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v269, v273), 4);
										v278 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v269, v76, v277);
										(v296, v297) = (v269, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v298 = any(&v296);
												if v298 {
													v306 = clt_r(v297, v204);
													v307 = and_r(v296, v306);
													v308 = any(&v307);
													if v308 {
														v311 = (words2(v297)[first(&v307) & 7] as u32);
														v312 = i3f9295b292a69a8c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v137, v140, v143, v146, v205, v149, v104, v199, v311);
														i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v278, v200, v297, v312);
														v314 = bic_r(v307, v239);
														v315 = any(&v314);
														if v315 {
															v319 = bsl_r(v314, add_r(v297, splat(1u32 as u32)), v297);
															(v296, v297) = (v314, v319);
															continue 'l24;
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
											'b48: {
												v300 = bic_r(v269, v239);
												v301 = v227;
												v302 = and_r(v300, v301);
												v303 = any(&v302);
												if v303 {
													v322 = iadf3dd01ce383779(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v76, v137, v146, v205, v149, v104);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v278, v200, v204, v322);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v327 = eq64(v255, splat64((0i64 as i64) as u64));
											v328 = bic_r(v300, v327);
											v330 = bsl_r(v328, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v332 = lda_u64(add64(v278, splat64(600u64 as u64)), v300);
											v337 = add64(v278, add64(v332, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v338 = v330;
											sta_u32(v337, v300, v338);
											i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v300, v278, v200, v338);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
								v286 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v283), 1);
								v287 = eq64(v255, v264);
								v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
								v291 = and_r(v240, v290);
								v292 = orr_r(v239, v291);
								v293 = bic_r(v240, v292);
								v294 = any(&v293);
								if v294 {
									'b45: {
										v342 = if5947bdbb58436e0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v137, v146, v149, v104, v171);
										v343 = add_r(splat(5u32 as u32), v342);
										v347 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v293, v343), 4);
										v348 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v76, v347);
										v350 = lt64s(splat64((0i64 as i64) as u64), v255);
										v351 = and_r(v293, v350);
										v352 = any(&v351);
										if v352 {
											(v363, v364) = (v351, splat(0u32 as u32));
											'l44: loop {
												'b58: {
													v365 = any(&v363);
													if v365 {
														v384 = clt_r(v364, v204);
														v385 = and_r(v363, v384);
														v386 = any(&v385);
														if v386 {
															v389 = (words2(v364)[first(&v385) & 7] as u32);
															v390 = i3f9295b292a69a8c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v385, v76, v137, v140, v143, v146, v205, v149, v104, v199, v389);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v385, v348, v286, v364, v390);
															v392 = bic_r(v385, v292);
															v393 = any(&v392);
															if v393 {
																v397 = bsl_r(v392, add_r(v364, splat(1u32 as u32)), v364);
																(v363, v364) = (v392, v397);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v367 = bic_r(v351, v292);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v367, v348, v286, v204, v255);
												v369 = ((-1i64 as i32) as u32);
												v371 = lda_u64(add64(v348, splat64(600u64 as u64)), v367);
												v376 = add64(v348, add64(v371, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2]))));
												v377 = (v369 as i32);
												sta_u32(v376, v367, splat(v377 as u32));
												i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v367, v348, v286, splat(v377 as u32));
												v381 = bsl_r(v367, add_r(v286, splat(1u32 as u32)), v286);
												v357 = v381;
												break 'b45;
											}
										} else {
											v357 = v286;
											break 'b45;
										}
									}
									'b60: {
										v359 = lt64s(splat64((0i64 as i64) as u64), v264);
										v360 = and_r(v293, v359);
										v361 = any(&v360);
										if v361 {
											(v404, v405) = (v360, splat(0u32 as u32));
											'l59: loop {
												'b73: {
													v406 = any(&v404);
													if v406 {
														v421 = clt_r(v405, v204);
														v422 = and_r(v404, v421);
														v423 = any(&v422);
														if v423 {
															v426 = (words2(v405)[first(&v422) & 7] as u32);
															v427 = i3f9295b292a69a8c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v76, v137, v140, v143, v146, v205, v149, v104, v199, v426);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v348, v357, v405, v427);
															v429 = bic_r(v422, v292);
															v430 = any(&v429);
															if v430 {
																v434 = bsl_r(v429, add_r(v405, splat(1u32 as u32)), v405);
																(v404, v405) = (v429, v434);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v408 = bic_r(v360, v292);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v408, v348, v357, v204, v264);
												v411 = lda_u64(add64(v348, splat64(600u64 as u64)), v408);
												sta_u32(add64(v348, add64(v411, cat_w(mul_r(splat(4u32 as u32), v357), R([vdupq_n_u32(0); 2])))), v408, splat((1i64 as i32) as u32));
												i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v408, v348, v357, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v402 = orr_r(v292, v293);
									v244 = v402;
									break 'b19;
								} else {
									v244 = v292;
									break 'b19;
								}
							} else {
								v244 = v239;
								break 'b19;
							}
						} else {
							v244 = v186;
							break 'b19;
						}
					}
					v245 = bic_r(v187, v244);
					v246 = any(&v245);
					if v246 {
						v438 = ceq_r(v200, splat(268435455u32 as u32));
						v439 = and_r(v245, v438);
						v440 = orr_r(v244, v439);
						v441 = bic_r(v245, v440);
						v442 = any(&v441);
						if v442 {
							'b39: {
								v445 = (((v153 as u64)) as *const u32).read_unaligned();
								v449 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v445 as u32), v104), splat(2u32 as u32))));
								v452 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v441, v449), 1);
								v454 = v452;
								v455 = v227;
								v456 = and_r(v441, v455);
								v457 = (cx.fp as u64).wrapping_add(23584);
								v458 = (((base_on(&v456, (v457 as u64)) as u64)) as *const u32).read_unaligned();
								v460 = and_r(v227, splat(if ((v458 != 0u32)) { u32::MAX } else { 0 }));
								v461 = v460;
								v462 = and_r(v441, v461);
								v463 = any(&v462);
								if v463 {
									v466 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v467 = ieff6c625c5743759(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v462, v76, v137, v140, v143, v146, v205, v149, v104, v199, v466);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v470 = v454;
								v472 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v473 = and_r(v441, v472);
								v474 = any(&v473);
								if v474 {
									'b61: {
										v476 = (((v206 as u64)) as *const u32).read_unaligned();
										v477 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v473, v76, v476);
										v478 = i362457b41c79baef(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v473, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v479 = mul_r(splat(8u32 as u32), v200);
										v482 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(0u32 as u32))));
										{ let i = words2(v482); stj_u32(v473, v174, |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v488 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(1u32 as u32))));
										{ let i = words2(v488); stj_u32(v473, v478, |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v494 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(2u32 as u32))));
										{ let i = words2(v494); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v500 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(3u32 as u32))));
										{ let i = words2(v500); stj_u32(v473, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v506 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(4u32 as u32))));
										v508 = add64(splat64(v477 as u64), cat_w(v506, R([vdupq_n_u32(0); 2])));
										v509 = and_r(v473, v461);
										v510 = bic_r(v473, v461);
										v511 = any(&v509);
										if v511 {
											v518 = mul_r(splat(8u32 as u32), v174);
											v521 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v518, splat(2u32 as u32))));
											v524 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v509, v521), 1);
											v527 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v518, splat(1u32 as u32))));
											v530 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v509, v527), 1);
											v531 = sub_r(v530, splat(1u32 as u32));
											v532 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v509, 176);
											v534 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v532, v524, v478);
											v535 = fla((cx.fp as u64).wrapping_add(39168), 80);
											i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v532, v534);
											v537 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v509, 80);
											v539 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v535, v478, v531);
											v540 = lo::<2, 4>(v539);
											v543 = v540;
											break 'b61;
										} else {
											v543 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v506); stj_u32(v473, bsl_r(v510, splat(0u32 as u32), v543), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v548 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(5u32 as u32))));
										v550 = add64(splat64(v477 as u64), cat_w(v548, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v548); stj_u32(v473, bsl_r(v510, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(6u32 as u32))));
										{ let i = words2(v555); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v561 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(7u32 as u32))));
										{ let i = words2(v561); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v511 {
											v566 = (((v209 as u64)) as *const u32).read_unaligned();
											v567 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v566);
											v568 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v570 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											iedcd49f06cc08f17(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v146, v205, v567, v175, v568, v204, false, orr_r(v570, add_r(v200, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v576 = orr_r(v440, v473);
									v514 = v576;
									break 'b55;
								} else {
									v514 = v440;
									break 'b55;
								}
							}
							v515 = bic_r(v441, v514);
							v516 = any(&v515);
							if v516 {
								v578 = add_r(splat(5u32 as u32), v175);
								v582 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v515, v578), 4);
								v583 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v515, v76, v582);
								(v586, v587) = (v515, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v588 = any(&v586);
										if v588 {
											v595 = clt_r(v587, v204);
											v596 = and_r(v586, v595);
											v597 = any(&v596);
											if v597 {
												v600 = (words2(v587)[first(&v596) & 7] as u32);
												v601 = i3f9295b292a69a8c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v76, v137, v140, v143, v146, v205, v149, v104, v199, v600);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v583, v200, v587, v601);
												v603 = bic_r(v596, v514);
												v604 = any(&v603);
												if v604 {
													v608 = bsl_r(v603, add_r(v587, splat(1u32 as u32)), v587);
													(v586, v587) = (v603, v608);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v590 = and_r(v515, v455);
										v591 = bic_r(v515, v455);
										v592 = any(&v590);
										if v592 {
											v611 = i6e46420c7f0fca2e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v137, v146, v149, v104, v171, v173);
											v612 = ic19e84e2bb28e13f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v76, v137, v140, v143, v146, v205, v149, v152, v104, v199, v611, v171, v173);
											v615 = v612;
											break 'b86;
										} else {
											v615 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v616 = bsl_r(v591, splat(4294967295u32 as u32), v615);
										if v592 {
											v621 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v616), splat(2u32 as u32))));
											v624 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v590, v621), 1);
											i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v583, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v624), R([vdupq_n_u32(0); 2])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v630 = v470;
										v632 = lda_u64(add64(v583, splat64(600u64 as u64)), v515);
										v637 = add64(v583, add64(v632, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v638 = v630;
										sta_u32(v637, v515, v638);
										i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v515, v583, v200, v638);
										v641 = and_r(v515, v461);
										v642 = any(&v641);
										if v642 {
											v644 = (((v209 as u64)) as *const u32).read_unaligned();
											v645 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v644);
											v646 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v647 = i362457b41c79baef(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v648 = cne_r(v647, splat(4294967295u32 as u32));
											v649 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i472aa9e68777bbf8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v146, v205, v645, v175, v646, v204, v648, orr_r(v649, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v657 = and_r(v460, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v658 = and_r(v515, v657);
									v659 = any(&v658);
									if v659 {
										v661 = (((v209 as u64)) as *const u32).read_unaligned();
										v662 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, v76, v661);
										v663 = (((v206 as u64)) as *const u32).read_unaligned();
										v664 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, v76, v663);
										v666 = (((v664.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										if4d725fd541e9eb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, splat64(v662 as u64), splat(v666 as u32), v175, v583, v200);
										return ;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_reindex`, called.
pub(super) unsafe fn i4ca11fedebfd1382(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) {
	let mut v6: R<2>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v54: R<2>;
	let mut v58: u64;
	let mut v68: u32;
	let mut v69: u64;
	let mut v83: u32;
	let mut v89: u64;
	let mut v97: u32;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v110: u32;
	let mut v121: u32;
	let mut v131: u32;
	let mut v135: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v145: u32;
	v6 = k;
	v12 = 0u32;
	v24 = a0.wrapping_add(352u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	v27 = 384u32.wrapping_add(((v25 as u32)));
	(v29, v30) = (v6, a2);
	'l1: loop {
		'b6: {
			v31 = any(&v29);
			if v31 {
				v40 = clt_r(v30, splat(a1 as u32));
				v41 = and_r(v29, v40);
				v42 = any(&v41);
				if v42 {
					v45 = v27.wrapping_add(32u32);
					v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), v30));
					{ let i = words2(v47); stj_u32(v41, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v42 {
						v54 = bsl_r(v41, add_r(v30, splat(a3 as u32)), v30);
						(v29, v30) = (v41, v54);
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
		'b13: {
			v35 = ceq_r(a2, splat(0u32 as u32));
			v36 = and_r(v6, v35);
			v37 = any(&v36);
			if v37 {
				'b15: {
					v58 = a0.wrapping_add(((v27 as u64)));
					(((v58 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v27.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v37 {
						v68 = 0u32;
						'l14: loop {
							v69 = v58.wrapping_add(8u64);
							(((v69.wrapping_add(((2u32.wrapping_mul(v68) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v37 {
								v97 = v68.wrapping_add(1u32);
								if v37 {
									if ((v97 < 4u32)) {
										v68 = v97;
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
				(((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v27.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v83 = v27.wrapping_add(32u32);
				(((v24 as u64)) as *mut u64).write_unaligned(((v83.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v89 = a0.wrapping_add(360u64);
				(((v89 as u64)) as *mut u64).write_unaligned(((v27 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v37 {
					if ((384u32 < v27)) {
						(v105, v106) = (384u32, splat(v12 as u32));
						'l26: loop {
							'b31: {
								v110 = (((a0.wrapping_add(((v105.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v110 <= 4u32)) {
									v121 = (((a0.wrapping_add(((v105 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v121 != 4294967295u32)) {
										i584233b67fc90e6a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v36, a0, v105);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v37 {
								v131 = (((a0.wrapping_add(((v105.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v135 = (((a0.wrapping_add(((v105.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v136 = v105.wrapping_add(32u32);
								v138 = 4u32.wrapping_mul(v131).wrapping_add(7u32);
								v141 = v136.wrapping_add(((v138 & ((!7u32)))));
								v143 = v141.wrapping_add(8u32.wrapping_mul(v135));
								v144 = bsl_r(v36, splat(v143 as u32), v106);
								v145 = v143;
								if v37 {
									if ((v145 < v27)) {
										(v105, v106) = (v145, v144);
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `wave_filter_scan_items`'s chunk of every lane.
pub(super) unsafe fn i4ced91f60f9fd003(cx: Cx) {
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
	i233dbd5a6ee1e293(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_header_items_inner`, called.
pub(super) unsafe fn i4d1e0362e75e750f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `wv_run_get`, called.
pub(super) unsafe fn i4d32b9aeff13d4c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: R<4>;
	let mut v11: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = lda_u64(a1, v0);
	v11 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	v16 = lda_u32(add64(v9, mul64(cat_w(add_r(v11, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v0);
	v17 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `sk_remove`, called.
pub(super) unsafe fn i4d63b5aaf4d4a78b(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v26: u64;
	let mut v32: u64;
	let mut v30: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v50: R<2>;
	let mut v51: i64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v76: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v233: R<2>;
	let mut v129: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v130: u64;
	let mut v150: bool;
	let mut v137: u32;
	let mut v152: R<4>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v198: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v230: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	'b3: {
		v9 = k;
		v13 = 0u64;
		v15 = 0u32;
		v26 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v26)) {
			v32 = a2;
			break 'b3;
		} else {
			v30 = (((a0 as u64)) as *const u64).read_unaligned();
			v32 = v30;
			break 'b3;
		}
	}
	if ((v32 == 0u64)) {
		return ;
	} else {
		v37 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v39 = v37;
		v41 = lo::<2, 4>(shr64(v39, (56u64 as u32) % 64));
		v43 = orr_r(shl64(v39, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v45, v46, v47) = (v9, v43, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v48 = any(&v45);
				if v48 {
					v63 = eq64(and_r(v46, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v64 = and_r(v45, v63);
					v65 = any(&v64);
					if v65 {
						v69 = bsl_w(v64, shl64(v46, (1u64 as u32) % 64), v46);
						v71 = bsl_r(v64, add_r(v47, splat(1u32 as u32)), v47);
						(v45, v46, v47) = (v64, v69, v71);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v50 = add_r(v47, splat(1u32 as u32));
			v51 = (v32 as i64);
			i6138a34b74782fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v37, v51.wrapping_neg());
			v54 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v54.wrapping_sub(v32));
			v57 = a0.wrapping_add(8u64);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			if ((v58 == 2u64)) {
				ie3929b471466f316(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
				return ;
			} else {
				v76 = (((v57 as u64)) as *const u64).read_unaligned();
				if ((v76 == 1u64)) {
					ibaba9790513dbf5e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
					return ;
				} else {
					v81 = (((v57 as u64)) as *const u64).read_unaligned();
					if ((v81 == 0u64)) {
						v84 = i4e545583fdcb949f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v51);
						v86 = ne64(v84, splat64((0i64 as i64) as u64));
						v87 = and_r(v9, v86);
						v88 = bic_r(v9, v87);
						v89 = any(&v88);
						if v89 {
							'b25: {
								if v89 {
									v129 = 0u32;
									'l24: loop {
										v130 = a0.wrapping_add(80u64);
										(((v130.wrapping_add(((v129 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v89 {
											v137 = v129.wrapping_add(1u32);
											if v89 {
												if ((v137 < 256u32)) {
													v129 = v137;
													continue 'l24;
												} else {
													(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
													break 'b25;
												}
											} else {
												(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
												break 'b25;
											}
										} else {
											(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
											break 'b25;
										}
									}
								} else {
									(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
									break 'b25;
								}
							}
							'l25: loop {
								v150 = any(&v145);
								if v150 {
									v152 = cat_w(v146, R([vdupq_n_u32(0); 2]));
									v154 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v156 = lt64(v152, splat64(v154 as u64));
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										'b39: {
											v161 = a0.wrapping_add(1360u64);
											v164 = add64(splat64(v161 as u64), mul64(cat_w(v146, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
											v166 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v157, v146), 16);
											v168 = ge64s(splat64((0i64 as i64) as u64), v166);
											v169 = and_r(v157, v168);
											v170 = bic_r(v157, v169);
											v171 = bic_r(v170, v87);
											v172 = any(&v171);
											if v172 {
												v176 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v171, v146), 16);
												v178 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v171, 0u64, 0u32, v176);
												v179 = bsl_w(v171, v178, v147);
												v181 = v179;
												v184 = bsl_r(v171, (lo::<2, 4>(shr64(v181, (56u64 as u32) % 64))), v148);
												v186 = orr_r(shl64(v181, (8u64 as u32) % 64), splat64(128u64 as u64));
												(v195, v196, v197) = (v171, v186, splat(0u32 as u32));
												'l38: loop {
													'b46: {
														v198 = any(&v195);
														if v198 {
															v214 = eq64(and_r(v196, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
															v215 = and_r(v195, v214);
															v216 = any(&v215);
															if v216 {
																v220 = bsl_w(v215, shl64(v196, (1u64 as u32) % 64), v196);
																v222 = bsl_r(v215, add_r(v197, splat(1u32 as u32)), v197);
																(v195, v196, v197) = (v215, v220, v222);
																continue 'l38;
															} else {
																break 'b46;
															}
														} else {
															break 'b46;
														}
													}
													v201 = bsl_r(v171, add_r(v197, splat(1u32 as u32)), v149);
													v202 = a0.wrapping_add(80u64);
													v204 = add64(splat64(v202 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
													v205 = ld_u8((0u64.wrapping_add((v202 as u64))) as *const u8, ix_on(v171, v184), 1);
													v208 = cgt_r(v201, v205);
													v209 = and_r(v171, v208);
													v210 = any(&v209);
													if v210 {
														{ let i = words2(v184); stj_u8(v209, and_r(v201, splat(0xff)), |j| ((0u64.wrapping_add((v202 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													} else {
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													}
												}
											} else {
												(v189, v190, v191) = (v147, v148, v149);
												break 'b39;
											}
										}
										v192 = bic_r(v157, v87);
										v193 = any(&v192);
										if v193 {
											v230 = bsl_r(v192, add_r(v146, splat(1u32 as u32)), v146);
											(v145, v146, v147, v148, v149) = (v192, v230, v189, v190, v191);
											continue 'l25;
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
						} else {
							return ;
						}
					} else {
						v91 = mul_r(v41, splat(32u32 as u32));
						v93 = clt_r(v50, splat(32u32 as u32));
						v94 = bic_r(v9, v93);
						v95 = bsl_r(v94, splat(32u32 as u32), v50);
						v97 = sub_r(add_r(v91, v95), splat(1u32 as u32));
						v98 = a0.wrapping_add(51536u64);
						v101 = add64(splat64(v98 as u64), mul64(cat_w(v97, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v102 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v103 = (v32 as u32);
						v105 = cgt_r(v102, splat(v103 as u32));
						v106 = and_r(v9, v105);
						v107 = bic_r(v9, v105);
						v108 = ld_u32(base_on(&v106, 0u64.wrapping_add((v98 as u64))), ix_on(v106, v97), 4);
						{ let i = words2(v97); stj_u32(v9, bsl_r(v107, splat(0u32 as u32), sub_r(v108, splat(v103 as u32))), |j| ((0u64.wrapping_add((v98 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v112 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = v113;
						v115 = and_r(v9, v114);
						v116 = a0.wrapping_add(80u64);
						v118 = add64(splat64(v116 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
						v119 = ld_u8(base_on(&v115, 0u64.wrapping_add((v116 as u64))), ix_on(v115, v41), 1);
						v123 = and_r(v113, cge_r(v95, v119));
						v124 = and_r(v9, v123);
						v125 = any(&v124);
						if v125 {
							v233 = id14e11fdca2fcf95(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v124, a0, v41);
							{ let i = words2(v41); stj_u8(v124, v233, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `delta_start`, called.
pub(super) unsafe fn i4d64372ead9443f7(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v11);
			'l3: loop {
				'b7: {
					v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v20, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v20, v68, v55, v19);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v20, 4294967295u32, v55, v19);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v48, v45);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v11, 0u32, v10);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `ch_measure`, called.
pub(super) unsafe fn i4d89416d5c1b2c89(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v4: R<2>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v116: u32;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v162: i64;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 2])));
	{ let i = words2(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = i5698df3f1f16a01a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		v54 = fla((cx.fp as u64).wrapping_add(18176), 80);
		i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v53);
		v56 = fla((cx.fp as u64).wrapping_add(30208), 80);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v58 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(0u32 as u32));
		v59 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v59);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v62 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(1u32 as u32));
		v63 = i2dd15516fda3a131(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v58, v62);
		v64 = ib6660b8956821940(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, true, (0i64 as i64), (0i64 as i64));
		(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v50, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v80 = any(&v67);
				if v80 {
					v89 = cne_r(v68, splat(4294967295u32 as u32));
					v90 = and_r(v67, v89);
					v91 = any(&v90);
					if v91 {
						'b13: {
							v94 = i656692c8087a7239(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v95 = bsl_w(v90, v94, v69);
							v96 = ie8f00149f55d235f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v97 = bsl_w(v90, v96, v70);
							v98 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v71);
							v99 = i5fe38e5b4432bec4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v58, v62, v95, v97);
							v101 = bsl_r(v90, add_r(v72, splat(1u32 as u32)), v72);
							v103 = bsl_r(v90, add_r(v73, v99), v73);
							v104 = cgt_r(v99, splat(16u32 as u32));
							v107 = and_r(v104, ceq_r(v74, splat(0u32 as u32)));
							v108 = and_r(v90, v107);
							v109 = bsl_r(v108, splat(2u32 as u32), v74);
							v110 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v28, v68);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v110);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v90, 80);
							v113 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, v54, v68, splat(4u32 as u32));
							v114 = bsl_w(v90, v113, v75);
							v116 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v118 = bsl_w(v90, splat64(((v116 as i64)) as u64), v76);
							v120 = eq64(v114, v118);
							v121 = and_r(v90, v120);
							v122 = bic_r(v90, v121);
							v123 = bic_r(v122, v49);
							v124 = any(&v123);
							if v124 {
								v128 = bsl_r(v123, add_r(v77, splat(1u32 as u32)), v77);
								v129 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v28, v68);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v129);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v123, 80);
								v132 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, v54, v68, splat(5u32 as u32));
								v133 = bsl_w(v123, v132, v78);
								v134 = i2b28bc86a3aba6a6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v123, a1, v133, v99);
								v136 = ceq_r(v134, splat(4294967295u32 as u32));
								v137 = and_r(v123, v136);
								v138 = bic_r(v123, v136);
								v140 = bsl_r(v137, add_r(v79, splat(1u32 as u32)), v79);
								v141 = ceq_r(v63, R([vdupq_n_u32(0); 2]));
								v143 = and_r(v141, cne_r(v134, splat(6u32 as u32)));
								v146 = and_r(v143, ceq_r(v109, splat(0u32 as u32)));
								v147 = and_r(v138, v146);
								v148 = bsl_r(v147, splat(3u32 as u32), v109);
								(v151, v152, v153, v154) = (v148, v128, v133, v140);
								break 'b13;
							} else {
								(v151, v152, v153, v154) = (v109, v77, v78, v79);
								break 'b13;
							}
						}
						v155 = bic_r(v90, v49);
						v156 = any(&v155);
						if v156 {
							v158 = i5ed00fc788c76e2d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v58, v62, v98, v95, v97);
							v159 = bsl_r(v155, v158, v68);
							(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v155, v159, v95, v97, v98, v101, v103, v151, v114, v118, v152, v153, v154);
							continue 'l3;
						} else {
							(v82, v83, v84, v85, v86) = (v101, v151, v103, v152, v154);
							break 'b8;
						}
					} else {
						(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
						break 'b8;
					}
				} else {
					(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v162 = ((-1i64 as i32) as i64);
					v163 = ibfdb9873fe46af4c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, v162, v162);
					v165 = cgt_r(v82, splat(64u32 as u32));
					v166 = and_r(v50, v165);
					v167 = bic_r(v50, v165);
					v168 = bsl_r(v166, splat(1u32 as u32), v83);
					v169 = cgt_r(v163, splat(16u32 as u32));
					v172 = and_r(v169, ceq_r(v168, splat(0u32 as u32)));
					v173 = and_r(v167, v172);
					v174 = bsl_r(v173, splat(2u32 as u32), v168);
					v176 = cne_r(v174, splat(0u32 as u32));
					v177 = and_r(v50, v176);
					v178 = any(&v177);
					if v178 {
						{ let i = words2(v42); stj_u32(v177, v174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v182 = orr_r(v49, v177);
						v185 = v182;
						break 'b18;
					} else {
						v185 = v49;
						break 'b18;
					}
				}
				v186 = bic_r(v50, v185);
				v187 = any(&v186);
				if v187 {
					v189 = v63;
					v190 = bic_r(v186, v189);
					v192 = add_r(v82, bsl_r(v190, splat(1u32 as u32), splat(0u32 as u32)));
					v195 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v192, splat(1u32 as u32))));
					{ let i = words2(v30); stj_u32(v186, add_r(v195, mul_r(splat(4u32 as u32), add_r(v84, v163))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v34); stj_u32(v186, bsl_r(v190, add_r(splat(2u32 as u32), v85), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(v38); stj_u32(v186, orr_r(v192, R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `row_is`, called.
pub(super) unsafe fn i4dc0e047ec141736(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v26: R<2>;
	let mut v47: R<2>;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(v19, v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a1, a2, v19);
					v36 = ie53b325a6f5ccf9f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `ukl_atomic_add_at`, called.
#[inline]
pub(super) unsafe fn i4dc486f6a9337928(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v6 = { let b = bits(&v0); let x = (a2 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(((a1 as u64))) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
	return v6;
}

/// `runs_claim`, called.
pub(super) unsafe fn i4dc65c94c56a6d10(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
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
		v10 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
		v12 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words2(splat(a1 as u32)); let ys = [0; 8]; let b = bits(&v3); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, v10);
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(340u64 as u64));
			v21 = cgt_r(v12, v10);
			v22 = bic_r(v16, v21);
			{ let a = l64(v19); let xs = words2(sub_r(v13, bsl_r(v22, v10, v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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

/// `rr_child`, called.
pub(super) unsafe fn i4e052317d6608eda(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v26: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = add64(a0, splat64(32u64 as u64));
	v14 = lda_u64(v11, v0);
	v15 = ibd0198a45edc26e6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, a1);
	(v17, v18, v19, v20, v21) = (v0, v15, splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v30 = cne_r(v18, splat(4294967295u32 as u32));
				v31 = and_r(v17, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i624b2e832a4fd0ed(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v18);
					v39 = bsl_r(v31, R(core::array::from_fn(|r| vshlq_u32(and_r(v35, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v19);
					v41 = ceq_r(v39, splat(a2 as u32));
					v42 = and_r(v31, v41);
					v43 = bsl_r(v42, v18, v20);
					v44 = orr_r(v21, v42);
					v45 = bic_r(v31, v44);
					v46 = any(&v45);
					if v46 {
						v49 = ic333d7b045f690bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v45, a0, a1, v18);
						v50 = bsl_r(v45, v49, v18);
						(v17, v18, v19, v20, v21) = (v45, v50, v39, v43, v44);
						continue 'l1;
					} else {
						(v24, v25) = (v44, v43);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v0, v24);
		return bsl_r(v26, splat(4294967295u32 as u32), v25);
	}
}

/// `state_has`, called.
pub(super) unsafe fn i4e1f7eb826e51407(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(13568), 352);
	v7 = fla((cx.fp as u64).wrapping_add(24832), 352);
	iaf3d3258b61a1ebe(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, a0, a1, a2, a3);
	v9 = fla((cx.fp as u64).wrapping_add(66048), 352);
	cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(66048), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(24832), &v0, 352);
	v12 = i69c70cd3e59f2730(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v0, v6);
	return cne_r(v12, splat(4294967295u32 as u32));
}

/// `order_passes_items_inner`, called.
pub(super) unsafe fn i4e3a5904f6f5d00e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = ib7927ec71adad626(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `merge_sort`'s chunk of every lane.
pub(super) unsafe fn i4e534d241cb1cc19(cx: Cx) {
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
	i16772891305fa1f7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_few_remove`, called.
pub(super) unsafe fn i4e545583fdcb949f(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v13: i64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v28: R<4>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v37: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v24: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v87: R<2>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v13 = 0i64;
	(v15, v16, v17, v18, v19) = (v2, splat(0u32 as u32), v7, splat64(v13 as u64), splat64(v13 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v15);
			if v20 {
				v28 = cat_w(v16, R([vdupq_n_u32(0); 2]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v15, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v16, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v16), 16);
						v44 = ne64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = bic_r(v33, v45);
						v47 = bic_r(v46, v17);
						v48 = any(&v47);
						if v48 {
							v51 = add64(v40, splat64(8u64 as u64));
							v52 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v47, v16), 16);
							v54 = ge64s(splat64((0i64 as i64) as u64), v52);
							v55 = and_r(v47, v54);
							v57 = bsl_w(v55, splat64((((-1i64 as i32) as i64)) as u64), v18);
							v58 = orr_r(v17, v55);
							v59 = bic_r(v47, v45);
							v60 = bic_r(v59, v58);
							v61 = any(&v60);
							if v61 {
								v70 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v60, v16), 16);
								v73 = lt64s(splat64((0i64 as i64) as u64), sub64(v70, splat64(a2 as u64)));
								v74 = and_r(v60, v73);
								v75 = bic_r(v60, v73);
								v76 = ld_u64(base_on(&v74, 0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)), ix_on(v74, v16), 16);
								v79 = bsl_w(v75, splat64((0i64 as i64) as u64), bsl_w(v74, sub64(v76, splat64(a2 as u64)), v19));
								{ let i = words2(v16); stj_u64(v60, v79, |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
								v81 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v60, v16), 16);
								v82 = bsl_w(v60, v81, v57);
								v83 = orr_r(v58, v60);
								(v64, v65, v66) = (v83, v82, v79);
								break 'b11;
							} else {
								(v64, v65, v66) = (v58, v57, v19);
								break 'b11;
							}
						} else {
							(v64, v65, v66) = (v17, v18, v19);
							break 'b11;
						}
					}
					v67 = bic_r(v33, v64);
					v68 = any(&v67);
					if v68 {
						v87 = bsl_r(v67, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18, v19) = (v67, v87, v64, v65, v66);
						continue 'l1;
					} else {
						(v22, v23) = (v64, v65);
						break 'b6;
					}
				} else {
					(v22, v23) = (v17, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v17, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v2, v22);
		return bsl_w(v24, splat64((((-1i64 as i32) as i64)) as u64), v23);
	}
}

/// `wave_filter_write`'s chunk of every lane.
pub(super) unsafe fn i4e5a54967b61df92(cx: Cx) {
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
	ie97d4e991edb58fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_index_one`, called.
pub(super) unsafe fn i4e71891ebb460fff(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i7c7fe6ff472504e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `k0_pass_place_items`'s chunk of every lane.
pub(super) unsafe fn i4e870b3abbf3a3e2(cx: Cx) {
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
	idbd30562c33d4496(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_put`, called.
pub(super) unsafe fn i4eb10e303d3ba2be(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	v2 = k;
	v10 = 0u32;
	v18 = (l64(a0)[first(&v2) & 7] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a2)[first(&v2) & 7] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(324u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v36 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a3), splat(0u32 as u32))));
		(v40, v41, v42, v43, v44) = (v2, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32), splat(v10 as u32));
		'l3: loop {
			'b8: {
				v45 = any(&v40);
				if v45 {
					v68 = clt_r(v41, v30);
					v69 = and_r(v40, v68);
					v70 = any(&v69);
					if v70 {
						'b13: {
							v76 = add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2])));
							v78 = ceq_r(v41, splat(3u32 as u32));
							v79 = and_r(v69, v78);
							v80 = bic_r(v69, v78);
							v81 = bsl_r(v79, splat(0u32 as u32), v42);
							v82 = any(&v80);
							if v82 {
								v85 = lda_u32(v29, v80);
								v86 = bsl_r(v80, v85, v43);
								v91 = bsl_r(v80, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, a1), v41))), v44);
								v94 = lda_u32(add64(a0, cat_w(v91, R([vdupq_n_u32(0); 2]))), v80);
								v95 = bsl_r(v80, v94, v81);
								(v98, v99, v100) = (v95, v86, v91);
								break 'b13;
							} else {
								(v98, v99, v100) = (v81, v43, v44);
								break 'b13;
							}
						}
						sta_u32(v76, v69, v98);
						if v70 {
							v104 = bsl_r(v69, add_r(v41, splat(1u32 as u32)), v41);
							(v40, v41, v42, v43, v44) = (v69, v104, v98, v99, v100);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v49 = add64(a2, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v50 = lda_u32(v29, v2);
			v57 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v50, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			sta_u32(v49, v2, mul_r(v57, a4));
			v63 = cne_r(a5, splat(4294967295u32 as u32));
			v64 = and_r(v2, v63);
			v65 = any(&v64);
			if v65 {
				sta_u32(add64(a2, cat_w(add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 2]))), v64, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, a6);
		return ;
	}
}

