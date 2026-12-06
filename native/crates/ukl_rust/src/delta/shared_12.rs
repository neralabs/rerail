//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `cache_open_open_items_inner`, called.
pub(super) unsafe fn i25f4224d4a726ef4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `wave_filter_count_inner`, called.
pub(super) unsafe fn i26038c1d4bc17d25(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = if66e40041b6a9ec0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i14c1448e0c9a08b0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = i55a4147d6721abce(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 5u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_arg`, called.
pub(super) unsafe fn i26130cf02a1405c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v45: R<4>;
	let mut v48: u32;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v112: R<4>;
	let mut v116: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v138: R<4>;
	let mut v142: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(8192), 368);
					v34 = lda_u32(v21, v26);
					v35 = fla((cx.fp as u64).wrapping_add(19968), 368);
					v36 = (l64(a0)[first(&v26) & 7] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words2(v34)[first(&v26) & 7] as u32);
						i86cec2aef3dffb70(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla((cx.fp as u64).wrapping_add(63488), 368);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v26, 368);
						break 'b8;
					} else {
						v48 = (words2(v34)[first(&v26) & 7] as u32);
						i16fc5ea172d86596(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla((cx.fp as u64).wrapping_add(63488), 368);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v26, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v26, 368);
				v54 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, a0, v73, v57);
									v75 = fla((cx.fp as u64).wrapping_add(39168), 80);
									v76 = (l64(a0)[first(&v69) & 7] as u64);
									v78 = eq64(a0, splat64(v76 as u64));
									v79 = bic_r(v69, v78);
									v80 = any(&v79);
									if v80 {
										i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, a0, v74);
										v84 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v69, 80);
										break 'b17;
									} else {
										ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, v76, v74);
										v88 = fla((cx.fp as u64).wrapping_add(51200), 80);
										cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v69, 80);
										break 'b17;
									}
								}
								'b22: {
									v91 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v69, v75, v57, splat(2u32 as u32));
									v92 = eq64(v91, a3);
									v93 = v92;
									v94 = and_r(v69, v93);
									v95 = any(&v94);
									if v95 {
										'b23: {
											v97 = lda_u32(v21, v94);
											v98 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, a0, v97, v57);
											v99 = (l64(a0)[first(&v94) & 7] as u64);
											v101 = eq64(a0, splat64(v99 as u64));
											v102 = bic_r(v94, v101);
											v103 = any(&v102);
											if v103 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, a0, v98);
												v112 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v94, 80);
												break 'b23;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, v99, v98);
												v116 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v94, 80);
												break 'b23;
											}
										}
										v119 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v94, v75, v57, splat(3u32 as u32));
										v121 = bsl_r(v94, eq64(v119, a4), v92);
										v106 = v121;
										break 'b22;
									} else {
										v106 = v92;
										break 'b22;
									}
								}
								'b28: {
									v107 = v106;
									v108 = and_r(v69, v107);
									v109 = any(&v108);
									if v109 {
										'b29: {
											v123 = lda_u32(v21, v108);
											v124 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, a0, v123, v57);
											v125 = (l64(a0)[first(&v108) & 7] as u64);
											v127 = eq64(a0, splat64(v125 as u64));
											v128 = bic_r(v108, v127);
											v129 = any(&v128);
											if v129 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, a0, v124);
												v138 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v108, 80);
												break 'b29;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, v125, v124);
												v142 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v108, 80);
												break 'b29;
											}
										}
										v145 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v108, v75, v57, splat(4u32 as u32));
										v147 = bsl_r(v108, eq64(v145, a5), v106);
										v132 = v147;
										break 'b28;
									} else {
										v132 = v106;
										break 'b28;
									}
								}
								'b34: {
									v133 = v132;
									v134 = and_r(v69, v133);
									v135 = any(&v134);
									if v135 {
										'b35: {
											v149 = lda_u32(v21, v134);
											v150 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, a0, v149, v57);
											v151 = (l64(a0)[first(&v134) & 7] as u64);
											v153 = eq64(a0, splat64(v151 as u64));
											v154 = bic_r(v134, v153);
											v155 = any(&v154);
											if v155 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, a0, v150);
												v164 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v134, 80);
												break 'b35;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, v151, v150);
												v168 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v134, 80);
												break 'b35;
											}
										}
										v171 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v134, v75, v57, splat(5u32 as u32));
										v173 = bsl_r(v134, (lo::<2, 4>(v171)), v58);
										v174 = orr_r(v59, v134);
										(v158, v159) = (v174, v173);
										break 'b34;
									} else {
										(v158, v159) = (v59, v58);
										break 'b34;
									}
								}
								v160 = bic_r(v69, v158);
								v161 = any(&v160);
								if v161 {
									v176 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v160, v33);
									v177 = bsl_r(v160, v176, v57);
									(v56, v57, v58, v59) = (v160, v177, v159, v158);
									continue 'l9;
								} else {
									(v62, v63) = (v158, v159);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i05a2a09592260e5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `rr_view`, called.
pub(super) unsafe fn i265d843bc3e3371d(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v24: R<2>;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v47 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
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
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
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
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v47;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `rr_child`, called.
pub(super) unsafe fn i267278803e6458b2(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v12, v13, v14, splat(a1 as u32));
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i3963511205a7b8f7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v30, a0, v18);
					v39 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ia17ea73a029a856b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v43, a0, splat(a1 as u32), v18);
						v48 = bsl_r(v43, v47, v18);
						(v17, v18, v19, v20) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `ranged_get`, called.
pub(super) unsafe fn i26cc3a1286056a44(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: u32;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v64 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `room_of_room_of`'s chunk of every lane.
pub(super) unsafe fn i26dd5254f9b52ec3(cx: Cx) {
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
	i422fa9955fd1c7d6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_rel_group`, called.
pub(super) unsafe fn i26df07c3fba1f1ee(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `cache_index_room`, called.
pub(super) unsafe fn i275aaaae5514b05e(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `wv_count_before`, called.
pub(super) unsafe fn i2765d059cf94d7a7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = icfd17decc69e4023(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v19, v20);
			v27 = fla((cx.fp as u64).wrapping_add(14592), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v23, 80);
			v31 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v23, v27, v20, a4);
			v32 = bsl_w(v23, v31, splat64((0i64 as i64) as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v35;
}

/// `clif_col_at`, called.
pub(super) unsafe fn i2766760ec2d9aa66(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: u64;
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
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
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

/// `replace_rows_replace_inner`, called.
pub(super) unsafe fn i27931b923fc370be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			id9c398bf59b97a5c(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `wave_source_count_inner`, called.
pub(super) unsafe fn i27a9dacb0ca02af4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = if66e40041b6a9ec0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 1u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i14c1448e0c9a08b0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = i55a4147d6721abce(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 1u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(268435456u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `seq_b`, called.
pub(super) unsafe fn i27c835b3d50b7b0e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	v0 = k;
	v17 = fla((cx.fp as u64).wrapping_add(3840), 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64).wrapping_add(3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(3844), 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(3848), 32);
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(3852), 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3856), 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3860), 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64).wrapping_add(3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(3864), 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(3868), 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(3840), &v0, 32);
	return ;
}

/// `probe_bound`, called.
pub(super) unsafe fn i27f9d24d519027a5(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v12: R<2>;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v86: u64;
	let mut v94: R<4>;
	let mut v97: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: bool;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: i64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v139: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v141: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v142: R<2>;
	let mut v218: u32;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v223: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v175: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v230: bool;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v258: u64;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v232: u32;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v274: R<2>;
	let mut v289: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v339: R<4>;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<4>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v291: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v354: bool;
	let mut v314: bool;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v356: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v366: u32;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v383: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: u32;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<4>;
	let mut v443: R<4>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v392: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v385: R<2>;
	let mut v457: R<4>;
	let mut v459: u64;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v472: R<2>;
	let mut v400: R<4>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: u64;
	let mut v414: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v482: R<4>;
	let mut v483: i64;
	let mut v484: R<4>;
	let mut v485: u64;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v418: R<2>;
	let mut v422: u32;
	let mut v423: u32;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v493: R<4>;
	let mut v497: R<4>;
	let mut v510: bool;
	let mut v501: R<4>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v512: R<2>;
	let mut v431: R<2>;
	let mut v528: u32;
	let mut v529: R<4>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: u32;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v545: bool;
	let mut v554: u32;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v547: R<2>;
	let mut v562: R<4>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v569: u64;
	let mut v576: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v580: R<2>;
	let mut v585: R<2>;
	let mut v601: u32;
	let mut v594: R<4>;
	let mut v587: R<4>;
	let mut v588: u32;
	let mut v595: R<4>;
	let mut v596: u32;
	let mut v597: R<4>;
	let mut v599: R<2>;
	let mut v617: R<2>;
	let mut v589: R<4>;
	let mut v590: i64;
	let mut v592: R<4>;
	let mut v607: u32;
	let mut v610: u32;
	v12 = k;
	v31 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v33, v34, v35) = (v12, splat(v31 as u32), splat(0u32 as u32));
	'l1: loop {
		v36 = any(&v33);
		if v36 {
			v39 = cne_r(v34, splat(4294967295u32 as u32));
			v40 = and_r(v33, v39);
			v41 = any(&v40);
			if v41 {
				v44 = fla((cx.fp as u64).wrapping_add(768), 80);
				v45 = fla((cx.fp as u64).wrapping_add(3328), 80);
				ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v40, a0, v34);
				v47 = fla((cx.fp as u64).wrapping_add(17920), 80);
				cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v40, 80);
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v40, 80);
				v50 = fla((cx.fp as u64).wrapping_add(816), 80);
				v51 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
				v52 = fla((cx.fp as u64).wrapping_add(812), 80);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
				v54 = sub_r(v51, v53);
				v55 = fla((cx.fp as u64).wrapping_add(820), 80);
				v56 = ld_u32(((cx.fp as u64).wrapping_add(820)) as *const u8, iota(0), 80);
				v57 = bsl_r(v40, v56, v34);
				v58 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64).wrapping_add(768), iota(0), 80); core::ptr::copy(f[first(&v40) & 7] as *const u8, (v58 as u64) as *mut u8, 80); }
				v61 = ceq_r(v54, splat(0u32 as u32));
				v62 = and_r(v40, v61);
				v63 = bic_r(v40, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v67 = fla((cx.fp as u64).wrapping_add(832), 80);
						v68 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v69 = v68;
						v70 = and_r(v63, v69);
						v71 = any(&v70);
						if v71 {
							'b13: {
								v74 = a0.wrapping_add(304u64);
								v75 = (((v74 as u64)) as *const u32).read_unaligned();
								if ((v75 != 0u32)) {
									v84 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
									v86 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v94 = lda_u64(add64(v84, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v86.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v70);
									v97 = v94;
									break 'b13;
								} else {
									v97 = splat64(0u64 as u64);
									break 'b13;
								}
							}
							v99 = eq64(v97, splat64(0u64 as u64));
							v100 = and_r(v70, v99);
							v102 = bsl_r(v100, add_r(v35, v54), v35);
							v103 = orr_r(v62, v100);
							v104 = bic_r(v70, v103);
							v105 = any(&v104);
							if v105 {
								v107 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v109 = lda_u32(add64(v107, splat64(632u64 as u64)), v104);
								v111 = v97;
								v118 = mul64(shr64(add64(add64(v111, mul64(splat64(4u64 as u64), add64(cat_w(v109, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v119 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
								v120 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v104, a0, 0u32);
								v133 = lda_u32(add64(v119, add64(v97, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v120 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v109)), R([vdupq_n_u32(0); 2])))), v104);
								(v136, v137, v138) = (v104, v133, v102);
								'l20: loop {
									'b28: {
										v139 = any(&v136);
										if v139 {
											v145 = cne_r(v137, splat(0u32 as u32));
											v146 = and_r(v136, v145);
											v147 = any(&v146);
											if v147 {
												'b35: {
													v150 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v152 = sub_r(add_r(v150, v137), splat(1u32 as u32));
													v153 = (((v74 as u64)) as *const u32).read_unaligned();
													v154 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v146, splat64(a0 as u64), v44, v152, splat(v153 as u32));
													v155 = ceq_r(v154, splat((0i64 as i32) as u32));
													v156 = v155;
													v157 = and_r(v146, v156);
													v158 = any(&v157);
													if v158 {
														v161 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
														v164 = i06826691a225498a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v157, splat64(a0 as u64), v44, sub_r(add_r(v161, v137), splat(1u32 as u32)));
														v166 = bsl_r(v157, ceq_r(v164, R([vdupq_n_u32(0); 2])), v155);
														v169 = v166;
														break 'b35;
													} else {
														v169 = v155;
														break 'b35;
													}
												}
												v170 = v169;
												v171 = and_r(v146, v170);
												v173 = bsl_r(v171, add_r(v138, splat(1u32 as u32)), v138);
												if v147 {
													v175 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
													v182 = lda_u32(add64(v175, add64(v118, cat_w(mul_r(splat(4u32 as u32), sub_r(v137, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v146);
													v183 = bsl_r(v146, v182, v137);
													(v136, v137, v138) = (v146, v183, v173);
													continue 'l20;
												} else {
													v141 = v173;
													break 'b28;
												}
											} else {
												v141 = v138;
												break 'b28;
											}
										} else {
											v141 = v138;
											break 'b28;
										}
									}
									v142 = orr_r(v103, v104);
									(v79, v80) = (v142, v141);
									break 'b12;
								}
							} else {
								(v79, v80) = (v103, v102);
								break 'b12;
							}
						} else {
							(v79, v80) = (v62, v35);
							break 'b12;
						}
					}
					v81 = bic_r(v63, v79);
					v82 = any(&v81);
					if v82 {
						'b21: {
							v186 = a0.wrapping_add(304u64);
							v187 = (((v186 as u64)) as *const u32).read_unaligned();
							v188 = (v187 != 0u32);
							if v188 {
								v191 = ia9f6f4cef8dd5b28(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v81, a0, v34);
								v193 = bsl_r(v81, ceq_r(v191, R([vdupq_n_u32(0); 2])), splat(if v188 { u32::MAX } else { 0 }));
								v196 = v193;
								break 'b21;
							} else {
								v196 = splat(if v188 { u32::MAX } else { 0 });
								break 'b21;
							}
						}
						v197 = v196;
						v198 = and_r(v81, v197);
						v199 = orr_r(v79, v198);
						v200 = bic_r(v81, v199);
						v201 = any(&v200);
						if v201 {
							v203 = ic8e0b9254de75a89(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v200, splat64(a0 as u64), v44);
							v204 = v203;
							v205 = and_r(v200, v204);
							v206 = a0.wrapping_add(332u64);
							v207 = (((base_on(&v205, (v206 as u64)) as u64)) as *const u32).read_unaligned();
							v208 = a0.wrapping_add(328u64);
							v209 = (((base_on(&v205, (v208 as u64)) as u64)) as *const u32).read_unaligned();
							v212 = bsl_r(v205, add_r(v80, splat(v207.wrapping_sub(v209) as u32)), v80);
							v213 = orr_r(v199, v205);
							v214 = bic_r(v200, v213);
							v215 = any(&v214);
							if v215 {
								v218 = (((v186 as u64)) as *const u32).read_unaligned();
								if ((v218 == 0u32)) {
									v223 = bsl_r(v214, add_r(v212, v54), v212);
									(v33, v34, v35) = (v40, v57, v223);
									continue 'l1;
								} else {
									if v215 {
										(v228, v229) = (v214, splat(0u32 as u32));
										'l40: loop {
											'b45: {
												v230 = any(&v228);
												if v230 {
													'b46: {
														v238 = (((v186 as u64)) as *const u32).read_unaligned();
														v239 = clt_r(v229, splat(v238 as u32));
														v240 = v239;
														v241 = and_r(v228, v240);
														v242 = fla((cx.fp as u64).wrapping_add(824), 80);
														v243 = ld_u32(((cx.fp as u64).wrapping_add(824)) as *const u8, iota(0), 80);
														v245 = and_r(v239, clt_r(v229, v243));
														v246 = v245;
														v247 = and_r(v228, v246);
														v248 = any(&v247);
														if v248 {
															v251 = fla((cx.fp as u64).wrapping_add(792), 80);
															v252 = ld_u64(((cx.fp as u64).wrapping_add(792)) as *const u8, iota(0), 80);
															v255 = lda_u8(add64(v252, cat_w(v229, R([vdupq_n_u32(0); 2]))), v247);
															v256 = v255;
															v258 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v265 = bsl_r(v247, ceq_r(v256, and_r((lo::<2, 4>(shrv64(splat64(v258 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v229), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v245);
															v268 = v265;
															break 'b46;
														} else {
															v268 = v245;
															break 'b46;
														}
													}
													v269 = v268;
													v270 = and_r(v228, v269);
													v271 = any(&v270);
													if v271 {
														v274 = bsl_r(v270, add_r(v229, splat(1u32 as u32)), v229);
														(v228, v229) = (v270, v274);
														continue 'l40;
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											'b52: {
												v232 = (((v186 as u64)) as *const u32).read_unaligned();
												v234 = ceq_r(v229, splat(v232 as u32));
												v235 = and_r(v214, v234);
												v236 = any(&v235);
												if v236 {
													v277 = ld_u32(((cx.fp as u64).wrapping_add(812)) as *const u8, iota(0), 80);
													v278 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
													(v286, v287, v288) = (v235, v277, v278);
													'l51: loop {
														'b59: {
															v289 = any(&v286);
															if v289 {
																v294 = clt_r(v287, v288);
																v295 = and_r(v286, v294);
																v296 = any(&v295);
																if v296 {
																	v300 = R(core::array::from_fn(|r| vshlq_u32(add_r(v287, v288).0[r], vdupq_n_s32(-1))));
																	v301 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v295, splat64(a0 as u64), v44, v300, v229);
																	v303 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v304 = and_r(v295, v303);
																	v305 = bic_r(v295, v303);
																	v307 = bsl_r(v304, add_r(v300, splat(1u32 as u32)), v287);
																	v308 = bsl_r(v305, v300, v288);
																	(v286, v287, v288) = (v295, v307, v308);
																	continue 'l51;
																} else {
																	break 'b59;
																}
															} else {
																break 'b59;
															}
														}
														v291 = ld_u32(((cx.fp as u64).wrapping_add(816)) as *const u8, iota(0), 80);
														(v311, v312, v313) = (v235, v287, v291);
														'l61: loop {
															'b71: {
																v314 = any(&v311);
																if v314 {
																	v322 = clt_r(v312, v313);
																	v323 = and_r(v311, v322);
																	v324 = any(&v323);
																	if v324 {
																		v328 = R(core::array::from_fn(|r| vshlq_u32(add_r(v312, v313).0[r], vdupq_n_s32(-1))));
																		v329 = i9b6d21aad25f8d32(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v323, splat64(a0 as u64), v44, v328, v229);
																		v331 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v329.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v332 = and_r(v323, v331);
																		v333 = bic_r(v323, v331);
																		v335 = bsl_r(v332, add_r(v328, splat(1u32 as u32)), v312);
																		v336 = bsl_r(v333, v328, v313);
																		(v311, v312, v313) = (v323, v335, v336);
																		continue 'l61;
																	} else {
																		break 'b71;
																	}
																} else {
																	break 'b71;
																}
															}
															v318 = bsl_r(v235, add_r(v212, sub_r(v312, v287)), v212);
															v319 = orr_r(v213, v235);
															(v281, v282) = (v319, v318);
															break 'b52;
														}
													}
												} else {
													(v281, v282) = (v213, v212);
													break 'b52;
												}
											}
											v283 = bic_r(v214, v281);
											v284 = any(&v283);
											if v284 {
												v339 = fla((cx.fp as u64).wrapping_add(9216), 80);
												cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
												v341 = fla((cx.fp as u64).wrapping_add(9280), 80);
												v342 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
												v343 = v342;
												v344 = bic_r(v283, v343);
												v345 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
												v347 = lda_u32(add64(v345, splat64(36u64 as u64)), v344);
												v348 = bsl_r(v344, v347, splat(0u32 as u32));
												(v351, v352, v353) = (v283, splat(0u32 as u32), splat(4294967295u32 as u32));
												'l60: loop {
													'b68: {
														v354 = any(&v351);
														if v354 {
															v358 = clt_r(v352, v348);
															v361 = and_r(v358, ceq_r(v353, splat(4294967295u32 as u32)));
															v362 = and_r(v351, v361);
															v363 = any(&v362);
															if v363 {
																v366 = (words2(v352)[first(&v362) & 7] as u32);
																v367 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v362, v44, v366);
																v369 = lda_u32(add64(v367, splat64(4u64 as u64)), v362);
																v370 = ceq_r(v369, splat(2u32 as u32));
																v371 = v370;
																v372 = and_r(v362, v371);
																v374 = lda_u32(add64(v367, splat64(0u64 as u64)), v372);
																v375 = (((base_on(&v372, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																v377 = and_r(v370, cge_r(v374, splat(v375 as u32)));
																(v380, v381, v382) = (v362, splat(0u32 as u32), v377);
																'l72: loop {
																	'b81: {
																		v383 = any(&v380);
																		if v383 {
																			v392 = (((v186 as u64)) as *const u32).read_unaligned();
																			v395 = and_r(clt_r(v381, splat(v392 as u32)), v382);
																			v396 = and_r(v380, v395);
																			v397 = any(&v396);
																			if v397 {
																				v400 = add64(v367, splat64(8u64 as u64));
																				v404 = lda_u16(add64(v400, cat_w(mul_r(splat(2u32 as u32), v381), R([vdupq_n_u32(0); 2]))), v396);
																				v405 = v404;
																				v407 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v414 = bsl_r(v396, ceq_r(v405, and_r((lo::<2, 4>(shrv64(splat64(v407 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v381), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v382);
																				if v397 {
																					v418 = bsl_r(v396, add_r(v381, splat(1u32 as u32)), v381);
																					(v380, v381, v382) = (v396, v418, v414);
																					continue 'l72;
																				} else {
																					v385 = v414;
																					break 'b81;
																				}
																			} else {
																				v385 = v382;
																				break 'b81;
																			}
																		} else {
																			v385 = v382;
																			break 'b81;
																		}
																	}
																	'b92: {
																		v387 = ceq_r(v385, R([vdupq_n_u32(0); 2]));
																		v388 = and_r(v362, v387);
																		v389 = bic_r(v362, v388);
																		v390 = any(&v389);
																		if v390 {
																			i5e65e7ad03410ddc(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v389, splat64(a0 as u64), v367);
																			v422 = (((v206 as u64)) as *const u32).read_unaligned();
																			v423 = (((v208 as u64)) as *const u32).read_unaligned();
																			v425 = bsl_r(v389, splat(v422.wrapping_sub(v423) as u32), v353);
																			v428 = v425;
																			break 'b92;
																		} else {
																			v428 = v353;
																			break 'b92;
																		}
																	}
																	if v363 {
																		v431 = bsl_r(v362, add_r(v352, splat(1u32 as u32)), v352);
																		(v351, v352, v353) = (v362, v431, v428);
																		continue 'l60;
																	} else {
																		v356 = v428;
																		break 'b68;
																	}
																}
															} else {
																v356 = v353;
																break 'b68;
															}
														} else {
															v356 = v353;
															break 'b68;
														}
													}
													if v284 {
														'b84: {
															v434 = ceq_r(v356, splat(4294967295u32 as u32));
															v435 = v434;
															v436 = and_r(v283, v435);
															v437 = (((base_on(&v436, (v186 as u64)) as u64)) as *const u32).read_unaligned();
															v439 = and_r(v434, splat(if ((v437 == 1u32)) { u32::MAX } else { 0 }));
															v440 = v439;
															v441 = and_r(v283, v440);
															v442 = fla((cx.fp as u64).wrapping_add(800), 80);
															v443 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
															v445 = and_r(v439, ne64(v443, splat64(0u64 as u64)));
															v446 = v445;
															v447 = and_r(v283, v446);
															v448 = fla((cx.fp as u64).wrapping_add(808), 80);
															v449 = ld_u32(((cx.fp as u64).wrapping_add(808)) as *const u8, iota(0), 80);
															v452 = and_r(v445, cne_r(v449, splat(2u32 as u32)));
															v453 = and_r(v283, v452);
															v454 = any(&v453);
															if v454 {
																v457 = ld_u64(((cx.fp as u64).wrapping_add(800)) as *const u8, iota(0), 80);
																v459 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v463 = ibe85655c711fee99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v453, v457, splat(((((v459.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
																v465 = v463;
																v467 = ne64(v465, splat64(0u64 as u64));
																v468 = and_r(v453, v467);
																v469 = any(&v468);
																if v469 {
																	'b93: {
																		v482 = fla((cx.fp as u64).wrapping_add(7168), 8);
																		v483 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, a0, 0u32);
																		v484 = fla((cx.fp as u64).wrapping_add(7424), 8);
																		v485 = (l64(v465)[first(&v468) & 7] as u64);
																		v487 = eq64(v465, splat64(v485 as u64));
																		v488 = bic_r(v468, v487);
																		v489 = any(&v488);
																		if v489 {
																			i9068ca621a4b61de(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v465, splat64(v483 as u64));
																			v493 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		} else {
																			iea66201b4a70aec3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v468, v485, splat64(v483 as u64));
																			v497 = fla((cx.fp as u64).wrapping_add(10752), 8);
																			cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v468, 8);
																			break 'b93;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v468, 8);
																	v501 = fla((cx.fp as u64).wrapping_add(7172), 8);
																	v502 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																	v503 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																	v505 = bsl_r(v468, sub_r(v502, v503), v356);
																	v472 = v505;
																	break 'b84;
																} else {
																	v472 = v356;
																	break 'b84;
																}
															} else {
																v472 = v356;
																break 'b84;
															}
														}
														cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v283, 80);
														v474 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v475 = v474;
														v476 = bic_r(v283, v475);
														v477 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v479 = lda_u32(add64(v477, splat64(36u64 as u64)), v476);
														v480 = bsl_r(v476, v479, splat(0u32 as u32));
														(v507, v508, v509) = (v283, splat(0u32 as u32), v472);
														'l91: loop {
															'b100: {
																v510 = any(&v507);
																if v510 {
																	v520 = clt_r(v508, v480);
																	v523 = and_r(v520, ceq_r(v509, splat(4294967295u32 as u32)));
																	v524 = and_r(v507, v523);
																	v525 = any(&v524);
																	if v525 {
																		v528 = (words2(v508)[first(&v524) & 7] as u32);
																		v529 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v524, v44, v528);
																		v531 = lda_u32(add64(v529, splat64(4u64 as u64)), v524);
																		v532 = ceq_r(v531, splat(0u32 as u32));
																		v533 = v532;
																		v534 = and_r(v524, v533);
																		v536 = lda_u32(add64(v529, splat64(0u64 as u64)), v534);
																		v537 = (((base_on(&v534, (v186 as u64)) as u64)) as *const u32).read_unaligned();
																		v539 = and_r(v532, ceq_r(v536, splat(v537 as u32)));
																		(v542, v543, v544) = (v524, splat(0u32 as u32), v539);
																		'l101: loop {
																			'b106: {
																				v545 = any(&v542);
																				if v545 {
																					v554 = (((v186 as u64)) as *const u32).read_unaligned();
																					v557 = and_r(clt_r(v543, splat(v554 as u32)), v544);
																					v558 = and_r(v542, v557);
																					v559 = any(&v558);
																					if v559 {
																						v562 = add64(v529, splat64(8u64 as u64));
																						v566 = lda_u16(add64(v562, cat_w(mul_r(splat(2u32 as u32), v543), R([vdupq_n_u32(0); 2]))), v558);
																						v567 = v566;
																						v569 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v576 = bsl_r(v558, ceq_r(v567, and_r((lo::<2, 4>(shrv64(splat64(v569 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v543), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v544);
																						if v559 {
																							v580 = bsl_r(v558, add_r(v543, splat(1u32 as u32)), v543);
																							(v542, v543, v544) = (v558, v580, v576);
																							continue 'l101;
																						} else {
																							v547 = v576;
																							break 'b106;
																						}
																					} else {
																						v547 = v544;
																						break 'b106;
																					}
																				} else {
																					v547 = v544;
																					break 'b106;
																				}
																			}
																			'b113: {
																				v549 = ceq_r(v547, R([vdupq_n_u32(0); 2]));
																				v550 = and_r(v524, v549);
																				v551 = bic_r(v524, v550);
																				v552 = any(&v551);
																				if v552 {
																					'b116: {
																						if v552 {
																							v601 = (((v186 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v601)) {
																								(v587, v588) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l119: loop {
																									v589 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																									v590 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, a0, v588);
																									v592 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v589, 0u32, v587, splat64(((v590 as u64)) as u64));
																									if v552 {
																										v607 = v588.wrapping_add(1u32);
																										if v552 {
																											v610 = (((v186 as u64)) as *const u32).read_unaligned();
																											if ((v607 < v610)) {
																												(v587, v588) = (v592, v607);
																												continue 'l119;
																											} else {
																												v594 = v592;
																												break 'b116;
																											}
																										} else {
																											v594 = v592;
																											break 'b116;
																										}
																									} else {
																										v594 = v592;
																										break 'b116;
																									}
																								}
																							} else {
																								v594 = splat64(2611923443488327891u64 as u64);
																								break 'b116;
																							}
																						} else {
																							v594 = splat64(2611923443488327891u64 as u64);
																							break 'b116;
																						}
																					}
																					v595 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 80);
																					v596 = (words2(v508)[first(&v551) & 7] as u32);
																					v597 = idb00dafe7dd0e91e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v551, v595, 0u32, v596, v594);
																					v599 = bsl_r(v551, (lo::<2, 4>(v597)), v509);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v509;
																					break 'b113;
																				}
																			}
																			if v525 {
																				v617 = bsl_r(v524, add_r(v508, splat(1u32 as u32)), v508);
																				(v507, v508, v509) = (v524, v617, v585);
																				continue 'l91;
																			} else {
																				v512 = v585;
																				break 'b100;
																			}
																		}
																	} else {
																		v512 = v509;
																		break 'b100;
																	}
																} else {
																	v512 = v509;
																	break 'b100;
																}
															}
															v514 = ceq_r(v512, splat(4294967295u32 as u32));
															v515 = bic_r(v283, v514);
															v518 = bsl_r(v283, add_r(v282, bsl_r(v515, v512, v54)), v282);
															(v33, v34, v35) = (v40, v57, v518);
															continue 'l1;
														}
													} else {
														(v33, v34, v35) = (v40, v57, v282);
														continue 'l1;
													}
												}
											} else {
												(v33, v34, v35) = (v40, v57, v282);
												continue 'l1;
											}
										}
									} else {
										(v33, v34, v35) = (v40, v57, v212);
										continue 'l1;
									}
								}
							} else {
								(v33, v34, v35) = (v40, v57, v212);
								continue 'l1;
							}
						} else {
							(v33, v34, v35) = (v40, v57, v80);
							continue 'l1;
						}
					} else {
						(v33, v34, v35) = (v40, v57, v80);
						continue 'l1;
					}
				} else {
					(v33, v34, v35) = (v40, v57, v35);
					continue 'l1;
				}
			} else {
				return v35;
			}
		} else {
			return v35;
		}
	}
}

/// `k0_free_count`, called.
pub(super) unsafe fn i2811403eeb556e3d(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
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

/// `same_key`, called.
pub(super) unsafe fn i281e41c2fa208785(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: R<2>) -> R<2> {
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
				v27 = clt_r(v16, splat(a2 as u32));
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v36 = and_r((lo::<2, 4>(shrv64(splat64(a1 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v16), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32));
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

/// `ic_lower_bound`, called.
pub(super) unsafe fn i282f60a35053db8f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i3c4f8265be5a379c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `ch_sk`, called.
pub(super) unsafe fn i2872d1cc411a3188(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v12 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v13 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v12, a1);
				v14 = fla((cx.fp as u64).wrapping_add(14080), 80);
				if v9 {
					i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
					v21 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				} else {
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v5, v13);
					v25 = fla((cx.fp as u64).wrapping_add(26112), 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
					break 'b6;
				}
			}
			v28 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v14, a1, splat(2u32 as u32));
			v18 = v28;
			break 'b5;
		} else {
			v16 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `merge_count`'s chunk of every lane.
pub(super) unsafe fn i2904751ebaa83e3c(cx: Cx) {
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
	i0b89884e8465d22e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

