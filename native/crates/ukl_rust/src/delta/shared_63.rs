//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_sort_inner`, called.
pub(super) unsafe fn iaee0d5166ba1672f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55808);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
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
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v135);
			v137 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
			v138 = fla(cx.fp as u64 + 33808, 64);
			v139 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
			v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
			v141 = ic4be79c60a5b2ac7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v140, v76);
			sta_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v141)), R([vdupq_n_u32(0); 2]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn iaee28bf1814957d1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i709cdd60967fdc7e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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

/// `phase_gone`, called.
pub(super) unsafe fn iaf50ab47b46c610c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	v2 = k;
	v15 = (l64(a0)[first(&v2)] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v2, v17);
	v19 = (l64(a1)[first(&v2)] as u64);
	v21 = eq64(a1, splat64(v19 as u64));
	v22 = bic_r(v2, v21);
	v23 = orr_r(v18, v22);
	v24 = (l64(a2)[first(&v2)] as u64);
	v26 = eq64(a2, splat64(v24 as u64));
	v27 = bic_r(v2, v26);
	v28 = orr_r(v23, v27);
	v29 = any(&v28);
	if v29 {
		'b5: {
			v31 = lda_u64(a1, v2);
			v32 = lda_u64(a1, v2);
			v34 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
			v36 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
			v38 = lda_u32(add64(v32, splat64(28u64 as u64)), v2);
			v40 = cne_r(v38, splat(0u32 as u32));
			v41 = bic_r(v2, v40);
			v42 = bsl_r(v41, v34, v36);
			v47 = lda_u32(add64(v31, cat_w(add_r(v42, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
			v48 = fla(cx.fp as u64 + 9728, 24);
			v49 = lda_u64(a1, v2);
			v51 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
			v52 = mul_r(splat(4u32 as u32), v47);
			v56 = lda_u32(add64(v49, cat_w(add_r(v51, v52), R([vdupq_n_u32(0); 2]))), v2);
			v57 = fla(cx.fp as u64 + 10496, 24);
			v58 = any(&v22);
			if v58 {
				i894d67b08ff66216(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v56);
				v63 = fla(cx.fp as u64 + 15360, 24);
				cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
				break 'b5;
			} else {
				i180c2997cfe418bb(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v19, v56);
				v67 = fla(cx.fp as u64 + 15360, 24);
				cpy(at((cx.fp as u64 + 10496), iota(0), 24), at((cx.fp as u64 + 15360), iota(0), 24), &v2, 24);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 9728), iota(0), 24), at((cx.fp as u64 + 10496), iota(0), 24), &v2, 24);
		v71 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
		v72 = sub_r(a3, v71);
		v73 = fla(cx.fp as u64 + 9744, 24);
		v74 = ld_u32(((cx.fp as u64 + 9744)) as *const u8, iota(0), 24);
		v76 = cge_r(v72, v74);
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v77);
		v79 = any(&v78);
		if v79 {
			v81 = add64(a2, splat64(352u64 as u64));
			v82 = lda_u64(v81, v78);
			v83 = lo::<2, 4>(v82);
			v84 = fla(cx.fp as u64 + 9748, 24);
			v85 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
			v86 = add_r(v85, v72);
			v87 = ld_u32(((cx.fp as u64 + 9728)) as *const u8, iota(0), 24);
			v88 = i66c29527bb61c4ee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v78, a0, a1, v87);
			v89 = add_r(v83, splat(40u32 as u32));
			v91 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a2, v89, v86, 0u32, v88);
			v92 = lda_u64(v81, v78);
			v93 = lo::<2, 4>(v92);
			v94 = ld_u32(((cx.fp as u64 + 9748)) as *const u8, iota(0), 24);
			v95 = add_r(v94, v72);
			v96 = lda_u64(a1, v78);
			v98 = lda_u32(add64(a1, splat64(44u64 as u64)), v78);
			v102 = lda_u32(add64(v96, cat_w(add_r(v98, v52), R([vdupq_n_u32(0); 2]))), v78);
			v103 = add_r(v93, splat(40u32 as u32));
			v105 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v78, a2, v103, v95, 1u32, cat_w(v102, R([vdupq_n_u32(0); 2])));
			return ;
		} else {
			return ;
		}
	} else {
		i820ac69961db55a2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, v24, a3);
		return ;
	}
}

/// `xt_full`, called.
pub(super) unsafe fn iafbae9fe0c4a801d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: R<2>, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32) {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v14 = fla(cx.fp as u64 + 9728, 280);
	cpy(at((cx.fp as u64 + 9728), iota(0), 280), [(a0 as u64); 8], &v0, 176);
	v16 = fla(cx.fp as u64 + 9904, 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64 + 9904)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 9912, 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64 + 9912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 9920, 280);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64 + 9920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 9928, 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a4 as u32), |j| (((cx.fp as u64 + 9928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	cpy(at((cx.fp as u64 + 9728).wrapping_add(208u64), iota(0), 280), [(a5 as u64); 8], &v0, 48);
	v26 = fla(cx.fp as u64 + 9984, 280);
	{ let i = words2(iota(0)); stj_u32(v0, a6, |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 9988, 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a7 as u32), |j| (((cx.fp as u64 + 9988)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v30 = fla(cx.fp as u64 + 9992, 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a8 as u32), |j| (((cx.fp as u64 + 9992)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v32 = fla(cx.fp as u64 + 9996, 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a9 as u32), |j| (((cx.fp as u64 + 9996)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10000, 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a10 as u32), |j| (((cx.fp as u64 + 10000)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 10004, 280);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a11 as u32), |j| (((cx.fp as u64 + 10004)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 18944, 280);
	cpy(at((cx.fp as u64 + 18944), iota(0), 280), at((cx.fp as u64 + 9728), iota(0), 280), &v0, 280);
	return ;
}

/// `clif_col_at`, called.
pub(super) unsafe fn iafcad3172f383bf4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
	v23 = add64(shrv64(v19, and_r(lo::<2, 4>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `k0_pass_count_items_inner`, called.
pub(super) unsafe fn ib03c6861312c975e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = ib3c49887246f0c23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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

/// `sk_byte`, called.
pub(super) unsafe fn ib048dce55672c92e(cx: Cx, k: R<2>, a0: u64) -> u8 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `named_row`, called.
pub(super) unsafe fn ib08c7138cfed11c0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v55: u64;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v89: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v99: u32;
	'b4: {
		v0 = k;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a3)[first(&v0)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla(cx.fp as u64 + 7424, 12);
			zro(at((cx.fp as u64 + 7424), iota(0), 12), &v0, 12);
			v33 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			{ let i = words2(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 7428, 12);
			v37 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
			{ let i = words2(iota(0)); stj_u32(v0, v37, |j| (((cx.fp as u64 + 7428)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 7432, 12);
			v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			{ let i = words2(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
			(v48, v49) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b8: {
					v50 = any(&v0);
					if v50 {
						v52 = 0u32;
						'l7: loop {
							v53 = fla(cx.fp as u64 + 8448, 32);
							v55 = ((v52 as u64)).wrapping_mul(8u64);
							v56 = add64(v53, splat64(v55 as u64));
							v57 = lda_u64(a1, v0);
							v58 = lo::<2, 4>(v57);
							v60 = ((v48 as u64)).wrapping_mul(4u64);
							v62 = ld_u32(((cx.fp as u64 + 7424).wrapping_add((v60 as u64))) as *const u8, iota(0), 12);
							v64 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v58, a2, add_r(v62, splat(v52 as u32)));
							{ let i = words2(iota(0)); stj_u64(v0, v64, |j| (((cx.fp as u64 + 8448).wrapping_add((v55 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v50 {
								v79 = v52.wrapping_add(1u32);
								if v50 {
									if ((v79 < 4u32)) {
										v52 = v79;
										continue 'l7;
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
					} else {
						break 'b8;
					}
				}
				'b15: {
					v68 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
					v69 = lo::<2, 4>(v68);
					v70 = fla(cx.fp as u64 + 8448, 32);
					v71 = fla(cx.fp as u64 + 9472, 12);
					v72 = i2ba83dc55036c5a7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, a0, v69, v70, v71);
					v73 = v72;
					v74 = and_r(v0, v73);
					v75 = any(&v74);
					if v75 {
						v89 = bsl_r(v74, orr_r(v49, splat(1u32.wrapping_shl(v48 as u32) as u32)), v49);
						v92 = add64(a3, splat64((((v48 as u64)).wrapping_mul(4u64)) as u64));
						v93 = ld_u32(((cx.fp as u64 + 9472)) as *const u8, iota(0), 12);
						sta_u32(v92, v74, v93);
						v97 = v89;
						break 'b15;
					} else {
						v97 = v49;
						break 'b15;
					}
				}
				if v50 {
					v99 = v48.wrapping_add(1u32);
					if v50 {
						if ((v99 < 3u32)) {
							(v48, v49) = (v99, v97);
							continue 'l3;
						} else {
							v46 = v97;
							break 'b4;
						}
					} else {
						v46 = v97;
						break 'b4;
					}
				} else {
					v46 = v97;
					break 'b4;
				}
			}
		} else {
			v44 = i277be7181d01920e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2, v23);
			v46 = v44;
			break 'b4;
		}
	}
	return v46;
}

/// `merge_place`'s chunk of every lane.
pub(super) unsafe fn ib0f8039c231e55d3(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v100: u32;
	let mut v104: u64;
	let mut v107: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u64;
	let mut v126: u32;
	let mut v127: bool;
	let mut v141: R<2>;
	let mut v138: u32;
	let mut v139: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v158: u32;
	let mut v152: i32;
	let mut v154: R<2>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v245: R<4>;
	let mut v250: R<2>;
	let mut v251: u32;
	let mut v248: R<4>;
	let mut v288: R<2>;
	let mut v289: u32;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: u32;
	let mut v266: R<2>;
	let mut v268: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: u32;
	let mut v275: R<4>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v408: R<4>;
	let mut v413: R<2>;
	let mut v414: u32;
	let mut v411: R<4>;
	let mut v445: R<2>;
	let mut v446: u32;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: u32;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: u32;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v429: R<2>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v435: R<2>;
	let mut v436: u32;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: u32;
	let mut v440: R<4>;
	let mut v443: bool;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v389: u32;
	let mut v364: R<4>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v373: R<4>;
	let mut v377: u32;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<2>;
	let mut v572: u32;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v584: R<2>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v593: R<4>;
	let mut v594: R<4>;
	let mut v595: R<2>;
	let mut v598: R<4>;
	let mut v599: R<2>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v604: R<2>;
	let mut v609: R<2>;
	let mut v610: R<4>;
	let mut v611: R<4>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v380: u32;
	let mut v381: u32;
	let mut v633: R<4>;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v624: u32;
	let mut v625: R<2>;
	let mut v626: R<4>;
	let mut v627: R<2>;
	let mut v628: u32;
	let mut v629: R<2>;
	let mut v630: u32;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v490: R<2>;
	let mut v491: u32;
	let mut v384: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v643: bool;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v501: u32;
	let mut v400: u32;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v513: R<4>;
	let mut v514: R<2>;
	let mut v545: u32;
	let mut v520: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v529: R<4>;
	let mut v533: u32;
	let mut v649: R<4>;
	let mut v651: R<4>;
	let mut v652: R<4>;
	let mut v654: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v487: R<4>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v659: bool;
	let mut v540: u64;
	let mut v541: u32;
	let mut v543: u32;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v556: u32;
	let mut v668: u64;
	let mut v669: u32;
	let mut v670: u32;
	let mut v671: R<4>;
	let mut v672: u32;
	let mut v674: R<2>;
	let mut v678: R<2>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v53 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v59 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v63 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v59 >= v63)) {
				return;
			} else {
				v68 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v73 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v68 >= v73)) {
					return;
				} else {
					v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v82 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v77 >= v82)) {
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
	v87 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v88 = iota(cx.lid0);
	v89 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v90 = (cx.fp as u64 + 16896);
	v91 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v93 = (cx.fp as u64 + 65024);
	{ let f = [(v93 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	{ let f = [(v91 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	v96 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v87);
	if ((v96 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v100 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v14, v12, v96);
			v104 = v10.wrapping_add((((v96.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v107 = v11.wrapping_add(((v96.wrapping_mul(v55) as u64)));
			v113 = ((v96.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v114 = v13.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = v87.wrapping_sub(v100);
			v118 = ceq_r(v88, splat(0u32 as u32));
			v119 = any(&v118);
			if v119 {
				'b17: {
					v121 = v42.wrapping_add(0u64);
					v126 = (((v114.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v127 = (v116 >= v126);
					if v127 {
						v141 = splat(if v127 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v138 = (((v115.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v139 = (v138 != 0u32);
							if v139 {
								v150 = splat(if v139 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v146 = (((v115.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v148 = bsl_r(v118, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
								v150 = v148;
								break 'b24;
							}
						}
						v152 = (words2(and_r(v150, splat(1)))[first(&v118)] as i32);
						v154 = bsl_r(v118, splat(if ((v152 != 0)) { u32::MAX } else { 0 }), splat(if v127 { u32::MAX } else { 0 }));
						v141 = v154;
						break 'b17;
					}
				}
				'b27: {
					v142 = (words2(v141)[first(&v118)] != 0);
					if v142 {
						v158 = 1u32;
						break 'b27;
					} else {
						v158 = 0u32;
						break 'b27;
					}
				}
				(((v121 as u64)) as *mut u32).write_unaligned(v158);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v132 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v133 = (v132 != 0u32);
		if v133 {
			return;
		} else {
			'b28: {
				v162 = fla(cx.fp as u64 + 29184, 216);
				v163 = fla(cx.fp as u64 + 36096, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v104, v107, false);
				v165 = fla(cx.fp as u64 + 68096, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 68096), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v168 = fla(cx.fp as u64 + 43008, 64);
				v169 = v104.wrapping_add(4u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v170);
				v172 = fla(cx.fp as u64 + 29396, 216);
				v173 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v174 = fla(cx.fp as u64 + 45056, 64);
				v176 = splat(if ((v171 == v171)) { u32::MAX } else { 0 });
				v177 = bic_r(v8, v176);
				v178 = any(&v177);
				if v178 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, splat64(v171 as u64), v173);
					v181 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v171, v173);
					v185 = fla(cx.fp as u64 + 51200, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 51200), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
			v189 = (((v169 as u64)) as *const u32).read_unaligned();
			v190 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(48128), ..cx }, v8, v90, v189);
			v191 = fla(cx.fp as u64 + 48128, 216);
			cpy(at((cx.fp as u64 + 48128), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v8, 216);
			v193 = fla(cx.fp as u64 + 55040, 64);
			cpy(at((cx.fp as u64 + 55040), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
			v195 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v196 = fla(cx.fp as u64 + 55068, 64);
			v197 = ld_u32(((cx.fp as u64 + 55068)) as *const u8, iota(0), 64);
			v198 = 4u32.wrapping_mul(v116);
			v202 = lda_u32(add64(v195, cat_w(add_r(v197, splat(v198 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			v203 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
			v204 = fla(cx.fp as u64 + 55072, 64);
			v205 = ld_u32(((cx.fp as u64 + 55072)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v203, cat_w(add_r(v205, splat(v198 as u32)), R([vdupq_n_u32(0); 2]))), R([vdupq_n_u32(u32::MAX); 2]));
			(v211, v212, v213) = (0u32, v202, v209);
			'l29: loop {
				'b38: {
					v216 = add_r(splat(v116.wrapping_mul(64u32).wrapping_add(v211) as u32), v88);
					v218 = clt_r(add_r(splat(v211 as u32), v88), splat(64u32 as u32));
					v219 = v218;
					v220 = fla(cx.fp as u64 + 48340, 216);
					v221 = ld_u32(((cx.fp as u64 + 48340)) as *const u8, iota(0), 216);
					v224 = and_r(v218, clt_r(v216, v221));
					v225 = bic_r(v8, v224);
					v226 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
					v227 = fla(cx.fp as u64 + 55064, 64);
					v228 = ld_u32(((cx.fp as u64 + 55064)) as *const u8, iota(0), 64);
					v229 = mul_r(splat(4u32 as u32), v216);
					v233 = lda_u32(add64(v226, cat_w(add_r(v228, v229), R([vdupq_n_u32(0); 2]))), v224);
					v234 = bsl_r(v225, splat((0i64 as i32) as u32), v233);
					v235 = fla(cx.fp as u64 + 59648, 8);
					v237 = cne_r(v234, splat((0i64 as i32) as u32));
					v238 = bic_r(v8, v237);
					v239 = bsl_r(v238, splat(0u32 as u32), splat(1u32 as u32));
					v240 = and_r(v88, splat(7));
					v241 = R(core::array::from_fn(|r| vshlq_u32(v88.0[r], vdupq_n_s32(-3))));
					v242 = v89.checked_div(8u32).unwrap_or(0);
					v243 = (v242 <= 1u32);
					if v243 {
						v245 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v250, v251) = (v239, 1u32);
						'l32: loop {
							v252 = { let v = words2(v250); let l = words2(splat(v251 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v253 = iota(cx.lid0 % 32);
							v255 = cge_r(v253, splat(v251 as u32));
							v256 = bic_r(v8, v255);
							v257 = bsl_r(v256, v250, v252);
							v259 = cge_r(v240, splat(v251 as u32));
							v261 = bsl_r(v259, add_r(v250, v257), v250);
							v262 = v251.wrapping_shl(1u32 as u32);
							if ((v262 < 8u32)) {
								(v250, v251) = (v261, v262);
								continue 'l32;
							} else {
								v266 = { let v = words2(v261); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v266; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v268 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v261, v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v271 = fla(cx.fp as u64 + 64260, 8);
								v272 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v273 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v273 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v275 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b38;
							}
						}
					} else {
						v248 = fla(cx.fp as u64 + 64512, 4);
						(v288, v289) = (v239, 1u32);
						'l33: loop {
							v290 = { let v = words2(v288); let l = words2(splat(v289 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v291 = iota(cx.lid0 % 32);
							v293 = cge_r(v291, splat(v289 as u32));
							v294 = bic_r(v8, v293);
							v295 = bsl_r(v294, v288, v290);
							v297 = cge_r(v240, splat(v289 as u32));
							v299 = bsl_r(v297, add_r(v288, v295), v288);
							v300 = v289.wrapping_shl(1u32 as u32);
							if ((v300 < 8u32)) {
								(v288, v289) = (v299, v300);
								continue 'l33;
							} else {
								'b43: {
									{ let v: R<2> = v299; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v306 = ceq_r(v240, splat(7u32 as u32));
									v307 = any(&v306);
									if v307 {
										v311 = add64(splat64(v42 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v241); stj_u32(v306, v312, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b43;
									} else {
										break 'b43;
									}
								}
								'b66: {
									if ((v242 <= 8u32)) {
										v320 = clt_r(v240, splat(v242 as u32));
										v321 = bic_r(v8, v320);
										v325 = ld_u32(base_on(&v320, 0u64.wrapping_add((v42 as u64))), ix_on(v320, v240), 4);
										v326 = bsl_r(v321, splat(0u32 as u32), v325);
										(v334, v335) = (v326, 1u32);
										'l52: loop {
											v336 = { let v = words2(v334); let l = words2(splat(v335 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v338 = cge_r(v291, splat(v335 as u32));
											v339 = bic_r(v8, v338);
											v340 = bsl_r(v339, v334, v336);
											v342 = cge_r(v240, splat(v335 as u32));
											v344 = bsl_r(v342, add_r(v334, v340), v334);
											v345 = v335.wrapping_shl(1u32 as u32);
											if ((v345 < 8u32)) {
												(v334, v335) = (v344, v345);
												continue 'l52;
											} else {
												v349 = fla(cx.fp as u64 + 64256, 8);
												v350 = sub_r(v344, v326);
												v352 = { let v = words2(v350); let l = words2(and_r(v241, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v353 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v352, v353), v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v357 = fla(cx.fp as u64 + 64260, 8);
												v358 = { let v = words2(v344); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v358, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b66;
											}
										}
									} else {
										'b62: {
											if v119 {
												'b69: {
													if v119 {
														if ((0u32 < v242)) {
															(v380, v381) = (0u32, 0u32);
															'l75: loop {
																v384 = v42.wrapping_add((((v380 as u64)).wrapping_mul(4u64)));
																v385 = (((v384 as u64)) as *const u32).read_unaligned();
																(((v384 as u64)) as *mut u32).write_unaligned(v381);
																v387 = v381.wrapping_add(v385);
																if v119 {
																	v400 = v380.wrapping_add(1u32);
																	if v119 {
																		if ((v400 < v242)) {
																			(v380, v381) = (v400, v387);
																			continue 'l75;
																		} else {
																			v389 = v387;
																			break 'b69;
																		}
																	} else {
																		v389 = v387;
																		break 'b69;
																	}
																} else {
																	v389 = v387;
																	break 'b69;
																}
															}
														} else {
															v389 = 0u32;
															break 'b69;
														}
													} else {
														v389 = 0u32;
														break 'b69;
													}
												}
												(((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v389);
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v364 = fla(cx.fp as u64 + 64256, 8);
										v368 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v241, 4);
										v369 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v368, v369), v239), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v373 = fla(cx.fp as u64 + 64260, 8);
										v377 = (((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v377 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b66;
									}
								}
								v330 = fla(cx.fp as u64 + 64256, 8);
								v331 = fla(cx.fp as u64 + 65536, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b38;
							}
						}
					}
				}
				'b55: {
					v278 = fla(cx.fp as u64 + 65536, 8);
					v279 = fla(cx.fp as u64 + 59904, 8);
					cpy(at((cx.fp as u64 + 59904), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 59904), iota(0), 8), &v8, 8);
					v282 = fla(cx.fp as u64 + 60160, 8);
					v283 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v234.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v284 = v283;
					v285 = bic_r(v8, v284);
					v286 = bsl_r(v285, splat(0u32 as u32), splat(1u32 as u32));
					if v243 {
						v408 = fla(cx.fp as u64 + 64512, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
						(v413, v414) = (v286, 1u32);
						'l44: loop {
							v415 = { let v = words2(v413); let l = words2(splat(v414 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v416 = iota(cx.lid0 % 32);
							v418 = cge_r(v416, splat(v414 as u32));
							v419 = bic_r(v8, v418);
							v420 = bsl_r(v419, v413, v415);
							v422 = cge_r(v240, splat(v414 as u32));
							v424 = bsl_r(v422, add_r(v413, v420), v413);
							v425 = v414.wrapping_shl(1u32 as u32);
							if ((v425 < 8u32)) {
								(v413, v414) = (v424, v425);
								continue 'l44;
							} else {
								v429 = { let v = words2(v424); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								{ let v: R<2> = v429; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
								v431 = fla(cx.fp as u64 + 64256, 8);
								{ let i = words2(iota(0)); stjf_u32(sub_r(v424, v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v434 = fla(cx.fp as u64 + 64260, 8);
								v435 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
								v436 = (((cx.fp as u64 + 64512).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
								{ let i = words2(iota(0)); stjf_u32(splat(v436 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b55;
							}
						}
					} else {
						v411 = fla(cx.fp as u64 + 64512, 4);
						(v445, v446) = (v286, 1u32);
						'l45: loop {
							v447 = { let v = words2(v445); let l = words2(splat(v446 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v448 = iota(cx.lid0 % 32);
							v450 = cge_r(v448, splat(v446 as u32));
							v451 = bic_r(v8, v450);
							v452 = bsl_r(v451, v445, v447);
							v454 = cge_r(v240, splat(v446 as u32));
							v456 = bsl_r(v454, add_r(v445, v452), v445);
							v457 = v446.wrapping_shl(1u32 as u32);
							if ((v457 < 8u32)) {
								(v445, v446) = (v456, v457);
								continue 'l45;
							} else {
								'b65: {
									{ let v: R<2> = v456; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 64512)) as *mut u32).add(4 * r), v.0[r]); } }
									v463 = ceq_r(v240, splat(7u32 as u32));
									v464 = any(&v463);
									if v464 {
										v468 = add64(splat64(v42 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v469 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(v241); stj_u32(v463, v469, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								'b95: {
									if ((v242 <= 8u32)) {
										v477 = clt_r(v240, splat(v242 as u32));
										v478 = bic_r(v8, v477);
										v482 = ld_u32(base_on(&v477, 0u64.wrapping_add((v42 as u64))), ix_on(v477, v240), 4);
										v483 = bsl_r(v478, splat(0u32 as u32), v482);
										(v490, v491) = (v483, 1u32);
										'l79: loop {
											v492 = { let v = words2(v490); let l = words2(splat(v491 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
											v494 = cge_r(v448, splat(v491 as u32));
											v495 = bic_r(v8, v494);
											v496 = bsl_r(v495, v490, v492);
											v498 = cge_r(v240, splat(v491 as u32));
											v500 = bsl_r(v498, add_r(v490, v496), v490);
											v501 = v491.wrapping_shl(1u32 as u32);
											if ((v501 < 8u32)) {
												(v490, v491) = (v500, v501);
												continue 'l79;
											} else {
												v505 = fla(cx.fp as u64 + 64256, 8);
												v506 = sub_r(v500, v483);
												v508 = { let v = words2(v506); let l = words2(and_r(v241, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												v509 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v508, v509), v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v513 = fla(cx.fp as u64 + 64260, 8);
												v514 = { let v = words2(v500); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
												{ let i = words2(iota(0)); stjf_u32(v514, |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b95;
											}
										}
									} else {
										'b90: {
											if v119 {
												'b98: {
													if v119 {
														if ((0u32 < v242)) {
															(v536, v537) = (0u32, 0u32);
															'l102: loop {
																v540 = v42.wrapping_add((((v536 as u64)).wrapping_mul(4u64)));
																v541 = (((v540 as u64)) as *const u32).read_unaligned();
																(((v540 as u64)) as *mut u32).write_unaligned(v537);
																v543 = v537.wrapping_add(v541);
																if v119 {
																	v556 = v536.wrapping_add(1u32);
																	if v119 {
																		if ((v556 < v242)) {
																			(v536, v537) = (v556, v543);
																			continue 'l102;
																		} else {
																			v545 = v543;
																			break 'b98;
																		}
																	} else {
																		v545 = v543;
																		break 'b98;
																	}
																} else {
																	v545 = v543;
																	break 'b98;
																}
															}
														} else {
															v545 = 0u32;
															break 'b98;
														}
													} else {
														v545 = 0u32;
														break 'b98;
													}
												}
												(((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v545);
												break 'b90;
											} else {
												break 'b90;
											}
										}
										v520 = fla(cx.fp as u64 + 64256, 8);
										v524 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v241, 4);
										v525 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 64512)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v524, v525), v286), |j| (((cx.fp as u64 + 64256)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v529 = fla(cx.fp as u64 + 64260, 8);
										v533 = (((v42.wrapping_add((((v242 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v533 as u32), |j| (((cx.fp as u64 + 64260)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										break 'b95;
									}
								}
								v487 = fla(cx.fp as u64 + 64256, 8);
								cpy(at((cx.fp as u64 + 65536), iota(0), 8), at((cx.fp as u64 + 64256), iota(0), 8), &v8, 8);
								break 'b55;
							}
						}
					}
				}
				'b72: {
					v440 = fla(cx.fp as u64 + 60416, 8);
					cpy(at((cx.fp as u64 + 60416), iota(0), 8), at((cx.fp as u64 + 65536), iota(0), 8), &v8, 8);
					cpy(at((cx.fp as u64 + 60160), iota(0), 8), at((cx.fp as u64 + 60416), iota(0), 8), &v8, 8);
					v443 = any(&v237);
					if v443 {
						'b76: {
							v564 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 8);
							v565 = add_r(v212, v564);
							v566 = ld_u32(((cx.fp as u64 + 60160)) as *const u8, iota(0), 8);
							v567 = add_r(v213, v566);
							v568 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v569 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v570 = fla(cx.fp as u64 + 55056, 64);
							v571 = ld_u32(((cx.fp as u64 + 55056)) as *const u8, iota(0), 64);
							v572 = (((cx.fp as u64 + 55056).wrapping_add(first(&v237) as u64 * 64)) as *const u32).read_unaligned();
							v573 = fla(cx.fp as u64 + 55060, 64);
							v574 = ld_u32(((cx.fp as u64 + 55060)) as *const u8, iota(0), 64);
							v576 = lda_u32(add64(v569, splat64(16u64 as u64)), v237);
							v578 = cne_r(v576, splat(0u32 as u32));
							v579 = bic_r(v237, v578);
							v584 = lda_u32(add64(v568, cat_w(add_r(bsl_r(v579, splat(v572 as u32), v574), v229), R([vdupq_n_u32(0); 2]))), v237);
							v585 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v586 = fla(cx.fp as u64 + 55076, 64);
							v587 = ld_u32(((cx.fp as u64 + 55076)) as *const u8, iota(0), 64);
							v588 = mul_r(splat(4u32 as u32), v565);
							sta_u32(add64(v585, cat_w(add_r(v587, v588), R([vdupq_n_u32(0); 2]))), v237, v584);
							v593 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v594 = fla(cx.fp as u64 + 55080, 64);
							v595 = ld_u32(((cx.fp as u64 + 55080)) as *const u8, iota(0), 64);
							v598 = add64(v593, cat_w(add_r(v595, v588), R([vdupq_n_u32(0); 2])));
							v599 = bic_r(v237, v284);
							sta_u32(v598, v237, bsl_r(v599, splat(4294967295u32 as u32), splat(1u32 as u32)));
							v602 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
							v603 = fla(cx.fp as u64 + 55088, 64);
							v604 = ld_u32(((cx.fp as u64 + 55088)) as *const u8, iota(0), 64);
							sta_u32(add64(v602, cat_w(add_r(v604, v588), R([vdupq_n_u32(0); 2]))), v237, v567);
							v609 = and_r(v237, v284);
							v610 = fla(cx.fp as u64 + 48312, 216);
							v611 = ld_u64(((cx.fp as u64 + 48312)) as *const u8, iota(0), 216);
							v613 = lda_u32(add64(v611, splat64(12u64 as u64)), v609);
							v616 = and_r(v283, cne_r(v613, splat(0u32 as u32)));
							v617 = and_r(v237, v616);
							v618 = bic_r(v237, v616);
							v619 = any(&v617);
							if v619 {
								v633 = ld_u64(((cx.fp as u64 + 55040)) as *const u8, iota(0), 64);
								v634 = fla(cx.fp as u64 + 55100, 64);
								v635 = ld_u32(((cx.fp as u64 + 55100)) as *const u8, iota(0), 64);
								sta_u32(add64(v633, cat_w(add_r(v635, mul_r(splat(4u32 as u32), v567)), R([vdupq_n_u32(0); 2]))), v617, v584);
								break 'b76;
							} else {
								break 'b76;
							}
						}
						v643 = any(&v618);
						if v643 {
							v645 = and_r(v618, v284);
							v646 = any(&v645);
							if v646 {
								v649 = fla(cx.fp as u64 + 62464, 216);
								cpy(at((cx.fp as u64 + 62464), iota(0), 216), at((cx.fp as u64 + 48128), iota(0), 216), &v645, 216);
								v651 = fla(cx.fp as u64 + 62648, 216);
								v652 = ld_u64(((cx.fp as u64 + 62648)) as *const u8, iota(0), 216);
								v654 = lda_u32(add64(v652, splat64(0u64 as u64)), v645);
								(v657, v658) = (v645, splat(0u32 as u32));
								'l101: loop {
									v659 = any(&v657);
									if v659 {
										v662 = clt_r(v658, v654);
										v663 = and_r(v657, v662);
										v664 = any(&v663);
										if v664 {
											v668 = (((v190.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
											v669 = (v668 as u32);
											v670 = (words2(v658)[first(&v663)] as u32);
											v671 = i7146beddfb8011fb(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v663, v191, v584, splat(v670 as u32));
											v672 = v669.wrapping_add(40u32);
											v674 = i6586bd1b54651b82(Cx { fp: cx.fp.wrapping_add(64512), ..cx }, v663, splat64(v190 as u64), splat(v672 as u32), v567, v670, v671);
											if v664 {
												v678 = bsl_r(v663, add_r(v658, splat(1u32 as u32)), v658);
												(v657, v658) = (v663, v678);
												continue 'l101;
											} else {
												break 'b72;
											}
										} else {
											break 'b72;
										}
									} else {
										break 'b72;
									}
								}
							} else {
								break 'b72;
							}
						} else {
							break 'b72;
						}
					} else {
						break 'b72;
					}
				}
				v622 = fla(cx.fp as u64 + 59652, 8);
				v623 = ld_u32(((cx.fp as u64 + 59652)) as *const u8, iota(0), 8);
				v624 = (((cx.fp as u64 + 59652).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v625 = add_r(v212, splat(v624 as u32));
				v626 = fla(cx.fp as u64 + 60164, 8);
				v627 = ld_u32(((cx.fp as u64 + 60164)) as *const u8, iota(0), 8);
				v628 = (((cx.fp as u64 + 60164).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
				v629 = add_r(v213, splat(v628 as u32));
				v630 = v211.wrapping_add(v89);
				if ((v630 < 64u32)) {
					(v211, v212, v213) = (v630, v625, v629);
					continue 'l29;
				} else {
					return;
				}
			}
		}
	}
}

/// `seq_val`, called.
pub(super) unsafe fn ib10e0671644cee17(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: i64;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	'b5: {
		v0 = k;
		v7 = 0i64;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i141018ff2d504c9a(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = i389bd0ef3aa33cfa(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = i74972958469558eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wave_head_settle_inner`, called.
pub(super) unsafe fn ib13f3dadb6427bc8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v194: R<4>;
	let mut v198: u64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v223: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v230: bool;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v273: u32;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v248: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v263: u32;
	let mut v267: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v305: u32;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v336: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v374: R<2>;
	let mut v376: u32;
	let mut v380: R<2>;
	v15 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64 + 7936);
	v68 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64 + 45056);
	{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v68 as u64) as *mut u8, 176); }
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v67 as u64) as *mut u8, 176); }
	v73 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v15, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v15, v112);
		v114 = bic_r(v15, v113);
		v115 = any(&v114);
		if v115 {
			v127 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v127);
			v130 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v130);
			v133 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v133);
			v136 = (((v81.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v136);
			v139 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v139);
			v142 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v114, v67, v142);
			v144 = v140.wrapping_add(324u64);
			v145 = (((v144 as u64)) as *const u32).read_unaligned();
			v149 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v145 as u32), v95), splat(3u32 as u32))));
			v152 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v114, v149), 1);
			v154 = cne_r(v152, splat(1610612737u32 as u32));
			v155 = and_r(v114, v154);
			v156 = orr_r(v113, v155);
			v157 = bic_r(v114, v156);
			v158 = any(&v157);
			if v158 {
				'b15: {
					v161 = (((v84 as u64)) as *const u32).read_unaligned();
					v163 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v164 = (((v144 as u64)) as *const u32).read_unaligned();
					v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v95), splat(0u32 as u32))));
					v171 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v157, v168), 1);
					v172 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, splat64(v128 as u64), v171, splat(v161 as u32));
					v173 = ia766c9e9a1cbab0e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161);
					v174 = i6d30cfdcc7677d7f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161, v163);
					v175 = fla(cx.fp as u64 + 22784, 48);
					v176 = v81.wrapping_add(56u64);
					v177 = (((v176 as u64)) as *const u32).read_unaligned();
					v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v67, v177);
					v180 = (((v81.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v181 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v67, v180);
					v182 = fla(cx.fp as u64 + 24320, 48);
					v184 = splat(if ((v178 == v178)) { u32::MAX } else { 0 });
					v185 = bic_r(v157, v184);
					v187 = splat(if ((v181 == v181)) { u32::MAX } else { 0 });
					v188 = bic_r(v157, v187);
					v189 = orr_r(v185, v188);
					v190 = any(&v189);
					if v190 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v81, splat64(v178 as u64), splat64(v181 as u64), 5u32, v163, 2u32);
						v194 = fla(cx.fp as u64 + 31232, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 31232), iota(0), 48), &v157, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, v81, v178, v181, 5u32, v163, 2u32);
						v198 = (cx.fp as u64 + 31232);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v198 as u64); 8], &v157, 48);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v157, 48);
					v203 = cne_r(v173, splat(4294967295u32 as u32));
					v204 = and_r(v157, v203);
					v205 = bic_r(v157, v203);
					v206 = any(&v204);
					if v206 {
						'b21: {
							v208 = i588b714ad7366d8e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v204, splat64(v67 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), v175, splat64(v140 as u64), splat64(v143 as u64), v95, v172, v174, v161, v163);
							v209 = add_r(v172, splat(8u32 as u32));
							v212 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v204, v209), 1);
							v213 = ib55d8ca7fc11f7f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v204, splat64(v67 as u64), splat64(v137 as u64), splat64(v143 as u64), v208, v212, v173);
							v214 = mul_r(splat(4u32 as u32), v208);
							v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v214, splat(1u32 as u32))));
							v220 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v204, v217), 1);
							v223 = add64(v213, sx64(v220));
							v225 = lt64s(v223, splat64((0i64 as i64) as u64));
							v226 = and_r(v204, v225);
							v227 = any(&v226);
							if v227 {
								v232 = (((v176 as u64)) as *const u32).read_unaligned();
								v233 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v226, v67, v232);
								{ let a = [(v233.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v226); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
								v236 = v92.wrapping_add(360u64);
								(((v236 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v239 = orr_r(v156, v226);
								v242 = v239;
								break 'b21;
							} else {
								v242 = v156;
								break 'b21;
							}
						}
						v243 = bic_r(v204, v242);
						v244 = any(&v243);
						if v244 {
							v248 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v214, splat(2u32 as u32))));
							v250 = add64(splat64(v143 as u64), cat_w(v248, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v248); stj_u32(v243, (lo::<2, 4>(v213)), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v253 = eq64(v213, splat64((0i64 as i64) as u64));
							v254 = eq64(v223, splat64((0i64 as i64) as u64));
							v255 = and_r(v253, splat(1));
							v258 = ceq_r(v255, and_r(v254, splat(1)));
							v259 = and_r(v243, v258);
							v260 = any(&v259);
							if v260 {
								v263 = (((v144 as u64)) as *const u32).read_unaligned();
								v267 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v263 as u32), v95), splat(3u32 as u32))));
								{ let i = words2(v267); stj_u32(v259, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v140 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b20;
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
				v230 = any(&v205);
				if v230 {
					'b30: {
						v273 = (((v144 as u64)) as *const u32).read_unaligned();
						v277 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v273 as u32), v95), splat(2u32 as u32))));
						v280 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v205, v277), 1);
						v282 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v280.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v283 = v282;
						v284 = and_r(v205, v283);
						v285 = any(&v284);
						if v285 {
							v288 = if56df3674ff24be6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v284, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161);
							v290 = bsl_r(v284, cne_r(v288, splat(4294967295u32 as u32)), v282);
							v293 = v290;
							break 'b30;
						} else {
							v293 = v282;
							break 'b30;
						}
					}
					v294 = v293;
					v295 = and_r(v205, v294);
					v296 = any(&v295);
					if v296 {
						'b37: {
							v298 = if56df3674ff24be6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v295, splat64(v128 as u64), splat64(v137 as u64), splat64(v140 as u64), v95, v161);
							v299 = and_r(v174, splat(2147483647u32 as u32));
							v300 = i588b714ad7366d8e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v295, splat64(v67 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), v175, splat64(v140 as u64), splat64(v143 as u64), v95, v172, v299, v161, v163);
							v301 = cne_r(v300, splat(4294967295u32 as u32));
							v303 = add_r(splat(v163.wrapping_mul(8u32) as u32), v299);
							v305 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v308 = add_r(add_r(splat(v305 as u32), mul_r(splat(128u32 as u32), v303)), splat(8u32 as u32));
							v311 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v295, v308), 1);
							v312 = cne_r(v311, splat(0u32 as u32));
							v313 = v312;
							v314 = and_r(v295, v313);
							v315 = fla(cx.fp as u64 + 22816, 48);
							v316 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
							v319 = and_r(v312, cne_r(v316, splat(0u32 as u32)));
							v320 = and_r(v295, v319);
							v321 = any(&v320);
							if v321 {
								'b38: {
									v324 = i588b714ad7366d8e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v320, splat64(v67 as u64), splat64(v128 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), v175, splat64(v140 as u64), splat64(v143 as u64), v95, v172, v174, v161, v163);
									v325 = add_r(v172, splat(8u32 as u32));
									v328 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v320, v325), 1);
									v329 = fla(cx.fp as u64 + 28160, 176);
									cpy(at((cx.fp as u64 + 28160), iota(0), 176), [(v67 as u64); 8], &v320, 176);
									v331 = mul_r(splat(8u32 as u32), v298);
									v334 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v331, splat(2u32 as u32))));
									v336 = add64(splat64(v137 as u64), cat_w(v334, R([vdupq_n_u32(0); 2])));
									v337 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v320, v334), 1);
									v338 = i22b46bcbd4c282c1(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v320, v329, splat64(v143 as u64), v324, v328, v337);
									v342 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v324), splat(2u32 as u32))));
									v345 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v320, v342), 1);
									v347 = cat_w(sub_r(splat(4294967295u32 as u32), v345), R([vdupq_n_u32(0); 2]));
									v348 = ceq_r(v338, splat(4294967295u32 as u32));
									v349 = v348;
									v350 = bic_r(v320, v349);
									v351 = any(&v350);
									if v351 {
										v360 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v350, v334), 1);
										v363 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v331, splat(1u32 as u32))));
										v366 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v350, v363), 1);
										v368 = i5c76404f53f9ad08(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v350, v67, v360, v338, sub_r(v366, splat(1u32 as u32)));
										v370 = bsl_r(v350, lt64s(v368, v347), v348);
										v373 = v370;
										break 'b38;
									} else {
										v373 = v348;
										break 'b38;
									}
								}
								v374 = bsl_r(v320, v373, splat(if false { u32::MAX } else { 0 }));
								v354 = v374;
								break 'b37;
							} else {
								v354 = splat(if false { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v356 = orr_r(v301, v354);
						v357 = and_r(v295, v356);
						v358 = any(&v357);
						if v358 {
							v376 = (((v144 as u64)) as *const u32).read_unaligned();
							v380 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v376 as u32), v95), splat(3u32 as u32))));
							{ let i = words2(v380); stj_u32(v357, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v140 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ord_place`, called.
pub(super) unsafe fn ib14ec5255c425d83(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v66: R<2>;
	let mut v71: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v100: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v75: R<2>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = a4.wrapping_mul(16u32);
			v19 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v17 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v17 as u32));
			v21 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
			v23 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
			v26 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v23), 1);
			v28 = add_r(v19, sub_r(a5, v21));
			v31 = clt_r(sub_r(splat(a3 as u32), v19), splat(v17 as u32));
			v32 = bic_r(v0, v31);
			v34 = bsl_r(v32, add_r(v19, splat(v17 as u32)), splat(a3 as u32));
			(v40, v41, v42) = (v0, v19, v28);
			'l3: loop {
				v43 = any(&v40);
				if v43 {
					v46 = clt_r(v41, v34);
					v47 = and_r(v40, v46);
					v48 = any(&v47);
					if v48 {
						'b12: {
							v52 = ceq_r(v41, v21);
							v53 = and_r(v47, v52);
							v54 = bic_r(v47, v53);
							v55 = any(&v54);
							if v55 {
								v60 = clt_r(sub_r(v34, v41), splat(a4 as u32));
								v61 = bic_r(v54, v60);
								v63 = bsl_r(v61, add_r(v41, splat(a4 as u32)), v34);
								(v68, v69, v70) = (v54, v41, v63);
								'l11: loop {
									'b19: {
										v71 = any(&v68);
										if v71 {
											v78 = clt_r(v69, v70);
											v79 = and_r(v68, v78);
											v80 = any(&v79);
											if v80 {
												v84 = R(core::array::from_fn(|r| vshlq_u32(add_r(v69, v70).0[r], vdupq_n_s32(-1))));
												v86 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v84));
												v89 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v79, v86), 1);
												v90 = ia29835299b463c20(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v79, a0, v89, v26);
												v91 = v90;
												v92 = and_r(v79, v91);
												v93 = bic_r(v79, v91);
												v95 = bsl_r(v92, add_r(v84, splat(1u32 as u32)), v69);
												v96 = bsl_r(v93, v84, v70);
												(v68, v69, v70) = (v79, v95, v96);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v75 = bsl_r(v54, add_r(v42, sub_r(v69, v41)), v42);
									v66 = v75;
									break 'b12;
								}
							} else {
								v66 = v42;
								break 'b12;
							}
						}
						if v48 {
							v100 = bsl_r(v47, add_r(v41, splat(a4 as u32)), v41);
							(v40, v41, v42) = (v47, v100, v66);
							continue 'l3;
						} else {
							v38 = v66;
							break 'b4;
						}
					} else {
						v38 = v42;
						break 'b4;
					}
				} else {
					v38 = v42;
					break 'b4;
				}
			}
		} else {
			v36 = ifb4f30485f89c984(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2, a3, a4, a5);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}

/// `fx_own`, called.
pub(super) unsafe fn ib160fce2ee2013d5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `wv_own_set_chain`, called.
pub(super) unsafe fn ib174b33bd2042f43(cx: Cx, k: R<2>, a0: u64) -> bool {
	let mut v3: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i434e77a1a391f423(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = ib160fce2ee2013d5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `merge_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn ib1817233ae20a062(cx: Cx) {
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
	i34ccade84ebf08e4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `i128_sub`, called.
pub(super) unsafe fn ib1e89630b36be985(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v29: R<4>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 1024, 16);
	v7 = lda_u64(a0, v0);
	v8 = lda_u64(a1, v0);
	{ let i = words2(iota(0)); stj_u64(v0, sub64(v7, v8), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v11 = fla(cx.fp as u64 + 1032, 16);
	v13 = lda_u64(add64(a0, splat64(8u64 as u64)), v0);
	v14 = v13;
	v16 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v18 = sub64(v14, v16);
	v19 = lda_u64(a0, v0);
	v20 = lda_u64(a1, v0);
	v22 = lt64(v19, v20);
	v23 = bic_r(v0, v22);
	{ let i = words2(iota(0)); stj_u64(v0, sub64(v18, cat_w(bsl_r(v23, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn ib1f7cf0cd19d3015(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v48: R<4>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ieda640e9c86ea1a8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i90e7d84e5feaf9aa(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i0b12af8cc09235ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `runs_same`, called.
pub(super) unsafe fn ib1f9e8bcd9d463a8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v22: R<2>;
	let mut v43: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = false;
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(v14, v15, v16, v17) = (v3, splat(0u32 as u32), splat(if v10 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(v12 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a1, v15);
					v32 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, splat64(a0 as u64), a2, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `merge_encruns_inner`, called.
pub(super) unsafe fn ib21094b9b79840f3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<4>;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v184: R<4>;
	let mut v188: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73728);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 38144, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 41472, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v95, 104);
				v166 = fla(cx.fp as u64 + 44800, 360);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					i31a07c89d030b6c1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				} else {
					id6fb7d4026ccd2f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v150, v167, v136, v176);
					v188 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v95, 360);
					break 'b19;
				}
			}
			i9cd9846b431047b3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v166, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `po_free`, called.
pub(super) unsafe fn ib2137c765eaed384(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v30: R<2>;
	let mut v39: R<4>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v31: R<2>;
	let mut v50: R<2>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v19 = i08220912895d0ddb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
			(v25, v26, v27) = (v1, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v28 = any(&v25);
					if v28 {
						v34 = clt_r(v26, v19);
						v35 = and_r(v25, v34);
						v36 = any(&v35);
						if v36 {
							v39 = fla(cx.fp as u64 + 9984, 8);
							{ let i = words2(iota(0)); stj_u64(v35, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v41 = (words2(v26)[first(&v35)] as u32);
							v42 = i1ed3d6c7ead5a5ac(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v35, a0, a1, a2, v41, v39);
							v44 = ceq_r(v42, splat(6u32 as u32));
							v45 = and_r(v35, v44);
							v46 = bsl_r(v45, splat(1u32 as u32), v27);
							if v36 {
								v50 = bsl_r(v35, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27) = (v35, v50, v46);
								continue 'l3;
							} else {
								v30 = v46;
								break 'b9;
							}
						} else {
							v30 = v27;
							break 'b9;
						}
					} else {
						v30 = v27;
						break 'b9;
					}
				}
				v31 = cne_r(v30, splat(0u32 as u32));
				v23 = v31;
				break 'b4;
			}
		} else {
			v21 = ic9d1000a90032f4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, a2);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `po_arity`, called.
pub(super) unsafe fn ib23190924cb69a87(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = i42210352887f9cb8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, a2);
	v16 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 2u32);
	v17 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v0, a0, v14, v15, 3u32);
	v18 = ia4ab79efff543825(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, v10, v12, v16, v17);
	return v18;
}

