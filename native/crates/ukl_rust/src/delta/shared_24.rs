//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_passes_again`'s chunk of every lane.
pub(super) unsafe fn i6d335da1dbad6886(cx: Cx) {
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
	i1795860322d10827(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_header_items_inner`, called.
pub(super) unsafe fn i6d38d53e6bd4d1a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `clif_rows_get`, called.
pub(super) unsafe fn i6d81a54d447e5a6a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `merge_seal_inner`, called.
pub(super) unsafe fn i6d8f26d00a05738c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v161: u64;
	let mut v163: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: u64;
	let mut v176: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v8, a5, a3, v59);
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
			v113 = cne_r(v81, splat(0u32 as u32));
			v114 = and_r(v100, v113);
			v115 = orr_r(v99, v114);
			v116 = bic_r(v100, v115);
			v117 = any(&v116);
			if v117 {
				'b15: {
					v120 = (cx.fp as u64).wrapping_add(19968);
					v121 = (cx.fp as u64).wrapping_add(26624);
					i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v53, v67, v70, false);
					v123 = (cx.fp as u64).wrapping_add(57856);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
					core::ptr::copy((v121 as u64) as *const u8, (v120 as u64) as *mut u8, 208);
					v127 = (((v121.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v128 = (cx.fp as u64).wrapping_add(33280);
					v129 = v67.wrapping_add(4u64);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v53, v130);
					v132 = (cx.fp as u64).wrapping_add(35328);
					i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v131, v127);
					v134 = (cx.fp as u64).wrapping_add(41472);
					core::ptr::copy((v134 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					core::ptr::copy((v132 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
					v138 = (((v132.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v139 = (((v129 as u64)) as *const u32).read_unaligned();
					v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v53, v139);
					v141 = (cx.fp as u64).wrapping_add(38400);
					core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
					v143 = (((v141 as u64)) as *const u64).read_unaligned();
					v145 = (((v143.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((!((v145 != 0u32)))) {
						i8968730c8438a286(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v120, v140);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					if692e20fe45e62b6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v116, v120, v128, v140, 0u64);
					core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
					v155 = (((v141 as u64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((!((v157 != 0u32)))) {
						v161 = v78.wrapping_add(372u64);
						v163 = (((v140.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
						(((v161 as u64)) as *mut u32).write_unaligned(((v163 as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
				v169 = (((v141 as u64)) as *const u64).read_unaligned();
				v171 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				if ((v171 != 0u32)) {
					v174 = v78.wrapping_add(360u64);
					v176 = (((v138.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					(((v174 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v176)));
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

/// `wv_known_mask`, called.
pub(super) unsafe fn i6df9434145f9d84e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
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
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: u32;
	'b4: {
		v0 = k;
		v4 = 0u32;
		v10 = false;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26, v27) = (v0, 0u32, splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v28 = any(&v22);
				if v28 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v22);
					v34 = bsl_r(v22, v33, v24);
					v36 = clt_r(splat(v23 as u32), v34);
					v37 = and_r(v22, v36);
					v38 = any(&v37);
					if v38 {
						v45 = bsl_r(v37, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v23))) as u32)), v25);
						v48 = lda_u32(add64(a0, cat_w(v45, R([vdupq_n_u32(0); 2]))), v37);
						v49 = ceq_r(v48, splat(2u32 as u32));
						v51 = orr_r(v49, ceq_r(v48, splat(4u32 as u32)));
						v54 = bsl_r(v37, orr_r(v51, ceq_r(v48, splat(5u32 as u32))), v26);
						v55 = v54;
						v56 = and_r(v37, v55);
						v59 = bsl_r(v56, orr_r(v27, splat(1u32.wrapping_shl(v23 as u32) as u32)), v27);
						if v38 {
							v62 = v23.wrapping_add(1u32);
							(v22, v23, v24, v25, v26, v27) = (v37, v62, v34, v45, v54, v59);
							continue 'l3;
						} else {
							v20 = v59;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v18 = i475298e41aafff84(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_put`, called.
pub(super) unsafe fn i6e527249f8034f58(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `cache_is_key`, called.
pub(super) unsafe fn i6e5fb13b66fc8a82(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v41: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v70: u32;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				if v30 {
					if ((0u32 < a3)) {
						(v36, v37, v38, v39, v40) = (v29, 0u32, splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
						'l9: loop {
							v41 = add64(v16, splat64(8u64 as u64));
							v43 = (2u32.wrapping_mul(v37) as u64);
							v45 = ld_u16(base_on(&v36, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v43 as u64))), ix_on(v36, a1), 1);
							v47 = bsl_r(v36, v45, v38);
							v51 = lda_u32(add64(a4, splat64((((v37 as u64)).wrapping_mul(4u64)) as u64)), v36);
							v53 = cne_r(v47, v51);
							v54 = and_r(v36, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v39);
							v56 = orr_r(v40, v54);
							v57 = bic_r(v36, v56);
							v58 = any(&v57);
							if v58 {
								v70 = v37.wrapping_add(1u32);
								if v58 {
									if ((v70 < a3)) {
										(v36, v37, v38, v39, v40) = (v57, v70, v47, v55, v56);
										continue 'l9;
									} else {
										(v60, v61) = (v56, v55);
										break 'b8;
									}
								} else {
									(v60, v61) = (v56, v55);
									break 'b8;
								}
							} else {
								(v60, v61) = (v56, v55);
								break 'b8;
							}
						}
					} else {
						(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v62 = bic_r(v29, v60);
			v63 = bsl_r(v62, splat(if true { u32::MAX } else { 0 }), v61);
			v34 = v63;
			break 'b5;
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `merge_places_items`'s chunk of every lane.
pub(super) unsafe fn i6ea08403b956f34f(cx: Cx) {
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
	icf23934df1026130(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `bloom_word_at`, called.
pub(super) unsafe fn i6ec30dd94cf2bb13(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = id6a965b73ad84410(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words2(a3); let w1 = words2(a2); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
}

/// `enc_raw`, called.
pub(super) unsafe fn i6ecda316bc43498c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, splat(a2 as u32));
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = id86310ee1ec8f533(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = i83fdc160cdb4580f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = ie13b45569180941e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, v52, v53);
					v55 = id86310ee1ec8f533(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = i83fdc160cdb4580f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 2])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), splat(a2 as u32)))), R([vdupq_n_u32(0); 2]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), splat(a2 as u32)))), R([vdupq_n_u32(0); 2]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 2])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

/// `wv_mode`, called.
pub(super) unsafe fn i6f00402662c89b3d(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v166: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i42a08ed0a5040003(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = i42a08ed0a5040003(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 2]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = i42a08ed0a5040003(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 2]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn i6f082b8578a1a27b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v17 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v19 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<2, 4>(v17);
		v25 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, v28, 1u32);
		v30 = lo::<2, 4>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<2, 4>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v7 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words2(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a0)[first(&v67) & 7] as u64);
					v69 = (l64(a1)[first(&v67) & 7] as u64);
					v70 = (l64(a2)[first(&v67) & 7] as u64);
					v71 = (words2(v38)[first(&v67) & 7] as u32);
					v72 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v67, v68, v69, v70, 4u32, v71);
					v73 = bsl_r(v67, splat(v72 as u32), v60);
					v74 = bic_r(v58, v67);
					(v58, v59, v60) = (v74, v67, v73);
					continue 'l3;
				} else {
					v76 = bsl_r(v44, v60, v41);
					v49 = v76;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `clif_rel_get`, called.
pub(super) unsafe fn i6f1b0e5abe37342c(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: u32;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v45: bool;
	let mut v58: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v24 = (a4 as u32);
				v28 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v32 = cne_r(and_r(ne64(v28, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v33 = and_r(v3, v32);
				v34 = bic_r(v3, v32);
				v35 = any(&v33);
				if v35 {
					'b10: {
						v41 = bsl_r(v33, splat(a1 as u32), splat(0u32 as u32));
						if v35 {
							(v47, v48, v49, v50, v51, v52, v53, v54) = (v33, v41, splat64(0u64 as u64), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v58 = lda_u32(add64(a0, cat_w(add_r(v48, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v62 = lda_u64(add64(a0, cat_w(add_r(v48, splat(144u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
									v63 = bsl_w(v47, v62, v49);
									v65 = and_r(clt_r(a2, v58), splat(1));
									v72 = cne_r(and_r(and_r(v65, and_r(ne64(v63, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v73 = and_r(v47, v72);
									v74 = bic_r(v47, v72);
									v75 = any(&v73);
									if v75 {
										v85 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v88 = cne_r(and_r(v85, splat(64u32 as u32)), splat(0u32 as u32));
										v89 = and_r(v73, v88);
										v90 = bic_r(v73, v88);
										v92 = bsl_r(v90, v48, bsl_r(v89, splat(v24 as u32), v50));
										v94 = add_r(v92, (lo::<2, 4>(v63)));
										v98 = lda_u64(add64(a0, cat_w(add_r(v48, splat(152u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(160u32 as u32)), R([vdupq_n_u32(0); 2]))), v73);
										v104 = and_r(ne64(v98, splat64(0u64 as u64)), splat(1));
										v108 = and_r(and_r(v104, and_r(clt_r(a2, v102), splat(1))), splat(0xff));
										v110 = add_r(v48, (lo::<2, 4>(v98)));
										v113 = cne_r(v108, splat((0i64 as i32) as u32));
										v114 = and_r(v73, v113);
										v115 = bic_r(v73, v113);
										v117 = bsl_r(v115, v94, bsl_r(v114, v110, v51));
										v118 = bsl_r(v73, v117, v48);
										(v121, v122, v123) = (v118, v92, v117);
										break 'b17;
									} else {
										(v121, v122, v123) = (v48, v50, v51);
										break 'b17;
									}
								}
								v124 = bsl_r(v74, v121, v52);
								v125 = bsl_r(v74, v58, v53);
								v126 = orr_r(v54, v74);
								v127 = bic_r(v47, v126);
								v128 = any(&v127);
								if v128 {
									(v47, v48, v49, v50, v51, v52, v53, v54) = (v127, v121, v63, v122, v123, v124, v125, v126);
									continue 'l9;
								} else {
									(v77, v78) = (v125, v124);
									break 'b10;
								}
							}
						} else {
							(v77, v78) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v35 {
						v132 = sub_r(a2, v77);
						v134 = i1a9268f4e04885d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, add_r(v78, splat(40u32 as u32)), v132, a3);
						v135 = bsl_w(v33, v134, splat64(0u64 as u64));
						v44 = v135;
						break 'b8;
					} else {
						v44 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v44 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v45 = any(&v34);
			if v45 {
				v141 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v34);
				v142 = sub_r(a2, v141);
				v144 = i1a9268f4e04885d5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, splat(a1.wrapping_add(40u32) as u32), v142, a3);
				v145 = bsl_w(v34, v144, v44);
				v39 = v145;
				break 'b5;
			} else {
				v39 = v44;
				break 'b5;
			}
		} else {
			v37 = i404422e2f56a3f6f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_ranges`'s chunk of every lane.
pub(super) unsafe fn i6f57dbc694ec4536(cx: Cx) {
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
	i0cfc0b99b5c1f001(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `i128_sub`, called.
pub(super) unsafe fn i6f6cc3cc63319a25(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	v0 = k;
	v7 = lda_u64(a0, v0);
	v8 = lda_u64(a1, v0);
	v9 = sub64(v7, v8);
	v11 = lda_u64(add64(a0, splat64(8u64 as u64)), v0);
	v12 = v11;
	v14 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v16 = sub64(v12, v14);
	v17 = lda_u64(a0, v0);
	v18 = lda_u64(a1, v0);
	v20 = lt64(v17, v18);
	v21 = bic_r(v0, v20);
	v25 = sub64(v16, cat_w(bsl_r(v21, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
	v26 = fla((cx.fp as u64).wrapping_add(1536), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v9, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v25, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	return ;
}

/// `merge_segments`'s chunk of every lane.
pub(super) unsafe fn i6fc003c7b2b34607(cx: Cx) {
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
	iec7e4243c9880e62(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_print`, called.
pub(super) unsafe fn i6fc0ffee85fc7e12(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = id86310ee1ec8f533(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `rows_init`, called.
pub(super) unsafe fn i6fc7dec749d13e88(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v16: i32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v62: u32;
	'b4: {
		v0 = k;
		v16 = 0i32;
		if ((0u32 < a4)) {
			(v22, v23) = (0u32, splat(v16 as u32));
			'l3: loop {
				v24 = v22.wrapping_mul(776u32);
				v25 = add_r(a2, splat(v24 as u32));
				v26 = add_r(v25, splat(0u32 as u32));
				v28 = add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2])));
				v31 = add64(a3, splat64((((v22 as u64)).wrapping_mul(4u64)) as u64));
				v32 = lda_u32(v31, v0);
				{ let i = words2(v26); stj_u32(v0, and_r(v32, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v35 = add_r(v25, splat(4u32 as u32));
				v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
				v38 = lda_u32(v31, v0);
				v40 = ceq_r(v38, splat(65540u32 as u32));
				v41 = and_r(v0, v40);
				v42 = bic_r(v0, v40);
				v45 = bsl_r(v42, splat((0i64 as i32) as u32), bsl_r(v41, splat(((2147483648u32 as i32)) as u32), v23));
				{ let i = words2(v35); stj_u32(v0, v45, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v47 = any(&v0);
				if v47 {
					v62 = v22.wrapping_add(1u32);
					if v47 {
						if ((v62 < a4)) {
							(v22, v23) = (v62, v45);
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v49 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v49); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v53 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v53); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i6fd470aabb4017d9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v70: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v163: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v184: u32;
	let mut v187: u32;
	let mut v191: u32;
	let mut v195: u32;
	let mut v219: R<2>;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v211: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v222: u64;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v231: bool;
	let mut v232: R<2>;
	let mut v235: u32;
	let mut v263: u32;
	let mut v268: u32;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v296: u32;
	let mut v297: R<2>;
	let mut v280: u32;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v288: u32;
	let mut v316: u32;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v344: u32;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v346: u32;
	let mut v350: u32;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v325: bool;
	let mut v375: R<2>;
	let mut v376: u32;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v330: u64;
	let mut v331: u32;
	let mut v386: u32;
	let mut v389: u32;
	let mut v393: u32;
	let mut v397: u32;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v336: u32;
	let mut v367: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v425: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v427: bool;
	let mut v575: R<2>;
	let mut v576: u32;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v559: u32;
	let mut v595: u32;
	let mut v598: u32;
	let mut v602: u32;
	let mut v606: u32;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: bool;
	let mut v430: R<2>;
	let mut v431: u32;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v645: R<2>;
	let mut v646: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v651: u64;
	let mut v653: i64;
	let mut v654: R<4>;
	let mut v656: i32;
	let mut v658: u32;
	let mut v661: i64;
	let mut v662: R<4>;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v624: R<2>;
	let mut v625: R<4>;
	let mut v626: R<4>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v678: bool;
	let mut v445: u32;
	let mut v449: u32;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v680: bool;
	let mut v1077: u64;
	let mut v1079: u32;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: bool;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v1030: u32;
	let mut v1087: u64;
	let mut v464: R<2>;
	let mut v469: u32;
	let mut v683: R<2>;
	let mut v684: u32;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v474: R<2>;
	let mut v696: u32;
	let mut v701: u32;
	let mut v705: u32;
	let mut v706: u32;
	let mut v710: u32;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v477: R<2>;
	let mut v718: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v725: R<2>;
	let mut v730: u32;
	let mut v527: u32;
	let mut v531: u32;
	let mut v532: bool;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v741: R<2>;
	let mut v744: R<2>;
	let mut v733: R<2>;
	let mut v737: R<2>;
	let mut v735: R<2>;
	let mut v546: R<2>;
	let mut v543: bool;
	let mut v544: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v551: u32;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: bool;
	let mut v738: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v549: R<2>;
	let mut v753: u64;
	let mut v754: u32;
	let mut v769: R<2>;
	let mut v770: u32;
	let mut v771: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v772: bool;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v801: bool;
	let mut v774: R<2>;
	let mut v1022: u32;
	let mut v805: R<2>;
	let mut v808: R<2>;
	let mut v775: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v786: R<2>;
	let mut v789: u64;
	let mut v790: u32;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: u32;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v836: R<2>;
	let mut v838: R<2>;
	let mut v844: R<2>;
	let mut v845: bool;
	let mut v821: u32;
	let mut v828: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v825: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v862: R<2>;
	let mut v864: R<2>;
	let mut v870: R<2>;
	let mut v859: bool;
	let mut v832: u32;
	let mut v871: bool;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: u32;
	let mut v978: R<2>;
	let mut v882: u32;
	let mut v883: u32;
	let mut v884: bool;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v966: R<2>;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v1014: R<2>;
	let mut v1016: R<4>;
	let mut v1017: R<2>;
	let mut v898: R<2>;
	let mut v895: bool;
	let mut v896: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v986: R<2>;
	let mut v987: u32;
	let mut v988: u32;
	let mut v989: bool;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v899: R<2>;
	let mut v900: bool;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v912: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v913: bool;
	let mut v1006: u32;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v921: R<2>;
	let mut v923: R<2>;
	let mut v929: R<2>;
	let mut v930: bool;
	let mut v933: R<2>;
	let mut v935: R<2>;
	v28 = k;
	v58 = 0u32;
	v70 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				'b17: {
					v161 = (cx.fp as u64).wrapping_add(26624);
					ia7541537e6d8d2b8(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v163 = (cx.fp as u64).wrapping_add(59904);
					core::ptr::copy((v163 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
					v166 = (((v161.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
					v170 = i06ff92b2f59647ec(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v177 = v169.wrapping_add(504u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					if v158 {
						if ((0u32 < v170)) {
							(v181, v182) = (0u32, splat(v58 as u32));
							'l18: loop {
								'b28: {
									v184 = 1200u32.wrapping_add(16u32.wrapping_mul(v181));
									v187 = (((v169.wrapping_add(((v184 as u64))) as u64)) as *const u32).read_unaligned();
									v191 = (((v169.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v195 = (((v169.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v195 == 0u32)) {
										if ((v191 > 0u32)) {
											v211 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (((v169.wrapping_add(((v211.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v216 = (v215 != 0u32);
											if v216 {
												v231 = ia300525d37735e87(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v211);
												v232 = bsl_r(v157, splat(if v231 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
												v219 = v232;
												break 'b28;
											} else {
												v219 = splat(if v216 { u32::MAX } else { 0 });
												break 'b28;
											}
										} else {
											v219 = splat(if false { u32::MAX } else { 0 });
											break 'b28;
										}
									} else {
										v219 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v222 = v169.wrapping_add(((v184.wrapping_add(8u32) as u64)));
								v223 = v219;
								v224 = and_r(v157, v223);
								v225 = bic_r(v157, v223);
								v227 = bsl_r(v225, splat(0u32 as u32), bsl_r(v224, splat(1u32 as u32), v182));
								v228 = (words2(v227)[first(&v157) & 7] as u32);
								(((v222 as u64)) as *mut u32).write_unaligned(v228);
								if v158 {
									v235 = v181.wrapping_add(1u32);
									if v158 {
										if ((v235 < v170)) {
											(v181, v182) = (v235, v227);
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				'b25: {
					if v158 {
						if ((0u32 < v170)) {
							(v243, v244, v245) = (0u32, splat(v58 as u32), splat(if v70 { u32::MAX } else { 0 }));
							'l29: loop {
								'b45: {
									v247 = 1200u32.wrapping_add(16u32.wrapping_mul(v243));
									v250 = v169.wrapping_add(((v247.wrapping_add(8u32) as u64)));
									v251 = (((v250 as u64)) as *const u32).read_unaligned();
									if ((((v251 & 1u32)) != 0u32)) {
										v263 = (((v169.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
										v268 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *const u32).read_unaligned();
										v272 = (((v169.wrapping_add(((v268.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v273 = bsl_r(v157, splat(v272 as u32), v244);
										v274 = v272;
										v275 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v157, v169, v170, v176, v274, v274);
										v276 = bsl_r(v157, splat(if v275 { u32::MAX } else { 0 }), v245);
										v277 = v275;
										if v277 {
											v280 = (((v250 as u64)) as *const u32).read_unaligned();
											(((v250 as u64)) as *mut u32).write_unaligned(((v280 | 2u32)));
											(v285, v286) = (v273, v276);
											break 'b45;
										} else {
											(v285, v286) = (v273, v276);
											break 'b45;
										}
									} else {
										(v285, v286) = (v244, v245);
										break 'b45;
									}
								}
								if v158 {
									v288 = v243.wrapping_add(1u32);
									if v158 {
										if ((v288 < v170)) {
											(v243, v244, v245) = (v288, v285, v286);
											continue 'l29;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
						} else {
							break 'b25;
						}
					} else {
						break 'b25;
					}
				}
				'b40: {
					if v158 {
						if ((0u32 < v170)) {
							(v296, v297) = (0u32, splat(if v70 { u32::MAX } else { 0 }));
							'l46: loop {
								'b60: {
									v299 = 1200u32.wrapping_add(16u32.wrapping_mul(v296));
									v303 = (((v169.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v304 = (v303 == 0u32);
									if v304 {
										v316 = (((v169.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v157, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v304 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b60;
									} else {
										v321 = splat(if v304 { u32::MAX } else { 0 });
										break 'b60;
									}
								}
								'b75: {
									v322 = bsl_r(v157, v321, v297);
									v323 = (words2(v322)[first(&v157) & 7] != 0);
									if v323 {
										v325 = i372c01bbb4c02327(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v170, v176, v296);
										if v325 {
											v330 = v169.wrapping_add(((v299.wrapping_add(8u32) as u64)));
											v331 = (((v330 as u64)) as *const u32).read_unaligned();
											(((v330 as u64)) as *mut u32).write_unaligned(((v331 | 8u32)));
											break 'b75;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								}
								if v158 {
									v336 = v296.wrapping_add(1u32);
									if v158 {
										if ((v336 < v170)) {
											(v296, v297) = (v336, v322);
											continue 'l46;
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b57: {
					if v158 {
						if ((0u32 < v170)) {
							v344 = 0u32;
							'l61: loop {
								'b76: {
									v346 = 1200u32.wrapping_add(16u32.wrapping_mul(v344));
									v350 = (((v169.wrapping_add(((v346.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((((v350 & 8u32)) != 0u32)) {
										(((v169.wrapping_add(((v346.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b76;
									} else {
										break 'b76;
									}
								}
								if v158 {
									v367 = v344.wrapping_add(1u32);
									if v158 {
										if ((v367 < v170)) {
											v344 = v367;
											continue 'l61;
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
					} else {
						break 'b57;
					}
				}
				'b72: {
					if v158 {
						if ((0u32 < v170)) {
							(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v157, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l77: loop {
								'b92: {
									v386 = 1200u32.wrapping_add(16u32.wrapping_mul(v376));
									v389 = (((base_on(&v375, (v169.wrapping_add(((v386 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v393 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v397 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v397 != 0u32)) {
										(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
										break 'b92;
									} else {
										v425 = any(&v375);
										if v425 {
											v427 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v375, v169, v170, v176, v376);
											if v425 {
												if ((0u32 < v393)) {
													(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v375, 0u32, v377, v378, v379, v380, v381, v382, v383, v384);
													'l119: loop {
														'b132: {
															v445 = (((base_on(&v430, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v389.wrapping_add(v431))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v449 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v449 == 0u32)) {
																v457 = bsl_r(v430, splat(0u32 as u32), v432);
																(v461, v462) = (v457, v433);
																break 'b132;
															} else {
																if ((v449 == 2u32)) {
																	v464 = bsl_r(v430, splat(3u32 as u32), v432);
																	(v461, v462) = (v464, v433);
																	break 'b132;
																} else {
																	'b147: {
																		v469 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		if ((v469 == 4294967295u32)) {
																			v472 = bsl_r(v430, splat(1u32 as u32), v433);
																			v476 = v472;
																			break 'b147;
																		} else {
																			v474 = bsl_r(v430, splat(2u32 as u32), v433);
																			v476 = v474;
																			break 'b147;
																		}
																	}
																	v477 = bsl_r(v430, v476, v432);
																	(v461, v462) = (v477, v476);
																	break 'b132;
																}
															}
														}
														'b146: {
															if v427 {
																v480 = bsl_r(v430, ceq_r(v461, splat(3u32 as u32)), splat(if v427 { u32::MAX } else { 0 }));
																v483 = v480;
																break 'b146;
															} else {
																v483 = splat(if v427 { u32::MAX } else { 0 });
																break 'b146;
															}
														}
														'b157: {
															v484 = v483;
															v485 = and_r(v430, v484);
															v486 = bic_r(v430, v485);
															v487 = bic_r(v486, v156);
															v488 = any(&v487);
															if v488 {
																'b164: {
																	v491 = ceq_r(v461, splat(0u32 as u32));
																	v492 = and_r(v487, v491);
																	v493 = bic_r(v487, v491);
																	v495 = bsl_r(v492, add_r(v434, splat(1u32 as u32)), v434);
																	v497 = ceq_r(v461, splat(1u32 as u32));
																	v498 = and_r(v493, v497);
																	v499 = bic_r(v493, v497);
																	v501 = bsl_r(v498, add_r(v435, splat(1u32 as u32)), v435);
																	v502 = ceq_r(v461, splat(2u32 as u32));
																	v503 = v502;
																	v504 = and_r(v499, v503);
																	v505 = bic_r(v499, v503);
																	v507 = bsl_r(v504, add_r(v436, splat(1u32 as u32)), v436);
																	v509 = bsl_r(v505, add_r(v437, splat(1u32 as u32)), v437);
																	v510 = and_r(v487, v503);
																	v511 = any(&v510);
																	if v511 {
																		'b169: {
																			v527 = (((v169.wrapping_add(((v445.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v531 = (((v169.wrapping_add(((v445.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v532 = (v527 == v531);
																			if v532 {
																				v546 = splat(if v532 { u32::MAX } else { 0 });
																				break 'b169;
																			} else {
																				v543 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v510, v169, v170, v176, v527, v531);
																				v544 = bsl_r(v510, splat(if v543 { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																				v546 = v544;
																				break 'b169;
																			}
																		}
																		v547 = bsl_r(v510, v546, v438);
																		v548 = (words2(v547)[first(&v510) & 7] != 0);
																		v549 = bsl_r(v510, splat(if v548 { u32::MAX } else { 0 }), v502);
																		(v535, v536) = (v549, v547);
																		break 'b164;
																	} else {
																		(v535, v536) = (v502, v438);
																		break 'b164;
																	}
																}
																v537 = v535;
																v538 = and_r(v487, v537);
																v540 = bsl_r(v538, add_r(v439, splat(1u32 as u32)), v439);
																(v514, v515, v516, v517, v518, v519) = (v495, v501, v507, v509, v536, v540);
																break 'b157;
															} else {
																(v514, v515, v516, v517, v518, v519) = (v434, v435, v436, v437, v438, v439);
																break 'b157;
															}
														}
														v520 = bic_r(v430, v156);
														v521 = any(&v520);
														if v521 {
															v551 = v431.wrapping_add(1u32);
															if v521 {
																if ((v551 < v393)) {
																	(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v520, v551, v461, v462, v514, v515, v516, v517, v518, v519);
																	continue 'l119;
																} else {
																	(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																	break 'b92;
																}
															} else {
																(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																break 'b92;
															}
														} else {
															(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
															break 'b92;
														}
													}
												} else {
													(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
													break 'b92;
												}
											} else {
												(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
												break 'b92;
											}
										} else {
											(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
											break 'b92;
										}
									}
								}
								v421 = bic_r(v375, v156);
								v422 = any(&v421);
								if v422 {
									v559 = v376.wrapping_add(1u32);
									if v422 {
										if ((v559 < v170)) {
											(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v421, v559, v413, v414, v415, v416, v417, v418, v419, v420);
											continue 'l77;
										} else {
											(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
											break 'b72;
										}
									} else {
										(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
										break 'b72;
									}
								} else {
									(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
									break 'b72;
								}
							}
						} else {
							(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b72;
						}
					} else {
						(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b72;
					}
				}
				v405 = bic_r(v157, v156);
				v406 = any(&v405);
				if v406 {
					'b97: {
						v568 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v400));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v401));
						v572 = add_r(v570, mul_r(splat(4u32 as u32), v402));
						if v406 {
							if ((0u32 < v170)) {
								(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v405, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32), v403, splat(0u32 as u32), splat(0u32 as u32));
								'l106: loop {
									'b120: {
										v595 = 1200u32.wrapping_add(16u32.wrapping_mul(v576));
										v598 = (((base_on(&v575, (v169.wrapping_add(((v595 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v602 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v606 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v606 != 0u32)) {
											v645 = bsl_r(v575, add_r(v577, splat(1u32 as u32)), v577);
											v646 = (cx.fp as u64).wrapping_add(45568);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v648 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											v649 = (cx.fp as u64).wrapping_add(51968);
											i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v648);
											v651 = (cx.fp as u64).wrapping_add(64000);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v653 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 0u32);
											v654 = bsl_w(v575, splat64(v653 as u64), v578);
											v656 = (words2((lo::<2, 4>(v654)))[first(&v575) & 7] as i32);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v658 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v658);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v661 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 1u32);
											v662 = bsl_w(v575, splat64(v661 as u64), v579);
											v664 = (words2((lo::<2, 4>(v662)))[first(&v575) & 7] as u32);
											v665 = ceq_r(v580, splat(0u32 as u32));
											v667 = orr_r(v665, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v656 as u32).0[r]), vreinterpretq_s32_u32(v581.0[r])))));
											v668 = ceq_r(splat(v656 as u32), v581);
											v672 = orr_r(v667, and_r(v668, clt_r(splat(v664 as u32), v582)));
											v673 = and_r(v575, v672);
											v674 = bsl_r(v673, splat(v656 as u32), v581);
											v675 = bsl_r(v673, splat(v664 as u32), v582);
											v676 = bsl_r(v673, splat(v606 as u32), v580);
											(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v645, v654, v662, v676, v674, v675, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
											break 'b120;
										} else {
											v678 = any(&v575);
											if v678 {
												v680 = i86776bff44285cd2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v575, v169, v170, v176, v576);
												if v678 {
													if ((0u32 < v602)) {
														(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v575, 0u32, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														'l145: loop {
															'b152: {
																v696 = v598.wrapping_add(v684);
																v701 = (((base_on(&v683, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v696)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v705 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v706 = v701.wrapping_add(48u32);
																v710 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((v710 == 0u32)) {
																	v718 = bsl_r(v683, splat(0u32 as u32), v685);
																	(v722, v723) = (v718, v686);
																	break 'b152;
																} else {
																	if ((v710 == 2u32)) {
																		v725 = bsl_r(v683, splat(3u32 as u32), v685);
																		(v722, v723) = (v725, v686);
																		break 'b152;
																	} else {
																		'b168: {
																			v730 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			if ((v730 == 4294967295u32)) {
																				v733 = bsl_r(v683, splat(1u32 as u32), v686);
																				v737 = v733;
																				break 'b168;
																			} else {
																				v735 = bsl_r(v683, splat(2u32 as u32), v686);
																				v737 = v735;
																				break 'b168;
																			}
																		}
																		v738 = bsl_r(v683, v737, v685);
																		(v722, v723) = (v738, v737);
																		break 'b152;
																	}
																}
															}
															'b167: {
																if v680 {
																	v741 = bsl_r(v683, ceq_r(v722, splat(3u32 as u32)), splat(if v680 { u32::MAX } else { 0 }));
																	v744 = v741;
																	break 'b167;
																} else {
																	v744 = splat(if v680 { u32::MAX } else { 0 });
																	break 'b167;
																}
															}
															'b177: {
																v745 = v744;
																v746 = and_r(v683, v745);
																v747 = bic_r(v683, v746);
																v748 = bic_r(v747, v156);
																v749 = any(&v748);
																if v749 {
																	v753 = v169.wrapping_add(((v701.wrapping_add(8u32) as u64)));
																	v754 = (((v753 as u64)) as *const u32).read_unaligned();
																	(v769, v770, v771) = (v748, 0u32, splat(4294967295u32 as u32));
																	'l176: loop {
																		'b184: {
																			v772 = any(&v769);
																			if v772 {
																				'b187: {
																					v801 = (v770 < 8u32);
																					if v801 {
																						v805 = bsl_r(v769, ceq_r(v771, splat(4294967295u32 as u32)), splat(if v801 { u32::MAX } else { 0 }));
																						v808 = v805;
																						break 'b187;
																					} else {
																						v808 = splat(if v801 { u32::MAX } else { 0 });
																						break 'b187;
																					}
																				}
																				v809 = v808;
																				v810 = and_r(v769, v809);
																				v811 = any(&v810);
																				if v811 {
																					'b201: {
																						if ((v754 != 0u32)) {
																							v821 = (((v169.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v770))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v821 == v754)) {
																								v825 = bsl_r(v810, splat(v770 as u32), v771);
																								v828 = v825;
																								break 'b201;
																							} else {
																								v828 = v771;
																								break 'b201;
																							}
																						} else {
																							v828 = v771;
																							break 'b201;
																						}
																					}
																					v829 = bic_r(v810, v156);
																					v830 = any(&v829);
																					if v830 {
																						v832 = v770.wrapping_add(1u32);
																						(v769, v770, v771) = (v829, v832, v828);
																						continue 'l176;
																					} else {
																						v774 = v828;
																						break 'b184;
																					}
																				} else {
																					v774 = v771;
																					break 'b184;
																				}
																			} else {
																				v774 = v771;
																				break 'b184;
																			}
																		}
																		'b194: {
																			v775 = bic_r(v748, v156);
																			if any(&v775) { (((v169.wrapping_add(((v701.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v774)[last(&v775)] as u32)); }
																			v780 = ceq_r(v774, splat(4294967295u32 as u32));
																			v781 = ceq_r(v722, splat(0u32 as u32));
																			v783 = and_r(v780, v781);
																			v784 = and_r(v775, v783);
																			v786 = bsl_r(v784, add_r(v687, splat(1u32 as u32)), v687);
																			v789 = v169.wrapping_add(((v701.wrapping_add(28u32) as u64)));
																			v790 = (((base_on(&v775, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v792 = cgt_r(splat(v790 as u32), v688);
																			v793 = and_r(v775, v792);
																			v794 = (((base_on(&v793, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v795 = bsl_r(v793, splat(v794 as u32), v688);
																			v796 = v781;
																			v797 = and_r(v775, v796);
																			v798 = bic_r(v775, v796);
																			v799 = any(&v797);
																			if v799 {
																				v836 = bsl_r(v797, add_r(v689, splat(1u32 as u32)), v689);
																				v838 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v689));
																				{ let i = words2(v838); stj_u32(v797, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v844 = v836;
																				break 'b194;
																			} else {
																				v844 = v689;
																				break 'b194;
																			}
																		}
																		'b204: {
																			v845 = any(&v798);
																			if v845 {
																				'b207: {
																					v848 = ceq_r(v722, splat(1u32 as u32));
																					v849 = and_r(v798, v848);
																					v850 = bic_r(v798, v848);
																					v851 = any(&v849);
																					if v851 {
																						v862 = bsl_r(v849, add_r(v690, splat(1u32 as u32)), v690);
																						v864 = add_r(v568, mul_r(splat(4u32 as u32), v690));
																						{ let i = words2(v864); stj_u32(v849, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v870 = v862;
																						break 'b207;
																					} else {
																						v870 = v690;
																						break 'b207;
																					}
																				}
																				v871 = any(&v850);
																				if v871 {
																					'b222: {
																						v873 = ceq_r(v722, splat(2u32 as u32));
																						v874 = v873;
																						v875 = and_r(v850, v874);
																						v876 = any(&v875);
																						if v876 {
																							'b225: {
																								v882 = (((v169.wrapping_add(((v706.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																								v883 = (((v753 as u64)) as *const u32).read_unaligned();
																								v884 = (v882 == v883);
																								if v884 {
																									v898 = splat(if v884 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v895 = i6a927ada613c5842(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v875, v169, v170, v176, v882, v883);
																									v896 = bsl_r(v875, splat(if v895 { u32::MAX } else { 0 }), splat(if v884 { u32::MAX } else { 0 }));
																									v898 = v896;
																									break 'b225;
																								}
																							}
																							v899 = bsl_r(v875, v898, v691);
																							v900 = (words2(v899)[first(&v875) & 7] != 0);
																							v901 = bsl_r(v875, splat(if v900 { u32::MAX } else { 0 }), v873);
																							(v887, v888) = (v901, v899);
																							break 'b222;
																						} else {
																							(v887, v888) = (v873, v691);
																							break 'b222;
																						}
																					}
																					'b229: {
																						v889 = v887;
																						v890 = and_r(v850, v889);
																						v891 = bic_r(v850, v889);
																						v892 = any(&v890);
																						if v892 {
																							v904 = bsl_r(v890, add_r(v692, splat(1u32 as u32)), v692);
																							v906 = add_r(v570, mul_r(splat(4u32 as u32), v692));
																							{ let i = words2(v906); stj_u32(v890, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v912 = v904;
																							break 'b229;
																						} else {
																							v912 = v692;
																							break 'b229;
																						}
																					}
																					v913 = any(&v891);
																					if v913 {
																						'b240: {
																							v915 = and_r(v891, v874);
																							v916 = bic_r(v891, v874);
																							v917 = any(&v915);
																							if v917 {
																								v921 = bsl_r(v915, add_r(v693, splat(1u32 as u32)), v693);
																								v923 = add_r(v570, mul_r(splat(4u32 as u32), v693));
																								{ let i = words2(v923); stj_u32(v915, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v929 = v921;
																								break 'b240;
																							} else {
																								v929 = v693;
																								break 'b240;
																							}
																						}
																						v930 = any(&v916);
																						if v930 {
																							v933 = bsl_r(v916, add_r(v694, splat(1u32 as u32)), v694);
																							v935 = add_r(v572, mul_r(splat(4u32 as u32), v694));
																							{ let i = words2(v935); stj_u32(v916, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v933);
																							break 'b204;
																						} else {
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v694);
																							break 'b204;
																						}
																					} else {
																						(v854, v855, v856, v857, v858) = (v870, v888, v912, v693, v694);
																						break 'b204;
																					}
																				} else {
																					(v854, v855, v856, v857, v858) = (v870, v691, v692, v693, v694);
																					break 'b204;
																				}
																			} else {
																				(v854, v855, v856, v857, v858) = (v690, v691, v692, v693, v694);
																				break 'b204;
																			}
																		}
																		'b214: {
																			v859 = any(&v775);
																			if v859 {
																				if ((0u32 < v705)) {
																					(v941, v942, v943, v944) = (v775, splat(v706 as u32), v695, 0u32);
																					'l217: loop {
																						'b228: {
																							v947 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v942), 1);
																							v948 = add_r(v942, splat(4u32 as u32));
																							v951 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v948), 1);
																							v952 = add_r(v942, splat(8u32 as u32));
																							v955 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v952), 1);
																							v956 = add_r(v942, splat(12u32 as u32));
																							v959 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v956), 1);
																							v960 = add_r(v942, splat(28u32 as u32));
																							v963 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v960), 1);
																							v964 = cne_r(v947, splat(5u32 as u32));
																							v966 = and_r(v964, cne_r(v947, splat(7u32 as u32)));
																							v969 = and_r(v966, ceq_r(and_r(v959, splat(255u32 as u32)), splat(255u32 as u32)));
																							v971 = and_r(v969, cne_r(v963, splat(0u32 as u32)));
																							v972 = v971;
																							v973 = and_r(v941, v972);
																							v974 = any(&v973);
																							if v974 {
																								v986 = orr_r(v955, R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																								v987 = (words2(v951)[first(&v973) & 7] as u32);
																								v988 = (words2(v986)[first(&v973) & 7] as u32);
																								v989 = if6a999c265662f2d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v973, v169, v172, v174, v987, v988);
																								v990 = bsl_r(v973, splat(if v989 { u32::MAX } else { 0 }), v971);
																								v993 = v990;
																								break 'b228;
																							} else {
																								v993 = v971;
																								break 'b228;
																							}
																						}
																						v994 = v993;
																						v995 = and_r(v941, v994);
																						v997 = bsl_r(v995, add_r(v943, splat(1u32 as u32)), v943);
																						v1002 = bsl_r(v941, add_r(v942, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v955)))), v942);
																						v1003 = bic_r(v941, v156);
																						v1004 = any(&v1003);
																						if v1004 {
																							v1006 = v944.wrapping_add(1u32);
																							if v1004 {
																								if ((v1006 < v705)) {
																									(v941, v942, v943, v944) = (v1003, v1002, v997, v1006);
																									continue 'l217;
																								} else {
																									(v976, v977) = (v1002, v997);
																									break 'b214;
																								}
																							} else {
																								(v976, v977) = (v1002, v997);
																								break 'b214;
																							}
																						} else {
																							(v976, v977) = (v1002, v997);
																							break 'b214;
																						}
																					}
																				} else {
																					(v976, v977) = (splat(v706 as u32), v695);
																					break 'b214;
																				}
																			} else {
																				(v976, v977) = (splat(v706 as u32), v695);
																				break 'b214;
																			}
																		}
																		v978 = bic_r(v775, v156);
																		if v680 {
																			v1014 = add_r(v976, splat(12u32 as u32));
																			v1016 = add64(splat64(v169 as u64), cat_w(v1014, R([vdupq_n_u32(0); 2])));
																			v1017 = ld_u32(base_on(&v978, 0u64.wrapping_add((v169 as u64))), ix_on(v978, v1014), 1);
																			{ let i = words2(v1014); stj_u32(v978, orr_r(v1017, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		} else {
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		}
																	}
																} else {
																	(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v687, v688, v689, v690, v691, v692, v693, v694, v695);
																	break 'b177;
																}
															}
															v766 = bic_r(v683, v156);
															v767 = any(&v766);
															if v767 {
																v1022 = v684.wrapping_add(1u32);
																if v767 {
																	if ((v1022 < v602)) {
																		(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v766, v1022, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		continue 'l145;
																	} else {
																		(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		break 'b120;
																	}
																} else {
																	(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																	break 'b120;
																}
															} else {
																(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																break 'b120;
															}
														}
													} else {
														(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														break 'b120;
													}
												} else {
													(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
													break 'b120;
												}
											} else {
												(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
												break 'b120;
											}
										}
									}
									v641 = bic_r(v575, v156);
									v642 = any(&v641);
									if v642 {
										v1030 = v576.wrapping_add(1u32);
										if v642 {
											if ((v1030 < v170)) {
												(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v641, v1030, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640);
												continue 'l106;
											} else {
												(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
												break 'b97;
											}
										} else {
											(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
											break 'b97;
										}
									} else {
										(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
										break 'b97;
									}
								}
							} else {
								(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b97;
							}
						} else {
							(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b97;
						}
					}
					v616 = bic_r(v405, v156);
					v617 = any(&v616);
					if v617 {
						'b123: {
							(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v609)[last(&v616)] as u32));
							(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v616)] as u32));
							(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v611)[last(&v616)] as u32));
							(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v400)[last(&v616)] as u32));
							(((v177 as u64)) as *mut u32).write_unaligned(v178);
							(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v401)[last(&v616)] as u32));
							(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v568)[last(&v616)] as u32));
							(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v402)[last(&v616)] as u32));
							(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v570)[last(&v616)] as u32));
							(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v404)[last(&v616)] as u32));
							(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v616)] as u32));
							(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v612)[last(&v616)] as u32));
							(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v403)[last(&v616)] as u32));
							v1064 = cne_r(v613, splat(0u32 as u32));
							v1065 = and_r(v616, v1064);
							v1066 = any(&v1065);
							if v1066 {
								(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v613)[last(&v1065)] as u32));
								(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v614)[last(&v1065)] as i32));
								(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v615)[last(&v1065)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1077 = v119.wrapping_add(408u64);
						v1079 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
						(((v1077 as u64)) as *mut u32).write_unaligned(v1079.wrapping_sub(320u32));
						v1083 = cne_r(v610, splat(0u32 as u32));
						v1084 = and_r(v616, v1083);
						v1085 = any(&v1084);
						if v1085 {
							v1087 = v119.wrapping_add(360u64);
							(((v1087 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v613))[last(&v1084)] as u32));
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
		} else {
			return ;
		}
	}
}

