//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_xpasses_items_inner`, called.
pub(super) unsafe fn i402e52e18210de0f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = icb3a924709618719(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `consolidate_ranges_items_inner`, called.
pub(super) unsafe fn i40328333157c18c3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i1dc418b862fe7542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i672cfcbee3de5839(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_map_set`, called.
pub(super) unsafe fn i40366b1d62a96d8f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v65: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	v2 = k;
	v14 = 0u32;
	v16 = R([vdupq_n_u32(0); 2]);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v24 = (((v22.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
	v25 = v24.wrapping_sub(1u32);
	v26 = i6cfb881123c68b45(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
	v27 = and_r(v26, splat(v25 as u32));
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v27, splat(v14 as u32), v16, splat(v14 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v38 = cle_r(v30, splat(v25 as u32));
			v39 = and_r(v29, v38);
			v40 = any(&v39);
			if v40 {
				'b10: {
					v43 = a3.wrapping_add(328u64);
					v44 = mul_r(splat(4u32 as u32), v31);
					v46 = add64(splat64(v43 as u64), cat_w(v44, R([vdupq_n_u32(0); 2])));
					v47 = a7;
					v48 = and_r(v39, v47);
					v49 = bic_r(v39, v47);
					v50 = any(&v48);
					if v50 {
						'b11: {
							v53 = { let a = at(0u64.wrapping_add((v43 as u64)), v44, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v54 = bsl_r(v48, v53, v32);
							v57 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v58 = v57;
							v59 = and_r(v48, v58);
							v60 = any(&v59);
							if v60 {
								v67 = i6c9c75a1291c11bb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v59, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v54, splat64(a5 as u64), a6);
								v68 = bsl_r(v59, v67, v57);
								v71 = v68;
								break 'b11;
							} else {
								v71 = v57;
								break 'b11;
							}
						}
						v72 = v71;
						v73 = and_r(v48, v72);
						v74 = any(&v73);
						if v74 {
							{ let a = at(0u64.wrapping_add((v43 as u64)), v44, 1); let xs = words2(a8); let ys = [0; 8]; let b = bits(&v73); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v77 = orr_r(v33, v73);
							(v63, v64) = (v77, v54);
							break 'b10;
						} else {
							(v63, v64) = (v33, v54);
							break 'b10;
						}
					} else {
						(v63, v64) = (v33, v32);
						break 'b10;
					}
				}
				'b16: {
					v65 = any(&v49);
					if v65 {
						v80 = { let a = at(0u64.wrapping_add((v43 as u64)), v44, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); let b = bits(&v49); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v81 = bsl_r(v49, v80, v34);
						v83 = ceq_r(v81, splat(4294967295u32 as u32));
						v84 = and_r(v49, v83);
						v85 = bic_r(v49, v84);
						v86 = bic_r(v85, v63);
						v88 = ceq_r(v81, splat(0u32 as u32));
						v89 = and_r(v86, v88);
						v90 = orr_r(v63, v89);
						(v93, v94, v95) = (v84, v90, v81);
						break 'b16;
					} else {
						(v93, v94, v95) = (v16, v63, v34);
						break 'b16;
					}
				}
				v96 = bic_r(v39, v93);
				v97 = bic_r(v96, v94);
				v100 = bsl_r(v97, and_r(add_r(v31, splat(1u32 as u32)), splat(v25 as u32)), v31);
				v101 = bic_r(v39, v94);
				v102 = any(&v101);
				if v102 {
					v105 = bsl_r(v101, add_r(v30, splat(1u32 as u32)), v30);
					(v29, v30, v31, v32, v33, v34) = (v101, v105, v100, v64, v94, v95);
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

/// `chains_names_items`'s chunk of every lane.
pub(super) unsafe fn i404e4b4d1d2ececa(cx: Cx) {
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
	ia9112ec4e373aaa3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_count_items_inner`, called.
pub(super) unsafe fn i406132ab7b4f4e9a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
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
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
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
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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

/// `po_kf`, called.
pub(super) unsafe fn i40647a2498950aec(cx: Cx, k: R<2>, a0: u64, a1: u64) {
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
		v30 = (cx.fp as u64 + 8448);
		{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 176); }
		v32 = (cx.fp as u64 + 8624);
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
		v40 = (cx.fp as u64 + 8628);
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
		v48 = (cx.fp as u64 + 8632);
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
		v56 = (cx.fp as u64 + 8636);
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
		v64 = (cx.fp as u64 + 8640);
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
		v72 = (cx.fp as u64 + 8644);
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
		v80 = (cx.fp as u64 + 8648);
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
		v88 = (cx.fp as u64 + 8652);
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
		v96 = (cx.fp as u64 + 8656);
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
	v104 = (cx.fp as u64 + 15360);
	{ let f = [(v30 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v104 as u64) as *mut u8, 216); }
	return ;
}

/// `semi_change_header_inner`, called.
pub(super) unsafe fn i4075aa226f00cefb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v110: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v256: R<2>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v316: R<2>;
	let mut v317: R<4>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v324: R<2>;
	let mut v325: R<4>;
	let mut v326: u64;
	let mut v327: R<2>;
	let mut v328: R<4>;
	let mut v330: R<4>;
	let mut v331: u64;
	let mut v332: u64;
	v36 = k;
	v75 = (l64(a3)[first(&v36)] as u64);
	v77 = eq64(a3, splat64(v75 as u64));
	v78 = bic_r(v36, v77);
	v79 = any(&v78);
	if v79 {
		v81 = (cx.fp as u64 + 7936);
		v82 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v84 = (cx.fp as u64 + 37376);
		{ let f = [(v84 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v82 as u64) as *mut u8, 176); }
		{ let f = [(v82 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
		v87 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
		v89 = ceq_r(v87, splat(4294967295u32 as u32));
		v90 = and_r(v36, v89);
		v91 = bic_r(v36, v90);
		v92 = any(&v91);
		if v92 {
			'b7: {
				v96 = (words2(v87)[first(&v91)] as u32);
				v97 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v91, a5, a3, v96);
				v99 = lda_u32(add64(a3, splat64(12u64 as u64)), v91);
				v104 = bsl_w(v91, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v87, v99), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v106 = lda_u32(add64(a3, splat64(16u64 as u64)), v91);
				v110 = bsl_w(v91, add64(splat64(a2 as u64), cat_w(mul_r(v87, v106), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v116 = mul64(cat_w(mul_r(v87, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v118 = bsl_w(v91, add64(splat64(a4 as u64), v116), splat64(a4 as u64));
				v120 = bsl_w(v91, add64(splat64(a5 as u64), v116), splat64(a5 as u64));
				v123 = add_r(mul_r(sub_r(splat(a27 as u32), v97), splat(8u32 as u32)), a28);
				v124 = lda_u32(a3, v91);
				v129 = lda_u32(add64(v118, mul64(cat_w(add_r(splat(0u32 as u32), v124), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v91);
				v130 = cge_r(v123, v129);
				v131 = v130;
				v132 = bic_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v137 = lda_u32(add64(v120, splat64(360u64 as u64)), v132);
					v138 = cne_r(v137, splat(0u32 as u32));
					v139 = v138;
					v140 = bic_r(v132, v139);
					v142 = lda_u32(add64(v120, splat64(364u64 as u64)), v140);
					v145 = bsl_r(v132, orr_r(v138, cne_r(v142, splat(0u32 as u32))), v130);
					v148 = v145;
					break 'b7;
				} else {
					v148 = v130;
					break 'b7;
				}
			}
			v149 = v148;
			v150 = and_r(v91, v149);
			v151 = orr_r(v90, v150);
			v152 = bic_r(v91, v151);
			v153 = any(&v152);
			if v153 {
				'b12: {
					v155 = add64(v110, splat64(56u64 as u64));
					v156 = lda_u32(v155, v152);
					v160 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v161 = and_r(v152, v160);
					v162 = any(&v161);
					if v162 {
						v165 = add64(v104, splat64(8u64 as u64));
						v166 = lda_u32(v165, v161);
						v167 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v166);
						v169 = lda_u64(add64(v110, splat64(8u64 as u64)), v161);
						v171 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, (lo::<2, 4>(v169)));
						v172 = (l64(v167)[first(&v161)] as u64);
						v173 = (l64(v171)[first(&v161)] as u64);
						ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v172, v173);
						v175 = lda_u32(v165, v161);
						v176 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v81, v175);
						v177 = (((v81 as u64)) as *const u64).read_unaligned();
						v178 = lda_u32(v165, v161);
						v179 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v177, v178);
						v181 = lda_u64(add64(v179, splat64(24u64 as u64)), v161);
						v182 = (l64(v176)[first(&v161)] as u64);
						v183 = (l64(v181)[first(&v161)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v161, v182, v183);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v187 = lda_u32(v155, v152);
				v191 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v192 = and_r(v152, v191);
				v193 = any(&v192);
				if v193 {
					v195 = add64(v104, splat64(16u64 as u64));
					v196 = lda_u32(v195, v192);
					v197 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v196);
					sta_u32(add64(v197, splat64(344u64 as u64)), v192, splat(1u32 as u32));
					v200 = lda_u32(v195, v192);
					v201 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v200);
					sta_u32(add64(v201, splat64(348u64 as u64)), v192, splat(0u32 as u32));
					v204 = lda_u32(v195, v192);
					v205 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v204);
					sta_u32(add64(v205, splat64(352u64 as u64)), v192, splat(0u32 as u32));
					v208 = lda_u32(v195, v192);
					v209 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v208);
					sta_u32(add64(v209, splat64(356u64 as u64)), v192, splat(0u32 as u32));
					v212 = lda_u32(v195, v192);
					v213 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v212);
					sta_u32(add64(v213, splat64(360u64 as u64)), v192, splat(0u32 as u32));
					v216 = lda_u32(v195, v192);
					v217 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v216);
					sta_u32(add64(v217, splat64(364u64 as u64)), v192, splat(0u32 as u32));
					v220 = lda_u32(v195, v192);
					v221 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v220);
					sta_u32(add64(v221, splat64(368u64 as u64)), v192, splat(0u32 as u32));
					v224 = lda_u32(v195, v192);
					v225 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v224);
					sta_u32(add64(v225, splat64(372u64 as u64)), v192, splat(0u32 as u32));
					v228 = lda_u32(v195, v192);
					v229 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v228);
					sta_u32(add64(v229, splat64(376u64 as u64)), v192, splat(0u32 as u32));
					v232 = lda_u32(v195, v192);
					v233 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v232);
					sta_u32(add64(v233, splat64(380u64 as u64)), v192, splat(0u32 as u32));
					v236 = lda_u32(v195, v192);
					v237 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v236);
					sta_u32(add64(v237, splat64(384u64 as u64)), v192, splat(0u32 as u32));
					v240 = lda_u32(v195, v192);
					v241 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v240);
					sta_u32(add64(v241, splat64(388u64 as u64)), v192, splat(0u32 as u32));
					v244 = lda_u32(v195, v192);
					v245 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v244);
					sta_u32(add64(v245, splat64(392u64 as u64)), v192, splat(0u32 as u32));
					v248 = lda_u32(v195, v192);
					v249 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v248);
					sta_u32(add64(v249, splat64(396u64 as u64)), v192, splat(0u32 as u32));
					v252 = lda_u32(v195, v192);
					v253 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v252);
					sta_u32(add64(v253, splat64(400u64 as u64)), v192, splat(0u32 as u32));
					v256 = lda_u32(v195, v192);
					v257 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v256);
					sta_u32(add64(v257, splat64(404u64 as u64)), v192, splat(0u32 as u32));
					v260 = lda_u32(v195, v192);
					v261 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v260);
					sta_u32(add64(v261, splat64(408u64 as u64)), v192, splat(0u32 as u32));
					v264 = lda_u32(v195, v192);
					v265 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v264);
					sta_u32(add64(v265, splat64(412u64 as u64)), v192, splat(0u32 as u32));
					v268 = lda_u32(v195, v192);
					v269 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v268);
					sta_u32(add64(v269, splat64(416u64 as u64)), v192, splat(0u32 as u32));
					v272 = lda_u32(v195, v192);
					v273 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v272);
					sta_u32(add64(v273, splat64(420u64 as u64)), v192, splat(0u32 as u32));
					v276 = lda_u32(v195, v192);
					v277 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v276);
					sta_u32(add64(v277, splat64(424u64 as u64)), v192, splat(0u32 as u32));
					v280 = lda_u32(v195, v192);
					v281 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v280);
					sta_u32(add64(v281, splat64(428u64 as u64)), v192, splat(0u32 as u32));
					v284 = lda_u32(v195, v192);
					v285 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v284);
					sta_u32(add64(v285, splat64(432u64 as u64)), v192, splat(0u32 as u32));
					v288 = lda_u32(v195, v192);
					v289 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v288);
					sta_u32(add64(v289, splat64(436u64 as u64)), v192, splat(0u32 as u32));
					v292 = lda_u32(v195, v192);
					v293 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v292);
					sta_u32(add64(v293, splat64(440u64 as u64)), v192, splat(0u32 as u32));
					v296 = lda_u32(v195, v192);
					v297 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v296);
					sta_u32(add64(v297, splat64(444u64 as u64)), v192, splat(0u32 as u32));
					v300 = lda_u32(v195, v192);
					v301 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v300);
					sta_u32(add64(v301, splat64(448u64 as u64)), v192, splat(0u32 as u32));
					v304 = lda_u32(v195, v192);
					v305 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v304);
					sta_u32(add64(v305, splat64(452u64 as u64)), v192, splat(0u32 as u32));
					v308 = lda_u32(v195, v192);
					v309 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v308);
					sta_u32(add64(v309, splat64(456u64 as u64)), v192, splat(0u32 as u32));
					v312 = lda_u32(v195, v192);
					v313 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v312);
					sta_u32(add64(v313, splat64(460u64 as u64)), v192, splat(0u32 as u32));
					v316 = lda_u32(v195, v192);
					v317 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v316);
					sta_u32(add64(v317, splat64(464u64 as u64)), v192, splat(0u32 as u32));
					v320 = lda_u32(v195, v192);
					v321 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v320);
					sta_u32(add64(v321, splat64(468u64 as u64)), v192, splat(0u32 as u32));
					v324 = lda_u32(v195, v192);
					v325 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v81, v324);
					v326 = (((v81 as u64)) as *const u64).read_unaligned();
					v327 = lda_u32(v195, v192);
					v328 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v326, v327);
					v330 = lda_u64(add64(v328, splat64(24u64 as u64)), v192);
					v331 = (l64(v325)[first(&v192)] as u64);
					v332 = (l64(v330)[first(&v192)] as u64);
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v192, v331, v332);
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
		i6133db56c08ecc8d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v36, a0, a1, a2, v75, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `cand_id`, called.
pub(super) unsafe fn i40b7ad166108f7c5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v29: R<2>;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	'b3: {
		v0 = k;
		v5 = 0u32;
		v11 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v13 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		if v11 {
			v29 = a2;
			break 'b3;
		} else {
			v21 = v13.wrapping_sub(v15);
			v23 = clt_r(a2, splat(v21 as u32));
			v24 = and_r(v0, v23);
			v25 = add_r(splat(v15 as u32), a2);
			v26 = bic_r(v0, v24);
			v27 = any(&v26);
			if v27 {
				v32 = bsl_r(v26, sub_r(a2, splat(v21 as u32)), a2);
				(v35, v36, v37, v38, v39, v40) = (v26, splat(v17 as u32), v32, splat(v5 as u32), v25, v24);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v18 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla(cx.fp as u64 + 6912, 80);
									v55 = fla(cx.fp as u64 + 9472, 80);
									ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, a0, v36);
									v57 = fla(cx.fp as u64 + 22016, 80);
									cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v50, 80);
									cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v50, 80);
									v60 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, v54);
									v62 = clt_r(v37, v60);
									v63 = and_r(v50, v62);
									v64 = any(&v63);
									if v64 {
										v67 = i6528bee2b7c37c04(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v63, splat64(a0 as u64), v54, v37);
										v69 = clt_r(v67, splat(v15 as u32));
										v70 = and_r(v63, v69);
										v71 = bic_r(v63, v69);
										v73 = bsl_r(v71, splat(4294967295u32 as u32), bsl_r(v70, v67, v38));
										v74 = bsl_r(v63, v73, v39);
										v75 = orr_r(v40, v63);
										(v78, v79, v80) = (v75, v73, v74);
										break 'b14;
									} else {
										(v78, v79, v80) = (v40, v38, v39);
										break 'b14;
									}
								}
								v81 = bic_r(v50, v78);
								v83 = bsl_r(v81, sub_r(v37, v60), v37);
								v84 = fla(cx.fp as u64 + 6964, 80);
								v85 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
								v86 = bsl_r(v81, v85, v36);
								(v35, v36, v37, v38, v39, v40) = (v81, v86, v83, v79, v80, v78);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v26, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v29 = v44;
					break 'b3;
				}
			} else {
				v29 = v25;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `state_count`, called.
pub(super) unsafe fn i40baa19565e8c46b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a4)[first(&v1)] as u64);
		v16 = eq64(a4, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v1, a1, splat(if v9 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v36 = cne_r(v27, splat(4294967295u32 as u32));
						v37 = and_r(v26, v36);
						v38 = any(&v37);
						if v38 {
							'b12: {
								v41 = fla(cx.fp as u64 + 6912, 80);
								v42 = fla(cx.fp as u64 + 9472, 80);
								v43 = (l64(a0)[first(&v37)] as u64);
								v45 = eq64(a0, splat64(v43 as u64));
								v46 = bic_r(v37, v45);
								v47 = any(&v46);
								if v47 {
									iabb93d5334a46cc7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v37, a0, v27);
									v51 = fla(cx.fp as u64 + 22016, 80);
									cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v37, 80);
									break 'b12;
								} else {
									ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v37, v43, v27);
									v55 = fla(cx.fp as u64 + 22016, 80);
									cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v37, 80);
									break 'b12;
								}
							}
							'b17: {
								cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v37, 80);
								v59 = fla(cx.fp as u64 + 6976, 80);
								v60 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v62 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
								v63 = and_r(v37, v62);
								v64 = any(&v63);
								if v64 {
									'b18: {
										v66 = fla(cx.fp as u64 + 12032, 4);
										v67 = fla(cx.fp as u64 + 12288, 4);
										v68 = i9a33779bafd891d1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v63, v41, a2, v66, v67);
										v69 = v68;
										v70 = and_r(v63, v69);
										v71 = any(&v70);
										if v71 {
											v81 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
											v82 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 12032)) as *const u32).add(4 * r))));
											v83 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 12288)) as *const u32).add(4 * r))));
											v84 = i1a3ab3f0b97c056a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v70, v81, v82, v83, a3, a4);
											v85 = bsl_r(v70, v84, v68);
											v88 = v85;
											break 'b18;
										} else {
											v88 = v68;
											break 'b18;
										}
									}
									v89 = bsl_r(v63, v88, v28);
									v90 = orr_r(v29, v63);
									(v74, v75) = (v90, v89);
									break 'b17;
								} else {
									(v74, v75) = (v29, v28);
									break 'b17;
								}
							}
							v76 = bic_r(v37, v74);
							v77 = fla(cx.fp as u64 + 6964, 80);
							v78 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
							v79 = bsl_r(v76, v78, v27);
							(v26, v27, v28, v29) = (v76, v79, v75, v74);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v32 = bic_r(v1, v29);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v28);
				v24 = v33;
				break 'b4;
			}
		} else {
			v22 = ib522ffeda23ac11f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, a3, v14);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wave_head_settle_items_inner`, called.
pub(super) unsafe fn i40e7ae8939a24ac0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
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
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v147: u32;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v7 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(add64(v66, splat64(0u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(4u64 as u64)), v69, splat(0u32 as u32));
					sta_u32(add64(v66, splat64(8u64 as u64)), v69, splat(0u32 as u32));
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
					(v82, v83, v84) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v90 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v124 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v58, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v125 = bsl_r(v58, v124, v83);
								v127 = bsl_r(v58, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								(v112, v113) = (v127, v125);
								break 'b18;
							} else {
								(v112, v113) = (splat(if v98 { u32::MAX } else { 0 }), v83);
								break 'b18;
							}
						}
						'b22: {
							v114 = v112;
							v115 = and_r(v58, v114);
							v116 = any(&v115);
							if v116 {
								v132 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v58, v114);
							if v116 {
								v143 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v115, 176);
								v147 = (((v143.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v148 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v115, v144, splat(v147 as u32));
								v150 = lda_u32(add64(v148, splat64(320u64 as u64)), v115);
								v151 = bsl_r(v115, v150, v84);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v84;
								break 'b25;
							}
						}
						v155 = bsl_r(v138, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v91, a3, v156);
						if v59 {
							v159 = v82.wrapping_add(1u32);
							if v59 {
								if ((v159 < v46)) {
									(v82, v83, v84) = (v159, v113, v155);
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

/// `merge_ranges_items`'s chunk of every lane.
pub(super) unsafe fn i40fefdf35054fb99(cx: Cx) {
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
	i88566f9fa5ae94c3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_search`, called.
pub(super) unsafe fn i41156977822d86c7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v14: R<2>;
	let mut v19: bool;
	let mut v29: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v124: bool;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v105: R<2>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v193: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v207: R<2>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v550: R<4>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v240: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v242: R<2>;
	let mut v542: R<2>;
	let mut v565: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v570: R<2>;
	let mut v572: R<4>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v567: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v287: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v289: R<2>;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v595: bool;
	let mut v281: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v600: R<2>;
	let mut v602: R<4>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v597: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v627: R<4>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v361: bool;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v637: u32;
	let mut v638: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v349: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v639: u64;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v647: R<2>;
	let mut v340: R<4>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v378: R<4>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v651: u32;
	let mut v652: R<2>;
	let mut v654: R<4>;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v663: u32;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v538: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v421: R<4>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v438: R<4>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v453: R<4>;
	let mut v454: R<4>;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<4>;
	let mut v479: R<4>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v516: R<4>;
	let mut v518: R<2>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v523: R<2>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v529: R<2>;
	let mut v531: R<4>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	v29 = 0u64;
	v34 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v36 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	(v38, v39, v40, v41, v42) = (v6, splat(0u32 as u32), v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v43 = any(&v38);
			if v43 {
				v52 = clt_r(v39, splat(v34 as u32));
				v53 = and_r(v38, v52);
				v54 = any(&v53);
				if v54 {
					'b11: {
						v60 = ne64(and_r(shrv64(a2, and_r(lo::<2, 4>(cat_w(v39, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v61 = v60;
						v62 = bic_r(v53, v61);
						v63 = any(&v62);
						if v63 {
							v66 = i1c39a3355055effe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a0, a1, v39);
							v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 2])), v60);
							v71 = v68;
							break 'b11;
						} else {
							v71 = v60;
							break 'b11;
						}
					}
					'b20: {
						v72 = v71;
						v73 = and_r(v53, v72);
						v74 = bic_r(v53, v73);
						v75 = bic_r(v74, v40);
						v76 = any(&v75);
						if v76 {
							v79 = ceq_r(v41, splat(12u32 as u32));
							v80 = and_r(v75, v79);
							v81 = bsl_r(v80, splat(if false { u32::MAX } else { 0 }), v42);
							v82 = orr_r(v40, v80);
							v83 = bic_r(v75, v73);
							v84 = bic_r(v83, v82);
							v85 = any(&v84);
							if v85 {
								v95 = add_r(add_r(a4, splat(114688u32 as u32)), v41);
								v97 = add64(splat64(a3 as u64), cat_w(v95, R([vdupq_n_u32(0); 2])));
								{ let i = words2(v95); stj_u8(v84, and_r(v39, splat(0xff)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v101 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
								(v88, v89, v90) = (v82, v101, v81);
								break 'b20;
							} else {
								(v88, v89, v90) = (v82, v41, v81);
								break 'b20;
							}
						} else {
							(v88, v89, v90) = (v40, v41, v42);
							break 'b20;
						}
					}
					v91 = bic_r(v53, v88);
					v92 = any(&v91);
					if v92 {
						v105 = bsl_r(v91, add_r(v39, splat(1u32 as u32)), v39);
						(v38, v39, v40, v41, v42) = (v91, v105, v88, v89, v90);
						continue 'l1;
					} else {
						(v45, v46, v47) = (v88, v89, v90);
						break 'b6;
					}
				} else {
					(v45, v46, v47) = (v40, v41, v42);
					break 'b6;
				}
			} else {
				(v45, v46, v47) = (v40, v41, v42);
				break 'b6;
			}
		}
		'b14: {
			v48 = bic_r(v6, v45);
			v49 = any(&v48);
			if v49 {
				v109 = clt_r(v46, splat(2u32 as u32));
				v110 = and_r(v48, v109);
				v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v47);
				v112 = orr_r(v45, v110);
				v113 = bic_r(v48, v112);
				v114 = any(&v113);
				if v114 {
					v119 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v46.0[r], vdupq_n_u32(31))))));
					(v122, v123) = (v113, splat(0u32 as u32));
					'l17: loop {
						'b27: {
							v124 = any(&v122);
							if v124 {
								v142 = clt_r(v123, v119);
								v143 = and_r(v122, v142);
								v144 = any(&v143);
								if v144 {
									v148 = add_r(a4, mul_r(splat(24u32 as u32), v123));
									{ let i = words2(v148); stj_u64(v143, splat64(18446744073709551615u64 as u64), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v152 = bic_r(v143, v112);
									v153 = any(&v152);
									if v153 {
										v157 = bsl_r(v152, add_r(v123, splat(1u32 as u32)), v123);
										(v122, v123) = (v152, v157);
										continue 'l17;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v126 = fla(cx.fp as u64 + 10496, 8);
						{ let i = words2(iota(0)); stj_u64(v113, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v128 = fla(cx.fp as u64 + 10752, 8);
						{ let i = words2(iota(0)); stj_u64(v113, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v130 = fla(cx.fp as u64 + 11008, 8);
						{ let i = words2(iota(0)); stj_u64(v113, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v132 = ic2bbb476af566628(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v113, splat64(a0 as u64), splat64(a1 as u64), v126, v128, v130);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v160 = ld64n((cx.fp as u64 + 10496) as u64);
							v161 = i47c8f41032c3c4e3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v138, a3, a4, v46, v160);
							v163 = add_r(a4, mul_r(splat(24u32 as u32), v161));
							v165 = add64(splat64(a3 as u64), cat_w(v163, R([vdupq_n_u32(0); 2])));
							v166 = ld64n((cx.fp as u64 + 10752) as u64);
							{ let i = words2(v163); stj_u64(v138, v166, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v168 = add_r(v163, splat(8u32 as u32));
							v170 = add64(splat64(a3 as u64), cat_w(v168, R([vdupq_n_u32(0); 2])));
							v171 = ld64n((cx.fp as u64 + 11008) as u64);
							{ let i = words2(v168); stj_u64(v138, v171, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v173 = add_r(v163, splat(16u32 as u32));
							v175 = add64(splat64(a3 as u64), cat_w(v173, R([vdupq_n_u32(0); 2])));
							v176 = ld64n((cx.fp as u64 + 10496) as u64);
							{ let i = words2(v173); stj_u64(v138, v176, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v178 = add_r(a4, splat(98304u32 as u32));
							v180 = add_r(v178, mul_r(splat(4u32 as u32), v161));
							{ let i = words2(v180); stj_u32(v138, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v186, v187, v188, v189, v190, v191, v192) = (v138, v161, v137, v136, splat64(v29 as u64), splat64(v29 as u64), splat64(v29 as u64));
							'l32: loop {
								'b37: {
									v193 = any(&v186);
									if v193 {
										v201 = clt_r(v187, v119);
										v202 = and_r(v186, v201);
										v203 = any(&v202);
										if v203 {
											'b43: {
												v207 = add_r(a4, mul_r(splat(24u32 as u32), v187));
												v210 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v202, v207), 1);
												v212 = eq64(v210, splat64(18446744073709551615u64 as u64));
												v213 = and_r(v202, v212);
												v214 = bic_r(v202, v213);
												v215 = bic_r(v214, v188);
												v216 = any(&v215);
												if v216 {
													v219 = add_r(v207, splat(8u32 as u32));
													v222 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v215, v219), 1);
													v223 = add_r(v207, splat(16u32 as u32));
													v226 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v215, v223), 1);
													(v237, v238, v239) = (v215, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v240 = any(&v237);
															if v240 {
																v245 = clt_r(v238, v46);
																v246 = and_r(v237, v245);
																v247 = any(&v246);
																if v247 {
																	'b62: {
																		v251 = add_r(add_r(a4, splat(114688u32 as u32)), v238);
																		v254 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v246, v251), 1);
																		v255 = v254;
																		v258 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v238.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																		v263 = and_r(v258, eq64(and_r(shrv64(v226, and_r(lo::<2, 4>(cat_w(v254, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v264 = v263;
																		v265 = and_r(v246, v264);
																		v266 = any(&v265);
																		if v266 {
																			v269 = i361a6bbf9309eb03(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v265, a0, a1, v255, v226);
																			v270 = bsl_r(v265, v269, v263);
																			v273 = v270;
																			break 'b62;
																		} else {
																			v273 = v263;
																			break 'b62;
																		}
																	}
																	v274 = v273;
																	v275 = and_r(v246, v274);
																	v276 = bsl_r(v275, splat(if true { u32::MAX } else { 0 }), v239);
																	v277 = bic_r(v246, v188);
																	v278 = any(&v277);
																	if v278 {
																		v281 = bsl_r(v277, add_r(v238, splat(1u32 as u32)), v238);
																		(v237, v238, v239) = (v277, v281, v276);
																		continue 'l42;
																	} else {
																		v242 = v276;
																		break 'b53;
																	}
																} else {
																	v242 = v239;
																	break 'b53;
																}
															} else {
																v242 = v239;
																break 'b53;
															}
														}
														(v284, v285, v286) = (v215, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v287 = any(&v284);
																if v287 {
																	v292 = clt_r(v285, v46);
																	v293 = and_r(v284, v292);
																	v294 = any(&v293);
																	if v294 {
																		'b84: {
																			v298 = add_r(add_r(a4, splat(114688u32 as u32)), v285);
																			v301 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v293, v298), 1);
																			v302 = v301;
																			v305 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v285.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v311 = orr_r(v305, ne64(and_r(shrv64(v226, and_r(lo::<2, 4>(cat_w(v301, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v312 = and_r(v293, v311);
																			v313 = bic_r(v293, v312);
																			v314 = bic_r(v313, v188);
																			v315 = any(&v314);
																			if v315 {
																				'b90: {
																					v318 = v242;
																					v319 = and_r(v314, v318);
																					v320 = any(&v319);
																					if v320 {
																						v327 = i361a6bbf9309eb03(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v319, a0, a1, v302, v226);
																						v329 = bsl_r(v319, ceq_r(v327, R([vdupq_n_u32(0); 2])), v242);
																						v332 = v329;
																						break 'b90;
																					} else {
																						v332 = v242;
																						break 'b90;
																					}
																				}
																				v333 = v332;
																				v334 = and_r(v314, v333);
																				v335 = orr_r(v312, v334);
																				v336 = bic_r(v314, v335);
																				v337 = bic_r(v336, v188);
																				v338 = any(&v337);
																				if v338 {
																					v340 = fla(cx.fp as u64 + 13824, 4);
																					v341 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v337, splat64(a0 as u64), splat64(a1 as u64), v302, v226, v340);
																					v343 = cne_r(v341, splat(0u32 as u32));
																					v344 = and_r(v337, v343);
																					v345 = bsl_r(v344, splat(if true { u32::MAX } else { 0 }), v286);
																					v323 = v345;
																					break 'b84;
																				} else {
																					v323 = v286;
																					break 'b84;
																				}
																			} else {
																				v323 = v286;
																				break 'b84;
																			}
																		}
																		v324 = bic_r(v293, v188);
																		v325 = any(&v324);
																		if v325 {
																			v349 = bsl_r(v324, add_r(v285, splat(1u32 as u32)), v285);
																			(v284, v285, v286) = (v324, v349, v323);
																			continue 'l58;
																		} else {
																			v289 = v323;
																			break 'b72;
																		}
																	} else {
																		v289 = v286;
																		break 'b72;
																	}
																} else {
																	v289 = v286;
																	break 'b72;
																}
															}
															if v216 {
																(v354, v355, v356, v357, v358, v359, v360) = (v215, splat(0u32 as u32), v188, v189, v190, v191, v192);
																'l85: loop {
																	v361 = any(&v354);
																	if v361 {
																		v364 = clt_r(v355, v46);
																		v365 = and_r(v354, v364);
																		v366 = any(&v365);
																		if v366 {
																			'b108: {
																				v370 = add_r(add_r(a4, splat(114688u32 as u32)), v355);
																				v373 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v365, v370), 1);
																				v374 = v373;
																				v377 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v187.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v355.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v378 = cat_w(v373, R([vdupq_n_u32(0); 2]));
																				v383 = orr_r(v377, ne64(and_r(shrv64(v226, and_r(lo::<2, 4>(v378), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v384 = and_r(v365, v383);
																				v385 = bic_r(v365, v384);
																				v386 = bic_r(v385, v356);
																				v387 = any(&v386);
																				if v387 {
																					'b111: {
																						v390 = v242;
																						v391 = and_r(v386, v390);
																						v392 = any(&v391);
																						if v392 {
																							v403 = i361a6bbf9309eb03(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v391, a0, a1, v374, v226);
																							v405 = bsl_r(v391, ceq_r(v403, R([vdupq_n_u32(0); 2])), v242);
																							v408 = v405;
																							break 'b111;
																						} else {
																							v408 = v242;
																							break 'b111;
																						}
																					}
																					v409 = v408;
																					v410 = and_r(v386, v409);
																					v411 = orr_r(v384, v410);
																					v412 = bic_r(v386, v411);
																					v413 = bic_r(v412, v356);
																					v414 = any(&v413);
																					if v414 {
																						'b122: {
																							v416 = v289;
																							v417 = and_r(v413, v416);
																							v418 = any(&v417);
																							if v418 {
																								v421 = fla(cx.fp as u64 + 13824, 4);
																								v422 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v417, splat64(a0 as u64), splat64(a1 as u64), v374, v226, v421);
																								v424 = bsl_r(v417, ceq_r(v422, splat(0u32 as u32)), v289);
																								v427 = v424;
																								break 'b122;
																							} else {
																								v427 = v289;
																								break 'b122;
																							}
																						}
																						v428 = v427;
																						v429 = and_r(v413, v428);
																						v430 = orr_r(v411, v429);
																						v431 = bic_r(v413, v430);
																						v432 = bic_r(v431, v356);
																						v433 = any(&v432);
																						if v433 {
																							v435 = fla(cx.fp as u64 + 14080, 48);
																							v436 = fla(cx.fp as u64 + 15616, 48);
																							iad0e1d58b0d6ca4d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v432, a0, a1, v374, v226);
																							v438 = fla(cx.fp as u64 + 33280, 48);
																							cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v432, 48);
																							cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v432, 48);
																							v441 = fla(cx.fp as u64 + 14124, 48);
																							v442 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																							v444 = ceq_r(v442, splat(0u32 as u32));
																							v445 = and_r(v432, v444);
																							v446 = bsl_r(v445, splat(if false { u32::MAX } else { 0 }), v357);
																							v447 = orr_r(v356, v445);
																							v448 = bic_r(v432, v430);
																							v449 = bic_r(v448, v447);
																							v450 = any(&v449);
																							if v450 {
																								'b129: {
																									v453 = fla(cx.fp as u64 + 17152, 8);
																									v454 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v449, v435, v210, v222);
																									{ let i = words2(iota(0)); stj_u64(v449, v454, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v456 = fla(cx.fp as u64 + 17408, 8);
																									v457 = fla(cx.fp as u64 + 14088, 48);
																									v458 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																									v459 = ge64(splat64(4294967295u64 as u64), v222);
																									v462 = and_r(v459, ge64(splat64(4294967295u64 as u64), v458));
																									v463 = and_r(v449, v462);
																									v466 = bsl_w(v463, shr64(mul64(v222, v458), (16u64 as u32) % 64), v358);
																									v467 = bic_r(v449, v430);
																									v468 = bic_r(v467, v463);
																									v469 = any(&v468);
																									if v469 {
																										v473 = ge64(v222, v458);
																										v474 = and_r(v468, v473);
																										v475 = bic_r(v468, v473);
																										v477 = bsl_w(v475, v458, bsl_w(v474, v222, v359));
																										v479 = bsl_w(v475, v222, bsl_w(v474, v458, v360));
																										v481 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v468, shr64(v477, (16u64 as u32) % 64), v479);
																										v482 = bsl_w(v468, v481, v466);
																										(v485, v486, v487) = (v482, v477, v479);
																										break 'b129;
																									} else {
																										(v485, v486, v487) = (v466, v359, v360);
																										break 'b129;
																									}
																								}
																								{ let i = words2(iota(0)); stj_u64(v449, v485, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v489 = fla(cx.fp as u64 + 17664, 8);
																								{ let i = words2(iota(0)); stj_u64(v449, orr_r(v226, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v378), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																								v493 = ic2bbb476af566628(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v449, splat64(a0 as u64), splat64(a1 as u64), v489, v453, v456);
																								v495 = ceq_r(v493, R([vdupq_n_u32(0); 2]));
																								v496 = and_r(v449, v495);
																								v497 = bsl_r(v496, splat(if false { u32::MAX } else { 0 }), v446);
																								v498 = orr_r(v447, v496);
																								v499 = bic_r(v467, v498);
																								v500 = any(&v499);
																								if v500 {
																									v502 = ld64n((cx.fp as u64 + 17664) as u64);
																									v503 = ia5cf563d24eb2cf0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v499, splat64(a3 as u64), a4, v46, v502);
																									v505 = add_r(a4, mul_r(splat(24u32 as u32), v503));
																									v506 = ld64n((cx.fp as u64 + 17152) as u64);
																									v508 = add64(splat64(a3 as u64), cat_w(v505, R([vdupq_n_u32(0); 2])));
																									v509 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v499, v505), 1);
																									v511 = lt64(v506, v509);
																									v512 = and_r(v499, v511);
																									v513 = any(&v512);
																									if v513 {
																										v516 = ld64n((cx.fp as u64 + 17152) as u64);
																										{ let i = words2(v505); stj_u64(v512, v516, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v518 = add_r(v505, splat(8u32 as u32));
																										v520 = add64(splat64(a3 as u64), cat_w(v518, R([vdupq_n_u32(0); 2])));
																										v521 = ld64n((cx.fp as u64 + 17408) as u64);
																										{ let i = words2(v518); stj_u64(v512, v521, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v523 = add_r(v505, splat(16u32 as u32));
																										v525 = add64(splat64(a3 as u64), cat_w(v523, R([vdupq_n_u32(0); 2])));
																										v526 = ld64n((cx.fp as u64 + 17664) as u64);
																										{ let i = words2(v523); stj_u64(v512, v526, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v529 = add_r(v178, mul_r(splat(4u32 as u32), v503));
																										v531 = add64(splat64(a3 as u64), cat_w(v529, R([vdupq_n_u32(0); 2])));
																										{ let i = words2(v529); stj_u32(v512, orr_r(v187, R(core::array::from_fn(|r| vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v395, v396, v397, v398, v399) = (v498, v497, v485, v486, v487);
																										break 'b108;
																									} else {
																										(v395, v396, v397, v398, v399) = (v498, v497, v485, v486, v487);
																										break 'b108;
																									}
																								} else {
																									(v395, v396, v397, v398, v399) = (v498, v497, v485, v486, v487);
																									break 'b108;
																								}
																							} else {
																								(v395, v396, v397, v398, v399) = (v447, v446, v358, v359, v360);
																								break 'b108;
																							}
																						} else {
																							(v395, v396, v397, v398, v399) = (v356, v357, v358, v359, v360);
																							break 'b108;
																						}
																					} else {
																						(v395, v396, v397, v398, v399) = (v356, v357, v358, v359, v360);
																						break 'b108;
																					}
																				} else {
																					(v395, v396, v397, v398, v399) = (v356, v357, v358, v359, v360);
																					break 'b108;
																				}
																			}
																			v400 = bic_r(v365, v395);
																			v401 = any(&v400);
																			if v401 {
																				v538 = bsl_r(v400, add_r(v355, splat(1u32 as u32)), v355);
																				(v354, v355, v356, v357, v358, v359, v360) = (v400, v538, v395, v396, v397, v398, v399);
																				continue 'l85;
																			} else {
																				(v229, v230, v231, v232, v233) = (v395, v396, v397, v398, v399);
																				break 'b43;
																			}
																		} else {
																			(v229, v230, v231, v232, v233) = (v356, v357, v358, v359, v360);
																			break 'b43;
																		}
																	} else {
																		(v229, v230, v231, v232, v233) = (v356, v357, v358, v359, v360);
																		break 'b43;
																	}
																}
															} else {
																(v229, v230, v231, v232, v233) = (v188, v189, v190, v191, v192);
																break 'b43;
															}
														}
													}
												} else {
													(v229, v230, v231, v232, v233) = (v188, v189, v190, v191, v192);
													break 'b43;
												}
											}
											v234 = bic_r(v202, v229);
											v235 = any(&v234);
											if v235 {
												v542 = bsl_r(v234, add_r(v187, splat(1u32 as u32)), v187);
												(v186, v187, v188, v189, v190, v191, v192) = (v234, v542, v229, v230, v231, v232, v233);
												continue 'l32;
											} else {
												(v195, v196) = (v229, v230);
												break 'b37;
											}
										} else {
											(v195, v196) = (v188, v189);
											break 'b37;
										}
									} else {
										(v195, v196) = (v188, v189);
										break 'b37;
									}
								}
								v197 = bic_r(v138, v195);
								v198 = any(&v197);
								if v198 {
									v545 = sub_r(v119, splat(1u32 as u32));
									v547 = add_r(a4, mul_r(splat(24u32 as u32), v545));
									v550 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v197, v547), 1);
									v552 = eq64(v550, splat64(18446744073709551615u64 as u64));
									v553 = and_r(v197, v552);
									v554 = bsl_r(v553, splat(if false { u32::MAX } else { 0 }), v196);
									v555 = orr_r(v195, v553);
									v556 = bic_r(v197, v555);
									v557 = any(&v556);
									if v557 {
										(v562, v563, v564) = (v556, v545, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v565 = any(&v562);
												if v565 {
													v570 = add_r(v178, mul_r(splat(4u32 as u32), v563));
													v572 = add64(splat64(a3 as u64), cat_w(v570, R([vdupq_n_u32(0); 2])));
													v573 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v562, v570), 1);
													v575 = cne_r(v573, splat(4294967295u32 as u32));
													v576 = and_r(v562, v575);
													v577 = any(&v576);
													if v577 {
														v581 = bsl_r(v576, add_r(v564, splat(1u32 as u32)), v564);
														v582 = bic_r(v576, v555);
														v583 = any(&v582);
														if v583 {
															v586 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v582, v570), 1);
															v588 = bsl_r(v582, and_r(v586, splat(65535u32 as u32)), v563);
															(v562, v563, v564) = (v582, v588, v581);
															continue 'l50;
														} else {
															v567 = v581;
															break 'b61;
														}
													} else {
														v567 = v564;
														break 'b61;
													}
												} else {
													v567 = v564;
													break 'b61;
												}
											}
											(v591, v592, v593, v594) = (v556, v545, v567, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v595 = any(&v591);
													if v595 {
														v600 = add_r(v178, mul_r(splat(4u32 as u32), v592));
														v602 = add64(splat64(a3 as u64), cat_w(v600, R([vdupq_n_u32(0); 2])));
														v603 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v591, v600), 1);
														v605 = cne_r(v603, splat(4294967295u32 as u32));
														v606 = and_r(v591, v605);
														v607 = any(&v606);
														if v607 {
															v610 = add_r(a4, splat(114688u32 as u32));
															v611 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v606, v600), 1);
															v613 = add_r(v610, R(core::array::from_fn(|r| vshlq_u32(v611.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
															v616 = ld_u8((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v606, v613), 1);
															v618 = bsl_r(v606, sub_r(v593, splat(1u32 as u32)), v593);
															v619 = v36.wrapping_add(24u32);
															v620 = add_r(splat(v619 as u32), v618);
															{ let i = words2(v620); stj_u8(v606, v616, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v627 = bsl_w(v606, orr_r(v594, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v616, R([vdupq_n_u32(0); 2]))), splat(63)))), v594);
															v628 = bic_r(v606, v555);
															v629 = any(&v628);
															if v629 {
																v632 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v628, v600), 1);
																v634 = bsl_r(v628, and_r(v632, splat(65535u32 as u32)), v592);
																(v591, v592, v593, v594) = (v628, v634, v618, v627);
																continue 'l67;
															} else {
																v597 = v627;
																break 'b81;
															}
														} else {
															v597 = v594;
															break 'b81;
														}
													} else {
														v597 = v594;
														break 'b81;
													}
												}
												'b96: {
													if v557 {
														(v637, v638) = (0u32, v567);
														'l95: loop {
															'b105: {
																v639 = (v637 as u64);
																v643 = eq64(and_r(shr64(v597, (v639 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v644 = and_r(v556, v643);
																v645 = any(&v644);
																if v645 {
																	v651 = v36.wrapping_add(24u32);
																	v652 = add_r(splat(v651 as u32), v638);
																	v654 = add64(splat64(a5 as u64), cat_w(v652, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v652); stj_u8(v644, splat(((v637 as u8)) as u32), |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v658 = bsl_r(v644, add_r(v638, splat(1u32 as u32)), v638);
																	v661 = v658;
																	break 'b105;
																} else {
																	v661 = v638;
																	break 'b105;
																}
															}
															if v557 {
																v663 = v637.wrapping_add(1u32);
																if v557 {
																	if ((v663 < 64u32)) {
																		(v637, v638) = (v663, v661);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v647 = bsl_r(v556, splat(if true { u32::MAX } else { 0 }), v554);
												v117 = v647;
												break 'b14;
											}
										}
									} else {
										v117 = v554;
										break 'b14;
									}
								} else {
									v117 = v196;
									break 'b14;
								}
							}
						} else {
							v117 = v136;
							break 'b14;
						}
					}
				} else {
					v117 = v111;
					break 'b14;
				}
			} else {
				v117 = v47;
				break 'b14;
			}
		}
		return v117;
	}
}

/// `wv_given`, called.
pub(super) unsafe fn i414d34abd17282df(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: u64;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = add_r(a2, splat(4u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v36), 1);
		v40 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v29, v39);
		v41 = ceq_r(v40, splat(4294967295u32 as u32));
		v42 = v41;
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			v47 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v54 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v61 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v54).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v63 = bsl_r(v43, cne_r(splat(v61 as u32), v40), v41);
			v66 = v63;
			break 'b3;
		} else {
			v66 = v41;
			break 'b3;
		}
	}
	'b6: {
		v67 = v66;
		v68 = bic_r(v4, v67);
		v69 = any(&v68);
		if v69 {
			v71 = a0.wrapping_add(208u64);
			v73 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v80 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = i30ccb6c249bf8b43(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v68, v71, v80);
			v83 = bsl_r(v68, splat(if ((!v81)) { u32::MAX } else { 0 }), v66);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v66;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32))));
			v98 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v89, v95), 1);
			v100 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v100.wrapping_mul(v35).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v109 = ceq_r(v98, splat(4294967295u32 as u32));
			v110 = and_r(v89, v109);
			v111 = orr_r(v88, v110);
			v112 = bic_r(v89, v111);
			v113 = any(&v112);
			if v113 {
				(v120, v121, v122, v123, v124, v125, v126) = (v112, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v111, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v127 = any(&v120);
						if v127 {
							v134 = add_r(a2, splat(8u32 as u32));
							v137 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v120, v134), 1);
							v138 = bsl_r(v120, v137, v122);
							v140 = clt_r(v121, v138);
							v141 = and_r(v120, v140);
							v142 = any(&v141);
							if v142 {
								'b20: {
									v149 = bsl_r(v141, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v121)))), v123);
									v152 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v141, v149), 1);
									v153 = ceq_r(v152, splat(3u32 as u32));
									v154 = v153;
									v155 = and_r(v141, v154);
									v156 = any(&v155);
									if v156 {
										v159 = i43b526065d8de777(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v29, v40, v98, v107, v121);
										v160 = add_r(v149, splat(4u32 as u32));
										v163 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v155, v160), 1);
										v166 = i43b526065d8de777(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v29, v40, v98, v107, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v168 = bsl_r(v155, ne64(v159, v166), v153);
										v171 = v168;
										break 'b20;
									} else {
										v171 = v153;
										break 'b20;
									}
								}
								'b25: {
									v172 = v171;
									v173 = and_r(v141, v172);
									v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v124);
									v175 = orr_r(v125, v173);
									v176 = bic_r(v141, v175);
									v177 = any(&v176);
									if v177 {
										'b26: {
											v179 = ceq_r(v152, splat(4u32 as u32));
											v181 = orr_r(v179, ceq_r(v152, splat(5u32 as u32)));
											v182 = v181;
											v183 = and_r(v176, v182);
											v184 = any(&v183);
											if v184 {
												v193 = i43b526065d8de777(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v183, a0, v29, v40, v98, v107, v121);
												v194 = add_r(v149, splat(8u32 as u32));
												v197 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v194), 1);
												v198 = cat_w(v197, R([vdupq_n_u32(0); 2]));
												v199 = add_r(v149, splat(12u32 as u32));
												v202 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v199), 1);
												v207 = bsl_w(v183, orr_r(v198, shl64(cat_w(v202, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v126);
												v209 = bsl_r(v183, ne64(v193, v207), v181);
												(v212, v213) = (v209, v207);
												break 'b26;
											} else {
												(v212, v213) = (v181, v126);
												break 'b26;
											}
										}
										v214 = v212;
										v215 = and_r(v176, v214);
										v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v174);
										v217 = orr_r(v175, v215);
										(v187, v188, v189) = (v217, v216, v213);
										break 'b25;
									} else {
										(v187, v188, v189) = (v175, v174, v126);
										break 'b25;
									}
								}
								v190 = bic_r(v141, v187);
								v191 = any(&v190);
								if v191 {
									v220 = bsl_r(v190, add_r(v121, splat(1u32 as u32)), v121);
									(v120, v121, v122, v123, v124, v125, v126) = (v190, v220, v138, v149, v188, v187, v189);
									continue 'l12;
								} else {
									(v129, v130) = (v187, v188);
									break 'b17;
								}
							} else {
								(v129, v130) = (v125, v124);
								break 'b17;
							}
						} else {
							(v129, v130) = (v125, v124);
							break 'b17;
						}
					}
					v131 = bic_r(v112, v129);
					v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v130);
					v116 = v132;
					break 'b11;
				}
			} else {
				v116 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v116 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v116;
}

/// `ic_runs`, called.
#[inline]
pub(super) unsafe fn i41532665ed449ef5(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `enc_sample_wraps`, called.
pub(super) unsafe fn i41636b8cff190841(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v23: u32;
	let mut v24: bool;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v47: u32;
	let mut v90: u32;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v80: u32;
	let mut v85: u32;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v16 = a0.wrapping_add(248u64);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v20, v21, v22) = (0u32, splat(if false { u32::MAX } else { 0 }), splat(v7 as u32));
			'l3: loop {
				'b9: {
					v23 = v20.checked_div(128u32).unwrap_or(0);
					v24 = any(&v2);
					if v24 {
						'b10: {
							v40 = v23.wrapping_mul(128u32);
							v41 = v20.wrapping_add(256u32);
							v42 = (v41 < a2);
							if v42 {
								v47 = v41;
								break 'b10;
							} else {
								v47 = a2;
								break 'b10;
							}
						}
						if ((v40 < v47)) {
							(v30, v31, v32) = (v21, v23, v22);
							'l17: loop {
								'b22: {
									v33 = v30;
									v34 = bic_r(v2, v33);
									v35 = any(&v34);
									if v35 {
										v52 = fla(cx.fp as u64 + 13312, 104);
										cpy(at((cx.fp as u64 + 13312), iota(0), 104), [(v16 as u64); 8], &v34, 104);
										v54 = fla(cx.fp as u64 + 13348, 104);
										v55 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 104);
										v56 = fla(cx.fp as u64 + 13400, 104);
										v57 = ld_u32(((cx.fp as u64 + 13400)) as *const u8, iota(0), 104);
										v64 = bsl_r(v34, add_r(v55, mul_r(add_r(mul_r(add_r(mul_r(splat(a1 as u32), v57), splat(v31 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), v32);
										v65 = add_r(v64, splat(56u32 as u32));
										v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v34, v65), 1);
										v71 = bsl_r(v34, cne_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32)), v30);
										(v74, v75) = (v71, v64);
										break 'b22;
									} else {
										(v74, v75) = (v30, v32);
										break 'b22;
									}
								}
								if v24 {
									v77 = v31.wrapping_add(1u32);
									if v24 {
										'b29: {
											v80 = v77.wrapping_mul(128u32);
											if v42 {
												v85 = v41;
												break 'b29;
											} else {
												v85 = a2;
												break 'b29;
											}
										}
										if ((v80 < v85)) {
											(v30, v31, v32) = (v74, v77, v75);
											continue 'l17;
										} else {
											(v37, v38) = (v74, v75);
											break 'b9;
										}
									} else {
										(v37, v38) = (v74, v75);
										break 'b9;
									}
								} else {
									(v37, v38) = (v74, v75);
									break 'b9;
								}
							}
						} else {
							(v37, v38) = (v21, v22);
							break 'b9;
						}
					} else {
						(v37, v38) = (v21, v22);
						break 'b9;
					}
				}
				if v24 {
					v90 = v20.wrapping_add(2048u32);
					if v24 {
						if ((v90 < a2)) {
							(v20, v21, v22) = (v90, v37, v38);
							continue 'l3;
						} else {
							v26 = v37;
							break 'b4;
						}
					} else {
						v26 = v37;
						break 'b4;
					}
				} else {
					v26 = v37;
					break 'b4;
				}
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v26;
}

