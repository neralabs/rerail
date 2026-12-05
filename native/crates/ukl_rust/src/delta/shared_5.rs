//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_hash_items_inner`, called.
pub(super) unsafe fn i0bd358ad047877b0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i4708ef3adaf0928f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn i0bd3d816e72145fc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v49: R<4>;
	let mut v56: bool;
	let mut v51: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v58: R<4>;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v81: R<2>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a1)[first(&v2) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b7: {
				v26 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v30 = lda_u32(add64(a1, cat_w(add_r(v26, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v31 = add_r(v26, splat(8u32 as u32));
				v35 = lda_u8(add64(a1, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v37 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v35);
				v39 = cgt_r(v30, splat(1u32 as u32));
				v40 = and_r(v2, v39);
				v41 = any(&v40);
				if v41 {
					(v53, v54, v55) = (v40, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l6: loop {
						'b12: {
							v56 = any(&v53);
							if v56 {
								v64 = clt_r(v54, v30);
								v65 = and_r(v53, v64);
								v66 = any(&v65);
								if v66 {
									v72 = lda_u8(add64(a1, cat_w(add_r(v31, v54), R([vdupq_n_u32(0); 2]))), v65);
									v74 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, a0, a3, v72);
									v76 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v65, 0u64, 0u32, v55, v74);
									v77 = bsl_w(v65, v76, v55);
									if v66 {
										v81 = bsl_r(v65, add_r(v54, splat(1u32 as u32)), v54);
										(v53, v54, v55) = (v65, v81, v77);
										continue 'l6;
									} else {
										v58 = v77;
										break 'b12;
									}
								} else {
									v58 = v55;
									break 'b12;
								}
							} else {
								v58 = v55;
								break 'b12;
							}
						}
						v59 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, 0u64, 0u32, v58, 24301u64);
						v61 = bsl_w(v40, v59, v37);
						v49 = v61;
						break 'b7;
					}
				} else {
					v49 = v37;
					break 'b7;
				}
			}
			v51 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v49);
			v45 = v51;
			break 'b5;
		} else {
			v43 = i8ff25d4acd8eb3ad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v14, v18, a2, a3);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `merge_passes_inner`, called.
pub(super) unsafe fn i0c2a517894ecdf5c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v128 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v130 = fla((cx.fp as u64).wrapping_add(33812), 64);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(33812)) as *const u8, iota(0), 64);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v133 = (((cx.fp as u64).wrapping_add(33808).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i5d3b17d5e831f20d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v126, 12u32, v127, v133, v131, v132, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_ranks_inner`, called.
pub(super) unsafe fn i0c2e2d764cf3c230(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<4>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(115200);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v111 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v65, v68, false);
				v113 = fla((cx.fp as u64).wrapping_add(118272), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(118272), &v98, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v98, 216);
				v116 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v122 = fla((cx.fp as u64).wrapping_add(35840), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(101376), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(101376), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v131 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(98304), 64);
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, splat64(v132 as u64), v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(124416), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(124416), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v98, 104);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(20u64 as u64)), v98);
				v147 = clt_r(v79, v145);
				v148 = and_r(v98, v147);
				v149 = any(&v148);
				if v149 {
					i9dbdbd6569b3caa8(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v148, v110, v116, v129, splat64(v128 as u64), v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v98, 64);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v158 = lda_u32(add64(v156, splat64(0u64 as u64)), v98);
				v160 = clt_r(v79, v158);
				v161 = and_r(v98, v160);
				v162 = any(&v161);
				if v162 {
					v164 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v165 = fla((cx.fp as u64).wrapping_add(33808), 64);
					v166 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v161, 64);
					v168 = fla((cx.fp as u64).wrapping_add(100352), 16);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v161, v169, |j| (((cx.fp as u64).wrapping_add(100352)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(100360), 16);
					v172 = fla((cx.fp as u64).wrapping_add(98328), 64);
					v173 = ld_u32(((cx.fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v161, v173, |j| (((cx.fp as u64).wrapping_add(100360)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v175 = fla((cx.fp as u64).wrapping_add(100364), 16);
					v176 = fla((cx.fp as u64).wrapping_add(98348), 64);
					v177 = ld_u32(((cx.fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v161, v177, |j| (((cx.fp as u64).wrapping_add(100364)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v179 = fla((cx.fp as u64).wrapping_add(100864), 16);
					cpyb((cx.fp as u64).wrapping_add(100864), (cx.fp as u64).wrapping_add(100352), &v161, 16);
					v181 = fla((cx.fp as u64).wrapping_add(44800), 16);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(100864), &v161, 16);
					cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v161, 64);
					v184 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v186 = lda_u32(add64(v184, splat64(0u64 as u64)), v161);
					v187 = ib3b80482d5a75a84(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v161, v181, v186, v79);
					sta_u32(add64(v164, cat_w(add_r(v166, mul_r(splat(4u32 as u32), v187)), R([vdupq_n_u32(0); 2]))), v161, v79);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v195 = fla((cx.fp as u64).wrapping_add(45312), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v110);
			v197 = fla((cx.fp as u64).wrapping_add(114176), 216);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(114176), &v98, 216);
			v199 = ld_u32(((cx.fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
			v200 = fla((cx.fp as u64).wrapping_add(52224), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(52224), (cx.fp as u64).wrapping_add(114176), &v98, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v205 = add_r(v199, v204);
			cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v98, 64);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v207, splat64(4u64 as u64)), v98);
			v212 = clt_r(v79, mul_r(v205, v209));
			v213 = and_r(v98, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(38144)) as *const u8, iota(0), 104);
				v217 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v219 = fla((cx.fp as u64).wrapping_add(68352), 480);
				ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v110, splat64(v128 as u64));
				v221 = fla((cx.fp as u64).wrapping_add(135680), 480);
				cpyb((cx.fp as u64).wrapping_add(68352), (cx.fp as u64).wrapping_add(135680), &v213, 480);
				v223 = fla((cx.fp as u64).wrapping_add(59136), 288);
				ib8b5440f4f0ec24d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v129, v219, splat64(v128 as u64));
				v225 = fla((cx.fp as u64).wrapping_add(126464), 288);
				cpyb((cx.fp as u64).wrapping_add(59136), (cx.fp as u64).wrapping_add(126464), &v213, 288);
				v227 = fla((cx.fp as u64).wrapping_add(83712), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(83712), (cx.fp as u64).wrapping_add(114176), &v213, 216);
				v230 = ld_u32(((cx.fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
				v231 = fla((cx.fp as u64).wrapping_add(90624), 216);
				i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(90624), (cx.fp as u64).wrapping_add(114176), &v213, 216);
				v235 = ld_u32(((cx.fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v236 = add_r(v230, v235);
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v213, 64);
				v238 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v240 = lda_u32(add64(v238, splat64(4u64 as u64)), v213);
				v242 = i244b0dd0d7f57b17(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v223, mul_r(v236, v240), v79);
				sta_u32(add64(v216, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 2]))), v213, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rr_child`, called.
pub(super) unsafe fn i0c388f679918c94b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(8u64 as u64));
			v18 = lda_u64(v17, v0);
			v19 = add64(a0, splat64(32u64 as u64));
			v20 = lda_u64(v17, v0);
			v21 = i563dfa148b9776ac(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v18, v19, v20, a1);
			(v27, v28, v29, v30) = (v0, v21, splat(v10 as u32), v4);
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = cne_r(v28, splat(4294967295u32 as u32));
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							v44 = ic75b03427a55b49a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v40, a0, v28);
							v49 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v44, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
							v50 = and_r(v40, v49);
							v51 = bsl_r(v50, v28, v29);
							v52 = orr_r(v30, v50);
							v53 = bic_r(v40, v52);
							v54 = any(&v53);
							if v54 {
								v57 = i8f2a2fc334bced69(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v53, a0, a1, v28);
								v58 = bsl_r(v53, v57, v28);
								(v27, v28, v29, v30) = (v53, v58, v51, v52);
								continue 'l3;
							} else {
								(v33, v34) = (v52, v51);
								break 'b9;
							}
						} else {
							(v33, v34) = (v30, v29);
							break 'b9;
						}
					} else {
						(v33, v34) = (v30, v29);
						break 'b9;
					}
				}
				v35 = bic_r(v0, v33);
				v36 = bsl_r(v35, splat(4294967295u32 as u32), v34);
				v25 = v36;
				break 'b4;
			}
		} else {
			v23 = ife03e86e3795b034(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `runs_index`, called.
pub(super) unsafe fn i0c409ba07c1bdbd5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: i32) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<2>;
	let mut v164: u32;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v301: R<4>;
	let mut v302: u64;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v231: R<2>;
	let mut v237: R<2>;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v257: u64;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = i948aacc1f5080aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = i0a3c009a254365c0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v144 = and_r((lo::<2, 4>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words2(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
										} else {
											break 'b14;
										}
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			}
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), a1, splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<2, 4>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<2, 4>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<2, 4>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words2(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words2(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words2(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words2(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 8]; let xs = words2(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<2, 4>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words2(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `state_count`, called.
pub(super) unsafe fn i0c5d803c06c222a8(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v17: R<2>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	(v11, v12, v13, v14) = (v1, a1, splat(if v9 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v15 = any(&v11);
			if v15 {
				v21 = cne_r(v12, splat(4294967295u32 as u32));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v26 = fla((cx.fp as u64).wrapping_add(6912), 80);
						v27 = fla((cx.fp as u64).wrapping_add(9472), 80);
						v28 = (l64(a0)[first(&v22) & 7] as u64);
						v30 = eq64(a0, splat64(v28 as u64));
						v31 = bic_r(v22, v30);
						v32 = any(&v31);
						if v32 {
							i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, v12);
							v36 = fla((cx.fp as u64).wrapping_add(22016), 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v22, 80);
							break 'b9;
						} else {
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, v28, v12);
							v40 = fla((cx.fp as u64).wrapping_add(22016), 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v22, 80);
							break 'b9;
						}
					}
					'b14: {
						cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v22, 80);
						v44 = fla((cx.fp as u64).wrapping_add(6976), 80);
						v45 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v47 = ceq_r(v45, R([vdupq_n_u32(0); 2]));
						v48 = and_r(v22, v47);
						v49 = any(&v48);
						if v49 {
							'b15: {
								v51 = fla((cx.fp as u64).wrapping_add(12032), 4);
								v52 = fla((cx.fp as u64).wrapping_add(12288), 4);
								v53 = ibf72a95408b5f5cc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v48, v26, a2, v51, v52);
								v54 = v53;
								v55 = and_r(v48, v54);
								v56 = any(&v55);
								if v56 {
									v66 = ld_u64(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 80);
									v67 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12032)) as *const u32).add(4 * r))));
									v68 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
									v69 = i50f4781fa18c97bb(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v55, v66, v67, v68, a3, a4);
									v70 = bsl_r(v55, v69, v53);
									v73 = v70;
									break 'b15;
								} else {
									v73 = v53;
									break 'b15;
								}
							}
							v74 = bsl_r(v48, v73, v13);
							v75 = orr_r(v14, v48);
							(v59, v60) = (v75, v74);
							break 'b14;
						} else {
							(v59, v60) = (v14, v13);
							break 'b14;
						}
					}
					v61 = bic_r(v22, v59);
					v62 = fla((cx.fp as u64).wrapping_add(6964), 80);
					v63 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
					v64 = bsl_r(v61, v63, v12);
					(v11, v12, v13, v14) = (v61, v64, v60, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = bic_r(v1, v14);
		return bsl_r(v17, splat(if false { u32::MAX } else { 0 }), v13);
	}
}

/// `po_kind`, called.
pub(super) unsafe fn i0c6c6e7bd85851dc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i014b470b1059aee2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v9, v14);
	v16 = fla((cx.fp as u64).wrapping_add(16128), 80);
	ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v15);
	v18 = fla((cx.fp as u64).wrapping_add(28160), 80);
	cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
	v20 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v16, v14, splat(4u32 as u32));
	return v20;
}

/// `clif_f16_parent_step`, called.
pub(super) unsafe fn i0cc149f8df57ada1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	'b5: {
		v4 = k;
		v12 = (l64(a0)[first(&v4) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = (l64(a1)[first(&v4) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v4) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = ceq_r(a3, splat(0u32 as u32));
			v30 = and_r(v4, v29);
			v31 = (4294967295u32 as u64);
			v32 = bic_r(v4, v30);
			v33 = any(&v32);
			if v33 {
				v39 = sub_r(a3, splat(1u32 as u32));
				v40 = ide4dee068a7172dd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v32, a0, a1, a2, 0u32, v39);
				v43 = eq64(and_r(v40, splat64(1u64 as u64)), splat64(0u64 as u64));
				v44 = and_r(v32, v43);
				v46 = bsl_w(v44, cat_w(v39, R([vdupq_n_u32(0); 2])), splat64(v31 as u64));
				v47 = orr_r(v30, v44);
				v48 = bic_r(v32, v47);
				v49 = any(&v48);
				if v49 {
					v53 = lo::<2, 4>(shr64(v40, (2u64 as u32) % 64));
					v56 = cge_r(sub_r(v53, splat(1u32 as u32)), a3);
					v57 = and_r(v48, v56);
					v58 = bsl_w(v57, splat64(v31 as u64), v46);
					v59 = orr_r(v47, v57);
					v60 = bic_r(v48, v59);
					v61 = any(&v60);
					if v61 {
						v64 = sub_r(a3, v53);
						v67 = ne64(and_r(v40, splat64(2u64 as u64)), splat64(0u64 as u64));
						v68 = and_r(v60, v67);
						v69 = cat_w(v64, R([vdupq_n_u32(0); 2]));
						v70 = bsl_w(v68, v69, v58);
						v71 = orr_r(v59, v68);
						v72 = bic_r(v60, v71);
						v74 = ceq_r(v64, splat(0u32 as u32));
						v75 = and_r(v72, v74);
						v76 = bsl_w(v75, splat64(v31 as u64), v70);
						v77 = orr_r(v71, v75);
						v78 = bic_r(v72, v77);
						v81 = bsl_w(v78, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v69), v76);
						v37 = v81;
						break 'b5;
					} else {
						v37 = v58;
						break 'b5;
					}
				} else {
					v37 = v46;
					break 'b5;
				}
			} else {
				v37 = splat64(v31 as u64);
				break 'b5;
			}
		} else {
			v35 = i72b9c811732ede0a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12, v16, v21, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `item_digest`, called.
pub(super) unsafe fn i0ccc2f4c861a3305(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v16: u32;
	let mut v22: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v27: u32;
	'b4: {
		v2 = k;
		v10 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v17 = i4704ce96438e6424(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, a1, v16);
				v19 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v15, v17);
				v20 = any(&v2);
				if v20 {
					v27 = v16.wrapping_add(1u32);
					if v20 {
						if ((v27 < v12)) {
							(v15, v16) = (v19, v27);
							continue 'l3;
						} else {
							v22 = v19;
							break 'b4;
						}
					} else {
						v22 = v19;
						break 'b4;
					}
				} else {
					v22 = v19;
					break 'b4;
				}
			}
		} else {
			v22 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v23 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, 0u64, 0u32, v22, 24301u64);
	return v23;
}

/// `scan_marked`, called.
pub(super) unsafe fn i0d7c037d2865e04b(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `delta_set_grid`, called.
pub(super) unsafe fn i0dbac3a01379c123(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `replace_rows_clear_inner`, called.
pub(super) unsafe fn i0dd91b156a77710c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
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
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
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
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_subset`, called.
pub(super) unsafe fn i0df300af06ea92b1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23) = (v2, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v27 = clt_r(v22, a2);
					v28 = and_r(v21, v27);
					v29 = any(&v28);
					if v29 {
						v36 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), v22), R([vdupq_n_u32(0); 2]))), v28);
						v41 = ne64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v42 = and_r(v28, v41);
						v45 = bsl_r(v42, orr_r(v23, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), v23);
						if v29 {
							v49 = bsl_r(v28, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v28, v49, v45);
							continue 'l3;
						} else {
							v19 = v45;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i47c8f41032c3c4e3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `same_key`, called.
pub(super) unsafe fn i0e4ea4253d9df283(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(v16, a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<2, 4>(shrv64(a1, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
					v37 = i242ca82ede4ae91b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a3, v36);
					v38 = i242ca82ede4ae91b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v49 = bsl_r(v44, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v44, v49, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `ukl_blocks`, called.
pub(super) unsafe fn i0ea07549cc44b5a5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64).wrapping_add(5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64).wrapping_add(5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64).wrapping_add(5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64).wrapping_add(5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64).wrapping_add(5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64).wrapping_add(5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64).wrapping_add(5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64).wrapping_add(5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64).wrapping_add(5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64).wrapping_add(5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64).wrapping_add(5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64).wrapping_add(5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64).wrapping_add(5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64).wrapping_add(5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64).wrapping_add(5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64).wrapping_add(5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64).wrapping_add(5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64).wrapping_add(5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64).wrapping_add(5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64).wrapping_add(5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64).wrapping_add(5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64).wrapping_add(10752);
	core::ptr::copy((v22 as u64) as *const u8, (v64 as u64) as *mut u8, 168);
	return ;
}

/// `one_chunk`, called.
pub(super) unsafe fn i0eef6a9b760dde19(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `rel_create`, called.
pub(super) unsafe fn i0ef3d0e4d3b5872e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v50: R<4>;
	let mut v51: bool;
	let mut v64: u32;
	let mut v71: u32;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v88: R<2>;
	let mut v92: R<2>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = (cx.fp as u64).wrapping_add(2304);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			'l3: loop {
				'b9: {
					if v31 {
						v53 = (((v33 as u64)) as *const u32).read_unaligned();
						if ((v53 < v25)) {
							v57 = (((v33 as u64)) as *const u32).read_unaligned();
							v58 = add_r(v26, splat(v57 as u32));
							{ let i = words2(v58); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								continue 'l3;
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
				'b14: {
					v40 = add_r(v26, splat(0u32 as u32));
					{ let i = words2(v40); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v44 = add_r(v26, splat(208u32 as u32));
					{ let i = words2(v44); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v50 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
					v51 = (a5 == 4294967295u32);
					if v51 {
						v71 = 0u32;
						break 'b14;
					} else {
						v71 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words2(v26); stj_u16(v30, splat(((v71 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v74 = add_r(v26, splat(32u32 as u32));
					v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
					if v51 {
						v80 = 0u32;
						break 'b17;
					} else {
						v80 = 1u32;
						break 'b17;
					}
				}
				{ let i = words2(v74); stj_u32(v30, splat(v80 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v82 = add_r(v26, splat(40u32 as u32));
				v83 = add_r(v26, splat(256u32 as u32));
				v84 = i0eef6a9b760dde19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i5ca2c321ebeda21d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v82, v83, a3, a4, v84);
				core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
				(((v33 as u64)) as *mut u32).write_unaligned(4u32);
				v88 = add_r(v26, splat(72u32 as u32));
				i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v92 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v92;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `po_line`, called.
pub(super) unsafe fn i0ef65cdbe869b8b8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v32: u32;
	let mut v42: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v151: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v164: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v278: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v280: R<2>;
	let mut v196: u32;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v197: bool;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v325: R<2>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v32 = 0u32;
		v42 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(v42 as u32), mul_r(splat(4u32 as u32), a5));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v44), 1);
		v49 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a5));
		v50 = add_r(v47, splat(16u32 as u32));
		v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v50), 1);
		v54 = add_r(v47, splat(20u32 as u32));
		v57 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v54), 1);
		v58 = add_r(v47, splat(36u32 as u32));
		v61 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v58), 1);
		v62 = add_r(v47, splat(40u32 as u32));
		v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v8, v62), 1);
		v66 = add_r(v49, splat(416u32 as u32));
		v68 = add64(splat64(a2 as u64), cat_w(v66, R([vdupq_n_u32(0); 2])));
		v69 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v8, v66), 1);
		{ let i = words2(v66); stj_u32(v8, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = ceq_r(v57, splat(0u32 as u32));
		v72 = v71;
		v73 = bic_r(v8, v72);
		v76 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v61)), splat(12u32 as u32));
		v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
		v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
		v83 = and_r(v8, v82);
		v84 = any(&v83);
		if v84 {
			v86 = add_r(v49, splat(16u32 as u32));
			{ let i = words2(v86); stj_u32(v83, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v92 = v83;
			break 'b3;
		} else {
			v92 = v25;
			break 'b3;
		}
	}
	v93 = bic_r(v8, v92);
	v94 = any(&v93);
	if v94 {
		'b8: {
			v96 = fla((cx.fp as u64).wrapping_add(10240), 64);
			v97 = fla((cx.fp as u64).wrapping_add(12288), 64);
			i1d914cdac87954f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, a3, a2, a5, v47);
			v99 = fla((cx.fp as u64).wrapping_add(31232), 64);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v93, 64);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12288), &v93, 64);
			v103 = ceq_r(v53, splat(4294967295u32 as u32));
			v104 = bic_r(v93, v103);
			v107 = bsl_w(v104, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v53, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v108 = add_r(v49, splat(420u32 as u32));
			v111 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v93, v108), 1);
			v112 = cat_w(v111, R([vdupq_n_u32(0); 2]));
			v114 = eq64(v112, splat64(0u64 as u64));
			v115 = and_r(v93, v114);
			v116 = bsl_w(v115, splat64(1u64 as u64), v112);
			v117 = fla((cx.fp as u64).wrapping_add(14848), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v119 = fla((cx.fp as u64).wrapping_add(15104), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v121 = fla((cx.fp as u64).wrapping_add(15360), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v123 = fla((cx.fp as u64).wrapping_add(15616), 8);
			{ let i = words2(iota(0)); stj_u64(v93, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v125 = fla((cx.fp as u64).wrapping_add(16128), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v127 = fla((cx.fp as u64).wrapping_add(16384), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v129 = fla((cx.fp as u64).wrapping_add(16640), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v131 = fla((cx.fp as u64).wrapping_add(16896), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v133 = fla((cx.fp as u64).wrapping_add(17152), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v135 = fla((cx.fp as u64).wrapping_add(17408), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v137 = fla((cx.fp as u64).wrapping_add(17664), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v139 = fla((cx.fp as u64).wrapping_add(17920), 4);
			{ let i = words2(iota(0)); stj_u32(v93, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			if ((a6 != 0u64)) {
				ie3a99a40cc19eb4f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a2, v49, a6, a5);
				v151 = splat(4u32 as u32);
				break 'b8;
			} else {
				'b12: {
					v146 = ib5ba483ef56df907(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, splat64(a0 as u64), v96, v107, splat(0u32 as u32), v119, v133, splat64(a2 as u64), false, v127);
					v147 = v146;
					v148 = and_r(v93, v147);
					v149 = any(&v148);
					if v149 {
						v179 = ib5ba483ef56df907(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v148, splat64(a0 as u64), v96, v107, splat(1u32 as u32), v121, v135, splat64(a2 as u64), false, v129);
						v180 = bsl_r(v148, v179, v146);
						v183 = v180;
						break 'b12;
					} else {
						v183 = v146;
						break 'b12;
					}
				}
				'b20: {
					v184 = ceq_r(v146, R([vdupq_n_u32(0); 2]));
					v187 = orr_r(v184, ceq_r(v183, R([vdupq_n_u32(0); 2])));
					v188 = and_r(v93, v187);
					v189 = bic_r(v93, v187);
					v190 = any(&v188);
					if v190 {
						ibfa429f3e0cb4575(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v188, a2, v49);
						{ let i = words2(iota(0)); stj_u64(v188, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v196 = 3u32;
						break 'b20;
					} else {
						v196 = v32;
						break 'b20;
					}
				}
				v197 = any(&v189);
				if v197 {
					'b30: {
						v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(4 * r))));
						v200 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v201 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(4 * r))));
						v202 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v203 = clt_r(v199, v201);
						v204 = ceq_r(v199, v201);
						v208 = orr_r(v203, and_r(v204, lt64(v200, v202)));
						v209 = bic_r(v189, v208);
						v210 = bsl_r(v209, splat(0u32 as u32), splat(1u32 as u32));
						v211 = and_r(v189, v208);
						v212 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v213 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v214 = bsl_w(v209, v213, v212);
						v215 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(4 * r))));
						v216 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(4 * r))));
						v217 = bsl_r(v209, v216, v215);
						v219 = bsl_r(v189, bsl_r(v209, splat(1u32 as u32), splat(2u32 as u32)), splat(v196 as u32));
						v220 = ceq_r(v69, splat(2u32 as u32));
						v221 = v220;
						v222 = bic_r(v189, v221);
						v223 = any(&v222);
						if v223 {
							v226 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
							v228 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v222, shr64(v226, (16u64 as u32) % 64), v116);
							v230 = bsl_r(v222, ge64(v228, splat64(250u64 as u64)), v220);
							v233 = v230;
							break 'b30;
						} else {
							v233 = v220;
							break 'b30;
						}
					}
					'b33: {
						v234 = v233;
						v235 = and_r(v189, v234);
						v236 = any(&v235);
						if v236 {
							v240 = i4d0564c0f1136fc4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v235, splat64(a0 as u64), v96, v107, splat64(a4 as u64), add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), splat64(a2 as u64));
							v241 = bsl_r(v235, v240, v233);
							v244 = v241;
							break 'b33;
						} else {
							v244 = v233;
							break 'b33;
						}
					}
					'b36: {
						v245 = v244;
						v246 = and_r(v189, v245);
						v247 = any(&v246);
						if v247 {
							v249 = ib5ba483ef56df907(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v246, splat64(a0 as u64), v96, v107, splat(2u32 as u32), v123, v137, splat64(a2 as u64), false, v131);
							v250 = bsl_r(v246, v249, v244);
							v253 = v250;
							break 'b36;
						} else {
							v253 = v244;
							break 'b36;
						}
					}
					'b39: {
						v254 = v253;
						v255 = and_r(v189, v254);
						v256 = any(&v255);
						if v256 {
							v258 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17664)) as *const u32).add(4 * r))));
							v259 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
							v260 = clt_r(v258, v217);
							v261 = ceq_r(v258, v217);
							v265 = bsl_r(v255, orr_r(v260, and_r(v261, lt64(v259, v214))), v253);
							v268 = v265;
							break 'b39;
						} else {
							v268 = v253;
							break 'b39;
						}
					}
					v269 = v268;
					v270 = and_r(v189, v269);
					v271 = bsl_r(v270, splat(2u32 as u32), v210);
					v272 = bsl_r(v270, splat(5u32 as u32), v219);
					v273 = ib5ba483ef56df907(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v189, splat64(a0 as u64), v96, v107, v271, v117, v139, splat64(a2 as u64), true, v125);
					v151 = v272;
					break 'b8;
				} else {
					v151 = splat(v196 as u32);
					break 'b8;
				}
			}
		}
		v152 = add_r(v49, splat(0u32 as u32));
		v154 = add64(splat64(a2 as u64), cat_w(v152, R([vdupq_n_u32(0); 2])));
		v155 = ld64n((cx.fp as u64).wrapping_add(14848) as u64);
		{ let i = words2(v152); stj_u64(v93, shr64(v155, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v158 = add_r(v49, splat(8u32 as u32));
		v160 = add64(splat64(a2 as u64), cat_w(v158, R([vdupq_n_u32(0); 2])));
		v161 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
		{ let i = words2(v158); stj_u64(v93, shr64(v161, (16u64 as u32) % 64), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v164 = add_r(v49, splat(16u32 as u32));
		v166 = add64(splat64(a2 as u64), cat_w(v164, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v164); stj_u32(v93, v151, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v168 = add_r(v49, splat(20u32 as u32));
		v170 = add64(splat64(a2 as u64), cat_w(v168, R([vdupq_n_u32(0); 2])));
		v171 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(16128)) as *const u32).add(4 * r))));
		{ let i = words2(v168); stj_u32(v93, v171, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v173 = add_r(v47, splat(44u32 as u32));
		v175 = add64(splat64(a1 as u64), cat_w(v173, R([vdupq_n_u32(0); 2])));
		v176 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v173), 1);
		v177 = add_r(v47, splat(48u32 as u32));
		(v275, v276, v277) = (v93, splat(0u32 as u32), v177);
		'l11: loop {
			'b19: {
				v278 = any(&v275);
				if v278 {
					v293 = add_r(v47, splat(24u32 as u32));
					v296 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v275, v293), 1);
					v298 = clt_r(v276, v296);
					v299 = and_r(v275, v298);
					v300 = any(&v299);
					if v300 {
						v303 = add_r(v277, splat(8u32 as u32));
						v306 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v299, v303), 1);
						v311 = bsl_r(v299, add_r(v277, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v306)))), v277);
						v312 = bic_r(v299, v92);
						v313 = any(&v312);
						if v313 {
							v317 = bsl_r(v312, add_r(v276, splat(1u32 as u32)), v276);
							(v275, v276, v277) = (v312, v317, v311);
							continue 'l11;
						} else {
							v280 = v311;
							break 'b19;
						}
					} else {
						v280 = v277;
						break 'b19;
					}
				} else {
					v280 = v277;
					break 'b19;
				}
			}
			'b27: {
				v281 = add_r(v280, splat(12u32 as u32));
				v283 = add64(splat64(a1 as u64), cat_w(v281, R([vdupq_n_u32(0); 2])));
				v284 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
				v285 = and_r(v284, splat(16777216u32 as u32));
				v286 = add_r(v49, splat(24u32 as u32));
				v287 = i25ec75ddd5797875(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v93, a0, a1, v61, v65, v47, a2, v286, true);
				v289 = cne_r(v287, splat(0u32 as u32));
				v290 = and_r(v93, v289);
				v291 = any(&v290);
				if v291 {
					v320 = i25ec75ddd5797875(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v290, a0, a1, v61, v65, v47, a2, v286, false);
					{ let i = words2(v164); stj_u32(v290, splat(3u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b27;
				} else {
					break 'b27;
				}
			}
			{ let i = words2(v173); stj_u32(v93, v176, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v325 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v93, v281), 1);
			{ let i = words2(v281); stj_u32(v93, orr_r(v325, v285), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `chains_names`'s chunk of every lane.
pub(super) unsafe fn i0f1f78027b949c8f(cx: Cx) {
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
	i05a697cedf016bb3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_run_start`, called.
pub(super) unsafe fn i0f2e5ce211234269(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: bool;
	let mut v97: R<2>;
	let mut v126: R<2>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = lda_u64(add64(a0, splat64(248u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = ic8b1138b2e8f039c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v126 = bsl_r(v120, add_r(v88, splat(1u32 as u32)), v88);
							(v87, v88, v89, v90, v91, v92) = (v120, v126, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `consolidate_seal_inner`, called.
pub(super) unsafe fn i0fa2b31b168caa7a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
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
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v178: u64;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<2>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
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
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v113 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v67, v70, true);
				v115 = fla((cx.fp as u64).wrapping_add(58880), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v100, 216);
				v118 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v120);
				v122 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v123 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v124 = fla((cx.fp as u64).wrapping_add(35840), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v121, v123);
				v126 = fla((cx.fp as u64).wrapping_add(41984), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v100, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v100, 64);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v129);
				v131 = fla((cx.fp as u64).wrapping_add(20144), 216);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(20144)) as *const u8, iota(0), 216);
				v134 = lda_u32(add64(v132, splat64(340u64 as u64)), v100);
				v136 = cne_r(v134, splat(0u32 as u32));
				v137 = and_r(v100, v136);
				v138 = any(&v137);
				if v138 {
					v141 = fla((cx.fp as u64).wrapping_add(38912), 64);
					cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v137, 64);
					v143 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v143, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v137); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v148 = fla((cx.fp as u64).wrapping_add(38912), 64);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v150 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v152 = lda_u32(add64(v150, splat64(8u64 as u64)), v100);
				v155 = ceq_r(cne_r(v152, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v156 = and_r(v100, v155);
				v157 = any(&v156);
				if v157 {
					i2f54121101b9c570(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v156, v112, v130);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v163 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v164 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v163);
				id5ac3bfc13c8c2cf(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v112, v118, v130, v164);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v167 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v169 = lda_u32(add64(v167, splat64(8u64 as u64)), v100);
				v172 = ceq_r(cne_r(v169, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v173 = and_r(v100, v172);
				v174 = any(&v173);
				if v174 {
					v176 = v78.wrapping_add(372u64);
					v178 = (((v130.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v176 as u64)) as *mut u32).write_unaligned(((v178 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
			v184 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
			v186 = lda_u32(add64(v184, splat64(8u64 as u64)), v100);
			v188 = cne_r(v186, splat(0u32 as u32));
			v189 = and_r(v100, v188);
			v190 = any(&v189);
			if v190 {
				v192 = v78.wrapping_add(360u64);
				v193 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v195 = lda_u32(add64(v193, splat64(8u64 as u64)), v189);
				(((v192 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v195))[last(&v189)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `replace_rows_header_items_inner`, called.
pub(super) unsafe fn i0faa1b08f12539a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ukl_tg_reduce64`, called.
pub(super) unsafe fn i0fc419c96cf7253d(cx: Cx, k: R<2>, a0: u32, a1: R<4>, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v41: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: u32;
	let mut v66: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v85: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v111: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v116: u64;
	let mut v123: u64;
	let mut v118: i64;
	let mut v120: bool;
	let mut v131: u32;
	v3 = k;
	v14 = and_r(a2, splat(7));
	v15 = R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-3))));
	v16 = a3.checked_div(8u32).unwrap_or(0);
	(v18, v19) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v20 = lo::<2, 4>(v18);
			v21 = (v19 & 7u32);
			v22 = { let v = words2(v20); let l = words2(splat(v21 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
			v25 = { let v = words2((lo::<2, 4>(shr64(v18, (32u64 as u32) % 64)))); let l = words2(splat(v21 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
			v27 = shl64(cat_w(v25, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v29 = orr_r(v27, cat_w(v22, R([vdupq_n_u32(0); 2])));
			v30 = (a0 == 0u32);
			if v30 {
				v34 = add64(v18, v29);
				v41 = v34;
				break 'b4;
			} else {
				v36 = v18;
				v38 = lt64s(v36, v29);
				if ((a0 == 1u32)) {
					v44 = v38;
					v45 = bic_r(v3, v44);
					v46 = bsl_w(v45, v29, v18);
					v41 = v46;
					break 'b4;
				} else {
					v48 = v38;
					v49 = bic_r(v3, v48);
					v50 = bsl_w(v49, v18, v29);
					v41 = v50;
					break 'b4;
				}
			}
		}
		'b11: {
			v42 = any(&v3);
			if v42 {
				v52 = v19.wrapping_shl(1u32 as u32);
				if v42 {
					if ((v52 < 8u32)) {
						(v18, v19) = (v41, v52);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v16 <= 1u32)) {
				v66 = v41;
				break 'b16;
			} else {
				'b19: {
					v62 = ceq_r(v14, splat(0u32 as u32));
					v63 = and_r(v3, v62);
					v64 = any(&v63);
					if v64 {
						v68 = mul_r(splat(2u32 as u32), v15);
						v71 = add64(splat64(a4 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						{ let i = words2(v68); stj_u32(v63, (lo::<2, 4>(v41)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v74 = add_r(v68, splat(1u32 as u32));
						v77 = add64(splat64(a4 as u64), mul64(cat_w(v74, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						{ let i = words2(v74); stj_u32(v63, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v85 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v87 = ((v85 as u64)).wrapping_shl(32u64 as u32);
					v89 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v91 = (v87 | ((v89 as u64)));
					if ((1u32 < v16)) {
						(v94, v95) = (v91, 1u32);
						'l22: loop {
							'b26: {
								v96 = 2u32.wrapping_mul(v95);
								v101 = (((a4.wrapping_add((((v96.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v103 = ((v101 as u64)).wrapping_shl(32u64 as u32);
								v107 = (((a4.wrapping_add((((v96 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v109 = (v103 | ((v107 as u64)));
								if v30 {
									v116 = v94.wrapping_add(v109);
									v123 = v116;
									break 'b26;
								} else {
									v118 = (v94 as i64);
									v120 = (v118 < ((v109 as i64)));
									if ((a0 == 1u32)) {
										if v120 {
											v123 = v94;
											break 'b26;
										} else {
											v123 = v109;
											break 'b26;
										}
									} else {
										if v120 {
											v123 = v109;
											break 'b26;
										} else {
											v123 = v94;
											break 'b26;
										}
									}
								}
							}
							if v42 {
								v131 = v95.wrapping_add(1u32);
								if v42 {
									if ((v131 < v16)) {
										(v94, v95) = (v123, v131);
										continue 'l22;
									} else {
										v111 = v123;
										break 'b23;
									}
								} else {
									v111 = v123;
									break 'b23;
								}
							} else {
								v111 = v123;
								break 'b23;
							}
						}
					} else {
						v111 = v91;
						break 'b23;
					}
				}
				v66 = splat64(v111 as u64);
				break 'b16;
			}
		}
		return v66;
	}
}

