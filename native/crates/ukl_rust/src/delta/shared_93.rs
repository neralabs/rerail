//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_count_items_inner`, called.
pub(super) unsafe fn ice52a429d8b7d68a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `order_seal_items_n`, called.
pub(super) unsafe fn ice5524ba69dfb968(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	i5f79f815a7db2ca9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 2]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `wave_gate_pick_items_inner`, called.
pub(super) unsafe fn ice59892e224644ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
									v172 = i36bac059c149832c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
		i11771ecdd36f6ec2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `bi_kept`, called.
pub(super) unsafe fn ice67457db83006cf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	'b3: {
		v0 = k;
		v5 = (((a1 as u64)) as *const u32).read_unaligned();
		v7 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v8 = i56c6c5838fdb2dd0(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, v5, a2);
		v9 = v8;
		v10 = and_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i56c6c5838fdb2dd0(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v10, a0, v7, a2);
			v14 = bsl_r(v10, v13, v8);
			v17 = v14;
			break 'b3;
		} else {
			v17 = v8;
			break 'b3;
		}
	}
	return v17;
}

/// `ic_runs`, called.
pub(super) unsafe fn ice94b55fcad2b447(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `wv_xwalk`, called.
pub(super) unsafe fn icee211eeedd8206b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v28: i32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v283: u64;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v291: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v325: R<2>;
	let mut v326: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v335: bool;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v402: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v350: u64;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v355: R<2>;
	let mut v464: R<4>;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v182: bool;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v478: bool;
	let mut v530: u64;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v367: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v206: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v391: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v548: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v566: R<2>;
	let mut v615: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v630: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v645: R<4>;
	let mut v647: R<4>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v655: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v669: bool;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v612: R<2>;
	let mut v681: R<4>;
	let mut v682: R<4>;
	let mut v684: R<4>;
	let mut v687: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v785: bool;
	let mut v695: bool;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v700: R<2>;
	let mut v701: R<4>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v803: R<2>;
	let mut v715: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v816: R<2>;
	let mut v726: R<4>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v730: R<2>;
	let mut v733: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v821: R<2>;
	let mut v823: R<2>;
	let mut v826: R<2>;
	let mut v738: R<2>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: bool;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v748: R<2>;
	let mut v750: R<2>;
	let mut v753: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v767: R<2>;
	let mut v768: bool;
	let mut v858: R<2>;
	let mut v775: R<2>;
	'b5: {
		v3 = k;
		v12 = 0u32;
		v28 = 0i32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i78fd414b0a711999(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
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
						v78 = i61002b1215c95699(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = id930446662487097(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, v33, v79, v44);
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
									v105 = i8d5b8311b9081536(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v12 as u32);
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
						v126 = and_r(v116, ceq_r(v123, splat(4294967295u32 as u32)));
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b29: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v135, a0, v123);
									v143 = v140;
									break 'b29;
								} else {
									v143 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v144 = bsl_r(v136, splat(0u32 as u32), v143);
								v145 = id930446662487097(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v33, v79, v44);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v130, v150);
								v152 = any(&v151);
								if v152 {
									v154 = (((v68 as u64)) as *const u32).read_unaligned();
									v161 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v151, splat(if ((((v161 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v149);
									v167 = v164;
									break 'b41;
								} else {
									v167 = v149;
									break 'b41;
								}
							}
							v168 = fla(cx.fp as u64 + 12288, 368);
							v169 = fla(cx.fp as u64 + 24064, 368);
							if591bf01b5c3752d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, a0, a1, v44, v78);
							v171 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v130, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v130, 368);
							ied16c6fc4a84c810(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, splat64(a0 as u64), v168, v44, v145);
							v175 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v168);
							(v177, v178, v179, v180, v181) = (v130, v175, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b62: {
									v182 = any(&v177);
									if v182 {
										v191 = cne_r(v178, splat(4294967295u32 as u32));
										v192 = and_r(v177, v191);
										v193 = any(&v192);
										if v193 {
											'b81: {
												v196 = and_r(v192, v134);
												v197 = any(&v196);
												if v197 {
													'b87: {
														v200 = cge_r(v178, v144);
														v201 = v200;
														v202 = bic_r(v196, v201);
														v203 = any(&v202);
														if v203 {
															v213 = id83417a3e858239b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v202, a0, v123, v178);
															v215 = bsl_r(v202, ceq_r(v213, R([vdupq_n_u32(0); 2])), v200);
															v218 = v215;
															break 'b87;
														} else {
															v218 = v200;
															break 'b87;
														}
													}
													v219 = bsl_r(v196, v218, v116);
													v206 = v219;
													break 'b81;
												} else {
													v206 = v116;
													break 'b81;
												}
											}
											'b98: {
												v207 = v206;
												v208 = and_r(v192, v207);
												v209 = bic_r(v192, v208);
												v210 = bic_r(v209, v179);
												v211 = any(&v210);
												if v211 {
													v221 = i827be7d53dc42ba1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, a0, a1, v44, v78, v178);
													v223 = ceq_r(v221, R([vdupq_n_u32(0); 2]));
													v224 = and_r(v210, v223);
													v225 = orr_r(v208, v224);
													v226 = bic_r(v210, v225);
													v227 = bic_r(v226, v179);
													v228 = any(&v227);
													if v228 {
														'b115: {
															v237 = cne_r(v145, splat(4294967295u32 as u32));
															v238 = v237;
															v239 = and_r(v227, v238);
															v240 = any(&v239);
															if v240 {
																v243 = id2d664046ccea709(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v239, a0, v33, v79, v44, v145, v78, v178, v167);
																v245 = bsl_r(v239, ceq_r(v243, R([vdupq_n_u32(0); 2])), v237);
																v248 = v245;
																break 'b115;
															} else {
																v248 = v237;
																break 'b115;
															}
														}
														v249 = v248;
														v250 = and_r(v227, v249);
														v251 = orr_r(v225, v250);
														v252 = bic_r(v227, v251);
														v253 = bic_r(v252, v179);
														v254 = any(&v253);
														if v254 {
															v256 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v253, splat64(a0 as u64), a1, v178, splat((1i64 as i32) as u32), splat64(a3 as u64), splat(a4 as u32), v180);
															v257 = bsl_r(v253, v256, v180);
															if a2 {
																v260 = bsl_r(v253, v256, v181);
																v261 = orr_r(v179, v253);
																(v231, v232, v233) = (v261, v257, v260);
																break 'b98;
															} else {
																(v231, v232, v233) = (v179, v257, v181);
																break 'b98;
															}
														} else {
															(v231, v232, v233) = (v179, v180, v181);
															break 'b98;
														}
													} else {
														(v231, v232, v233) = (v179, v180, v181);
														break 'b98;
													}
												} else {
													(v231, v232, v233) = (v179, v180, v181);
													break 'b98;
												}
											}
											v234 = bic_r(v192, v231);
											v235 = any(&v234);
											if v235 {
												v264 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v234, v168);
												v265 = bsl_r(v234, v264, v178);
												(v177, v178, v179, v180, v181) = (v234, v265, v231, v232, v233);
												continue 'l47;
											} else {
												(v184, v185, v186) = (v231, v232, v233);
												break 'b62;
											}
										} else {
											(v184, v185, v186) = (v179, v180, v181);
											break 'b62;
										}
									} else {
										(v184, v185, v186) = (v179, v180, v181);
										break 'b62;
									}
								}
								v187 = bic_r(v130, v184);
								v188 = any(&v187);
								if v188 {
									'b90: {
										v269 = cne_r(v145, splat(4294967295u32 as u32));
										v270 = and_r(v187, v269);
										v271 = bic_r(v187, v269);
										v272 = any(&v270);
										if v272 {
											v275 = idf7f3972fee42018(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v270, a0, a1, v145, a2, a3, a4, v185);
											v278 = v275;
											break 'b90;
										} else {
											v278 = splat(v12 as u32);
											break 'b90;
										}
									}
									v280 = bsl_r(v187, bsl_r(v271, v185, v278), v186);
									v281 = orr_r(v184, v187);
									(v87, v88, v89) = (v281, v280, v185);
									break 'b8;
								} else {
									(v87, v88, v89) = (v184, v186, v185);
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
					v283 = a0.wrapping_add(208u64);
					v284 = if0cc618b24a73e89(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v90, v33, v283, v44);
					v286 = cne_r(v284, splat(4294967295u32 as u32));
					v287 = and_r(v90, v286);
					v288 = any(&v287);
					if v288 {
						v291 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 8], &v287, 48);
						v293 = fla(cx.fp as u64 + 36872, 48);
						v294 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v299 = lda_u32(add64(v294, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v284)), R([vdupq_n_u32(0); 2]))), v287);
						v300 = ib3802049aec2c3c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v287, v283, v284);
						v302 = cge_r(v299, v300);
						v303 = and_r(v287, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v88);
						v305 = orr_r(v87, v303);
						v306 = bic_r(v287, v305);
						v307 = any(&v306);
						if v307 {
							v316 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v283 as u64); 8], &v306, 48);
							v318 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v319 = fla(cx.fp as u64 + 42520, 48);
							v320 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v325 = lda_u32(add64(v318, mul64(cat_w(add_r(v320, v284), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v306);
							v326 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v306, a0, v325);
							(v329, v330, v331, v332, v333, v334) = (v306, v299, v305, splat(v28 as u32), v89, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b48: {
												v350 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, a0);
												if ((v350 != 0u64)) {
													{ let b = bits(&v346); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v350.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v358 = i140027fdb6449570(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, splat64(a0 as u64), a1, v326, v330);
												v360 = ceq_r(v358, R([vdupq_n_u32(0); 2]));
												v361 = and_r(v346, v360);
												v362 = bic_r(v346, v361);
												v363 = bic_r(v362, v331);
												v364 = any(&v363);
												if v364 {
													v367 = lda_u64(add64(v326, splat64(600u64 as u64)), v363);
													v373 = lda_u32(add64(v326, add64(v367, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 2])))), v363);
													v374 = bsl_r(v363, v373, v332);
													v375 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v363, splat64(a0 as u64), a1, v330, v374, splat64(a3 as u64), splat(a4 as u32), v333);
													v376 = bsl_r(v363, v375, v333);
													if a2 {
														v386 = bsl_r(v363, v375, v334);
														v387 = orr_r(v331, v363);
														(v379, v380, v381, v382) = (v387, v374, v376, v386);
														break 'b65;
													} else {
														(v379, v380, v381, v382) = (v331, v374, v376, v334);
														break 'b65;
													}
												} else {
													(v379, v380, v381, v382) = (v331, v332, v333, v334);
													break 'b65;
												}
											}
											v383 = bic_r(v346, v379);
											v384 = any(&v383);
											if v384 {
												v391 = bsl_r(v383, add_r(v330, splat(1u32 as u32)), v330);
												(v329, v330, v331, v332, v333, v334) = (v383, v391, v379, v380, v381, v382);
												continue 'l26;
											} else {
												(v337, v338, v339) = (v379, v381, v382);
												break 'b38;
											}
										} else {
											(v337, v338, v339) = (v331, v333, v334);
											break 'b38;
										}
									} else {
										(v337, v338, v339) = (v331, v333, v334);
										break 'b38;
									}
								}
								v340 = bic_r(v306, v337);
								v341 = bsl_r(v340, v338, v339);
								v342 = orr_r(v337, v340);
								(v310, v311, v312) = (v342, v341, v338);
								break 'b23;
							}
						} else {
							(v310, v311, v312) = (v305, v304, v89);
							break 'b23;
						}
					} else {
						(v310, v311, v312) = (v87, v88, v89);
						break 'b23;
					}
				}
				v313 = bic_r(v90, v310);
				v314 = any(&v313);
				if v314 {
					v394 = fla(cx.fp as u64 + 36864, 48);
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 8], &v313, 48);
					v396 = fla(cx.fp as u64 + 36896, 48);
					v397 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
					v398 = cle_r(v397, splat(1u32 as u32));
					v399 = v398;
					v400 = bic_r(v313, v399);
					v401 = fla(cx.fp as u64 + 36900, 48);
					v402 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
					v406 = ceq_r(orr_r(v398, ceq_r(v402, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v407 = and_r(v313, v406);
					v408 = bsl_r(v407, splat(0u32 as u32), v311);
					v409 = orr_r(v310, v407);
					v410 = bic_r(v313, v409);
					v411 = any(&v410);
					if v411 {
						'b46: {
							v414 = mul_r(splat(8u32 as u32), v44);
							v417 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(2u32 as u32))));
							v420 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v417), 1);
							v423 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(3u32 as u32))));
							v426 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v423), 1);
							v427 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0, v420);
							v428 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v410, v51), 1);
							v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v433 = bic_r(v410, v432);
							v435 = bsl_r(v433, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v436 = ie4cfad0f014ab1c8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0);
							v437 = v435;
							v438 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v437, splat(if v436 { u32::MAX } else { 0 }));
							v439 = sub_r(R([vdupq_n_u32(0); 2]), v437);
							v440 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v439, splat(if v436 { u32::MAX } else { 0 }));
							v442 = ceq_r(v426, splat(4294967295u32 as u32));
							v443 = and_r(v410, v442);
							v444 = any(&v443);
							if v444 {
								v447 = ceq_r(v420, splat(4294967295u32 as u32));
								v450 = orr_r(v447, ceq_r(v440, R([vdupq_n_u32(0); 2])));
								v451 = and_r(v443, v450);
								v452 = bsl_r(v451, splat(0u32 as u32), v408);
								v453 = orr_r(v409, v451);
								v454 = bic_r(v443, v453);
								v455 = any(&v454);
								if v455 {
									v464 = fla(cx.fp as u64 + 12544, 368);
									v465 = fla(cx.fp as u64 + 24320, 368);
									i86a79ec3fb1deacf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v420);
									v467 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v454, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v454, 368);
									v470 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v464);
									(v473, v474, v475, v476, v477) = (v454, v470, v453, v312, v452);
									'l49: loop {
										'b68: {
											v478 = any(&v473);
											if v478 {
												v488 = cne_r(v474, splat(4294967295u32 as u32));
												v489 = and_r(v473, v488);
												v490 = any(&v489);
												if v490 {
													'b84: {
														v493 = i827be7d53dc42ba1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v489, a0, a1, v44, v420, v474);
														v494 = ceq_r(v493, R([vdupq_n_u32(0); 2]));
														v495 = v494;
														v496 = bic_r(v489, v495);
														v497 = any(&v496);
														if v497 {
															v500 = i6d88a9e3720172b1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v496, a0, a1, v44, v474, (-1i64 as i32));
															v502 = bsl_r(v496, ceq_r(v500, R([vdupq_n_u32(0); 2])), v494);
															v505 = v502;
															break 'b84;
														} else {
															v505 = v494;
															break 'b84;
														}
													}
													'b101: {
														v506 = v505;
														v507 = and_r(v489, v506);
														v508 = bic_r(v489, v507);
														v509 = bic_r(v508, v475);
														v510 = any(&v509);
														if v510 {
															v512 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, splat64(a0 as u64), a1, v474, v439, splat64(a3 as u64), splat(a4 as u32), v476);
															v513 = bsl_r(v509, v512, v476);
															if a2 {
																v522 = bsl_r(v509, v512, v477);
																v523 = orr_r(v475, v509);
																(v516, v517, v518) = (v523, v513, v522);
																break 'b101;
															} else {
																(v516, v517, v518) = (v475, v513, v477);
																break 'b101;
															}
														} else {
															(v516, v517, v518) = (v475, v476, v477);
															break 'b101;
														}
													}
													v519 = bic_r(v489, v516);
													v520 = any(&v519);
													if v520 {
														v526 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v519, v464);
														v527 = bsl_r(v519, v526, v474);
														(v473, v474, v475, v476, v477) = (v519, v527, v516, v517, v518);
														continue 'l49;
													} else {
														(v480, v481, v482) = (v516, v517, v518);
														break 'b68;
													}
												} else {
													(v480, v481, v482) = (v475, v476, v477);
													break 'b68;
												}
											} else {
												(v480, v481, v482) = (v475, v476, v477);
												break 'b68;
											}
										}
										v483 = bic_r(v454, v480);
										v484 = bsl_r(v483, v481, v482);
										v485 = orr_r(v480, v483);
										(v458, v459, v460) = (v485, v481, v484);
										break 'b46;
									}
								} else {
									(v458, v459, v460) = (v453, v312, v452);
									break 'b46;
								}
							} else {
								(v458, v459, v460) = (v409, v312, v408);
								break 'b46;
							}
						}
						v461 = bic_r(v410, v458);
						v462 = any(&v461);
						if v462 {
							'b69: {
								v530 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v461, a0);
								v531 = v438;
								v532 = and_r(v461, v531);
								v533 = bic_r(v461, v531);
								v534 = any(&v532);
								if v534 {
									v537 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v532, a0, v426);
									v540 = v537;
									break 'b69;
								} else {
									v540 = splat(v12 as u32);
									break 'b69;
								}
							}
							v541 = bsl_r(v533, v427, v540);
							(v543, v544, v545, v546, v547) = (v461, v427, v458, v459, v460);
							'l78: loop {
								'b95: {
									v548 = any(&v543);
									if v548 {
										v557 = clt_r(v544, v541);
										v558 = and_r(v543, v557);
										v559 = any(&v558);
										if v559 {
											'b112: {
												if ((v530 != 0u64)) {
													{ let b = bits(&v558); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v569 = id83417a3e858239b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v558, a0, v426, v544);
												v570 = ceq_r(v569, R([vdupq_n_u32(0); 2]));
												v571 = v570;
												v572 = bic_r(v558, v571);
												v573 = any(&v572);
												if v573 {
													v575 = i827be7d53dc42ba1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v572, a0, a1, v44, v426, v544);
													v577 = bsl_r(v572, ceq_r(v575, R([vdupq_n_u32(0); 2])), v570);
													v580 = v577;
													break 'b121;
												} else {
													v580 = v570;
													break 'b121;
												}
											}
											'b131: {
												v581 = v580;
												v582 = bic_r(v558, v581);
												v583 = any(&v582);
												if v583 {
													v585 = i6d88a9e3720172b1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v582, a0, a1, v44, v544, (1i64 as i32));
													v587 = bsl_r(v582, ceq_r(v585, R([vdupq_n_u32(0); 2])), v580);
													v590 = v587;
													break 'b131;
												} else {
													v590 = v580;
													break 'b131;
												}
											}
											'b140: {
												v591 = v590;
												v592 = and_r(v558, v591);
												v593 = bic_r(v558, v592);
												v594 = bic_r(v593, v545);
												v595 = any(&v594);
												if v595 {
													v597 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v594, splat64(a0 as u64), a1, v544, v437, splat64(a3 as u64), splat(a4 as u32), v546);
													v598 = bsl_r(v594, v597, v546);
													if a2 {
														v607 = bsl_r(v594, v597, v547);
														v608 = orr_r(v545, v594);
														(v601, v602, v603) = (v608, v598, v607);
														break 'b140;
													} else {
														(v601, v602, v603) = (v545, v598, v547);
														break 'b140;
													}
												} else {
													(v601, v602, v603) = (v545, v546, v547);
													break 'b140;
												}
											}
											v604 = bic_r(v558, v601);
											v605 = any(&v604);
											if v605 {
												v612 = bsl_r(v604, add_r(v544, splat(1u32 as u32)), v544);
												(v543, v544, v545, v546, v547) = (v604, v612, v601, v602, v603);
												continue 'l78;
											} else {
												(v550, v551, v552) = (v601, v602, v603);
												break 'b95;
											}
										} else {
											(v550, v551, v552) = (v545, v546, v547);
											break 'b95;
										}
									} else {
										(v550, v551, v552) = (v545, v546, v547);
										break 'b95;
									}
								}
								v553 = bic_r(v461, v550);
								v554 = any(&v553);
								if v554 {
									v615 = ceq_r(v420, splat(4294967295u32 as u32));
									v618 = orr_r(v615, ceq_r(v440, R([vdupq_n_u32(0); 2])));
									v619 = and_r(v553, v618);
									v620 = bsl_r(v619, v551, v552);
									v621 = orr_r(v550, v619);
									v622 = bic_r(v553, v621);
									v623 = any(&v622);
									if v623 {
										(v628, v629) = (v622, v426);
										'l118: loop {
											'b130: {
												v630 = any(&v628);
												if v630 {
													v637 = cne_r(v629, splat(4294967295u32 as u32));
													v640 = and_r(v637, cne_r(v629, v420));
													v641 = and_r(v628, v640);
													v642 = any(&v641);
													if v642 {
														v645 = fla(cx.fp as u64 + 13056, 80);
														ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v641, a0, v629);
														v647 = fla(cx.fp as u64 + 45568, 80);
														cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v641, 80);
														v650 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v651 = bsl_r(v641, v650, v629);
														v652 = bic_r(v641, v621);
														(v628, v629) = (v652, v651);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v633 = ceq_r(v629, v420);
												v634 = and_r(v622, v633);
												v635 = any(&v634);
												if v635 {
													v655 = bsl_r(v634, v426, v629);
													(v664, v665, v666, v667, v668) = (v634, v655, v621, v551, v620);
													'l136: loop {
														'b149: {
															v669 = any(&v664);
															if v669 {
																v676 = cne_r(v665, v420);
																v677 = and_r(v664, v676);
																v678 = any(&v677);
																if v678 {
																	v681 = fla(cx.fp as u64 + 13056, 80);
																	v682 = fla(cx.fp as u64 + 15616, 80);
																	ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, a0, v665);
																	v684 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v677, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v677, 80);
																	v687 = ie9cddeb60a0e0146(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, v681);
																	(v690, v691, v692, v693, v694) = (v677, splat(0u32 as u32), v666, v667, v668);
																	'l151: loop {
																		'b161: {
																			v695 = any(&v690);
																			if v695 {
																				v706 = clt_r(v691, v687);
																				v707 = and_r(v690, v706);
																				v708 = any(&v707);
																				if v708 {
																					'b167: {
																						if ((v530 != 0u64)) {
																							{ let b = bits(&v707); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v718 = i6528bee2b7c37c04(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v707, splat64(a0 as u64), v681, v691);
																						v719 = ceq_r(v718, splat(4294967295u32 as u32));
																						v721 = orr_r(v719, cge_r(v718, v427));
																						v722 = v721;
																						v723 = bic_r(v707, v722);
																						v724 = any(&v723);
																						if v724 {
																							v726 = fla(cx.fp as u64 + 13108, 80);
																							v727 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v728 = id83417a3e858239b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v723, a0, v727, v718);
																							v730 = bsl_r(v723, ceq_r(v728, R([vdupq_n_u32(0); 2])), v721);
																							v733 = v730;
																							break 'b173;
																						} else {
																							v733 = v721;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v734 = v733;
																						v735 = bic_r(v707, v734);
																						v736 = any(&v735);
																						if v736 {
																							v738 = i827be7d53dc42ba1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v735, a0, a1, v44, v420, v718);
																							v740 = bsl_r(v735, ceq_r(v738, R([vdupq_n_u32(0); 2])), v733);
																							v743 = v740;
																							break 'b179;
																						} else {
																							v743 = v733;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v744 = v743;
																						v745 = bic_r(v707, v744);
																						v746 = any(&v745);
																						if v746 {
																							v748 = i6d88a9e3720172b1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v745, a0, a1, v44, v718, (-1i64 as i32));
																							v750 = bsl_r(v745, ceq_r(v748, R([vdupq_n_u32(0); 2])), v743);
																							v753 = v750;
																							break 'b185;
																						} else {
																							v753 = v743;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v754 = v753;
																						v755 = and_r(v707, v754);
																						v756 = bic_r(v707, v755);
																						v757 = bic_r(v756, v692);
																						v758 = any(&v757);
																						if v758 {
																							v760 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v757, splat64(a0 as u64), a1, v718, v439, splat64(a3 as u64), splat(a4 as u32), v693);
																							v761 = bsl_r(v757, v760, v693);
																							if a2 {
																								v770 = bsl_r(v757, v760, v694);
																								v771 = orr_r(v692, v757);
																								(v764, v765, v766) = (v771, v761, v770);
																								break 'b195;
																							} else {
																								(v764, v765, v766) = (v692, v761, v694);
																								break 'b195;
																							}
																						} else {
																							(v764, v765, v766) = (v692, v693, v694);
																							break 'b195;
																						}
																					}
																					v767 = bic_r(v707, v764);
																					v768 = any(&v767);
																					if v768 {
																						v775 = bsl_r(v767, add_r(v691, splat(1u32 as u32)), v691);
																						(v690, v691, v692, v693, v694) = (v767, v775, v764, v765, v766);
																						continue 'l151;
																					} else {
																						(v697, v698, v699) = (v764, v765, v766);
																						break 'b161;
																					}
																				} else {
																					(v697, v698, v699) = (v692, v693, v694);
																					break 'b161;
																				}
																			} else {
																				(v697, v698, v699) = (v692, v693, v694);
																				break 'b161;
																			}
																		}
																		v700 = bic_r(v677, v697);
																		v701 = fla(cx.fp as u64 + 13108, 80);
																		v702 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																		v703 = bsl_r(v700, v702, v665);
																		(v664, v665, v666, v667, v668) = (v700, v703, v697, v698, v699);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v671 = bic_r(v634, v666);
														v672 = bsl_r(v671, v667, v668);
														v673 = orr_r(v666, v671);
														(v658, v659, v660) = (v673, v667, v672);
														break 'b137;
													}
												} else {
													(v658, v659, v660) = (v621, v551, v620);
													break 'b137;
												}
											}
											v661 = bic_r(v622, v658);
											v662 = any(&v661);
											if v662 {
												(v780, v781, v782, v783, v784) = (v661, splat(0u32 as u32), v658, v659, v660);
												'l150: loop {
													'b158: {
														v785 = any(&v780);
														if v785 {
															v794 = clt_r(v781, v427);
															v795 = and_r(v780, v794);
															v796 = any(&v795);
															if v796 {
																'b166: {
																	if ((v530 != 0u64)) {
																		{ let b = bits(&v795); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v806 = id83417a3e858239b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v795, a0, v420, v781);
																	v807 = ceq_r(v806, R([vdupq_n_u32(0); 2]));
																	v808 = v807;
																	v809 = bic_r(v795, v808);
																	v810 = any(&v809);
																	if v810 {
																		v812 = id83417a3e858239b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v809, a0, v426, v781);
																		v813 = bsl_r(v809, v812, v807);
																		v816 = v813;
																		break 'b172;
																	} else {
																		v816 = v807;
																		break 'b172;
																	}
																}
																'b178: {
																	v817 = v816;
																	v818 = bic_r(v795, v817);
																	v819 = any(&v818);
																	if v819 {
																		v821 = i827be7d53dc42ba1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v44, v420, v781);
																		v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 2])), v816);
																		v826 = v823;
																		break 'b178;
																	} else {
																		v826 = v816;
																		break 'b178;
																	}
																}
																'b184: {
																	v827 = v826;
																	v828 = bic_r(v795, v827);
																	v829 = any(&v828);
																	if v829 {
																		v831 = i6d88a9e3720172b1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v44, v781, (-1i64 as i32));
																		v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 2])), v826);
																		v836 = v833;
																		break 'b184;
																	} else {
																		v836 = v826;
																		break 'b184;
																	}
																}
																'b192: {
																	v837 = v836;
																	v838 = and_r(v795, v837);
																	v839 = bic_r(v795, v838);
																	v840 = bic_r(v839, v782);
																	v841 = any(&v840);
																	if v841 {
																		v843 = i65f37ef520423f8b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, splat64(a0 as u64), a1, v781, v439, splat64(a3 as u64), splat(a4 as u32), v783);
																		v844 = bsl_r(v840, v843, v783);
																		if a2 {
																			v853 = bsl_r(v840, v843, v784);
																			v854 = orr_r(v782, v840);
																			(v847, v848, v849) = (v854, v844, v853);
																			break 'b192;
																		} else {
																			(v847, v848, v849) = (v782, v844, v784);
																			break 'b192;
																		}
																	} else {
																		(v847, v848, v849) = (v782, v783, v784);
																		break 'b192;
																	}
																}
																v850 = bic_r(v795, v847);
																v851 = any(&v850);
																if v851 {
																	v858 = bsl_r(v850, add_r(v781, splat(1u32 as u32)), v781);
																	(v780, v781, v782, v783, v784) = (v850, v858, v847, v848, v849);
																	continue 'l150;
																} else {
																	(v787, v788, v789) = (v847, v848, v849);
																	break 'b158;
																}
															} else {
																(v787, v788, v789) = (v782, v783, v784);
																break 'b158;
															}
														} else {
															(v787, v788, v789) = (v782, v783, v784);
															break 'b158;
														}
													}
													v790 = bic_r(v661, v787);
													v791 = bsl_r(v790, v788, v789);
													v63 = v791;
													break 'b5;
												}
											} else {
												v63 = v660;
												break 'b5;
											}
										}
									} else {
										v63 = v620;
										break 'b5;
									}
								} else {
									v63 = v552;
									break 'b5;
								}
							}
						} else {
							v63 = v460;
							break 'b5;
						}
					} else {
						v63 = v408;
						break 'b5;
					}
				} else {
					v63 = v311;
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

/// `consolidate_place_items_inner`, called.
pub(super) unsafe fn icefea6df9628f9f9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
									v172 = ia9fa07bb772301e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
		ie46091f803807306(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `docs_of_docs_of_items_inner`, called.
pub(super) unsafe fn icf27f5a2ae371d9d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0af4cf9666a414f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `drop_parts_header_items`'s chunk of every lane.
pub(super) unsafe fn icf49955e5b66455a(cx: Cx) {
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
	id7290cf2fac2c08a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_replace_items`'s chunk of every lane.
pub(super) unsafe fn icf5a3d9631145377(cx: Cx) {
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
	i375310cf5eb55865(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_inner`, called.
pub(super) unsafe fn icf8cf695ae5ad7fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v37: u32;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v88: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v222: bool;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v217: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v225: R<2>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v281: R<2>;
	v7 = k;
	v37 = 0u32;
	v53 = (l64(a3)[first(&v7)] as u64);
	v55 = eq64(a3, splat64(v53 as u64));
	v56 = bic_r(v7, v55);
	v57 = any(&v56);
	if v57 {
		v59 = (cx.fp as u64 + 7936);
		v60 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v62 = (cx.fp as u64 + 39424);
		{ let f = [(v62 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v60 as u64) as *mut u8, 176); }
		{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v59 as u64) as *mut u8, 176); }
		v65 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, a27);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v7, v67);
		v69 = bic_r(v7, v68);
		v70 = any(&v69);
		if v70 {
			'b7: {
				v74 = (words2(v65)[first(&v69)] as u32);
				v75 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v69, a5, a3, v74);
				v77 = lda_u32(add64(a3, splat64(12u64 as u64)), v69);
				v82 = bsl_w(v69, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v65, v77), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v84 = lda_u32(add64(a3, splat64(16u64 as u64)), v69);
				v88 = bsl_w(v69, add64(splat64(a2 as u64), cat_w(mul_r(v65, v84), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v94 = mul64(cat_w(mul_r(v65, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v96 = bsl_w(v69, add64(splat64(a4 as u64), v94), splat64(a4 as u64));
				v98 = bsl_w(v69, add64(splat64(a5 as u64), v94), splat64(a5 as u64));
				v101 = add_r(mul_r(sub_r(splat(a27 as u32), v75), splat(8u32 as u32)), a28);
				v102 = lda_u32(a3, v69);
				v107 = lda_u32(add64(v96, mul64(cat_w(add_r(splat(0u32 as u32), v102), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v69);
				v108 = cge_r(v101, v107);
				v109 = v108;
				v110 = bic_r(v69, v109);
				v111 = any(&v110);
				if v111 {
					v115 = lda_u32(add64(v98, splat64(360u64 as u64)), v110);
					v116 = cne_r(v115, splat(0u32 as u32));
					v117 = v116;
					v118 = bic_r(v110, v117);
					v120 = lda_u32(add64(v98, splat64(364u64 as u64)), v118);
					v123 = bsl_r(v110, orr_r(v116, cne_r(v120, splat(0u32 as u32))), v108);
					v126 = v123;
					break 'b7;
				} else {
					v126 = v108;
					break 'b7;
				}
			}
			v127 = v126;
			v128 = and_r(v69, v127);
			v129 = orr_r(v68, v128);
			v130 = bic_r(v69, v129);
			v131 = any(&v130);
			if v131 {
				v134 = lda_u32(add64(v82, splat64(4u64 as u64)), v130);
				v135 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v130, v59, v134);
				v137 = lda_u32(add64(v82, splat64(0u64 as u64)), v130);
				v138 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v130, v59, v137);
				v139 = lda_u32(v88, v130);
				(v142, v143, v144, v145, v146, v147, v148, v149, v150, v151) = (v130, splat(0u32 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v152 = any(&v142);
						if v152 {
							v158 = lda_u32(add64(v135, splat64(320u64 as u64)), v142);
							v159 = bsl_r(v142, v158, v144);
							v161 = clt_r(v143, v159);
							v162 = and_r(v142, v161);
							v163 = any(&v162);
							if v163 {
								'b19: {
									v166 = add64(v135, splat64(324u64 as u64));
									v167 = lda_u32(v166, v162);
									v168 = bsl_r(v162, v167, v145);
									v173 = bsl_r(v162, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v168, v143), splat(3u32 as u32)))), v146);
									v176 = lda_u32(add64(v135, cat_w(v173, R([vdupq_n_u32(0); 2]))), v162);
									v179 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
									v180 = and_r(v162, v179);
									v181 = any(&v180);
									if v181 {
										v184 = lda_u32(v166, v180);
										v185 = bsl_r(v180, v184, v147);
										v190 = bsl_r(v180, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v185, v143), splat(0u32 as u32)))), v148);
										v193 = lda_u32(add64(v135, cat_w(v190, R([vdupq_n_u32(0); 2]))), v180);
										v194 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v180, v138, v193, v139);
										v198 = lda_u32(add64(v138, cat_w(add_r(v194, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v180);
										v199 = bsl_r(v180, v198, v149);
										v201 = bsl_r(v180, add_r(v150, splat(1u32 as u32)), v150);
										v203 = cgt_r(v199, v151);
										v204 = and_r(v180, v203);
										v205 = bsl_r(v204, v199, v151);
										(v208, v209, v210, v211, v212) = (v185, v190, v199, v201, v205);
										break 'b19;
									} else {
										(v208, v209, v210, v211, v212) = (v147, v148, v149, v150, v151);
										break 'b19;
									}
								}
								v213 = bic_r(v162, v129);
								v214 = any(&v213);
								if v214 {
									v217 = bsl_r(v213, add_r(v143, splat(1u32 as u32)), v143);
									(v142, v143, v144, v145, v146, v147, v148, v149, v150, v151) = (v213, v217, v159, v168, v173, v208, v209, v210, v211, v212);
									continue 'l10;
								} else {
									(v154, v155) = (v211, v212);
									break 'b15;
								}
							} else {
								(v154, v155) = (v150, v151);
								break 'b15;
							}
						} else {
							(v154, v155) = (v150, v151);
							break 'b15;
						}
					}
					(v220, v221) = (v130, splat(16u32 as u32));
					'l18: loop {
						'b26: {
							v222 = any(&v220);
							if v222 {
								v241 = clt_r(v221, mul_r(splat(2u32 as u32), v154));
								v242 = and_r(v220, v241);
								v243 = any(&v242);
								if v243 {
									v247 = bsl_r(v242, mul_r(v221, splat(2u32 as u32)), v221);
									v248 = bic_r(v242, v129);
									(v220, v221) = (v248, v247);
									continue 'l18;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v225 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v221));
						v229 = cat_w(add_r(v225, mul_r(mul_r(splat(8u32 as u32), v155), v221)), R([vdupq_n_u32(0); 2]));
						v230 = (l64(v98)[first(&v130)] as u64);
						v231 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v130, v230, 4u32, v229);
						v233 = ceq_r(v231, R([vdupq_n_u32(0); 2]));
						v234 = and_r(v130, v233);
						v235 = orr_r(v129, v234);
						v236 = bic_r(v130, v235);
						v237 = any(&v236);
						if v237 {
							v252 = lda_u32(add64(v82, splat64(16u64 as u64)), v236);
							v253 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v236, v59, v252);
							sta_u32(add64(v253, splat64(320u64 as u64)), v236, v221);
							sta_u32(add64(v253, splat64(324u64 as u64)), v236, v155);
							(v260, v261) = (v236, splat(0u32 as u32));
							'l29: loop {
								v262 = any(&v260);
								if v262 {
									v266 = clt_r(v261, mul_r(splat(4u32 as u32), v221));
									v267 = and_r(v260, v266);
									v268 = any(&v267);
									if v268 {
										sta_u32(add64(v253, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v261)), R([vdupq_n_u32(0); 2]))), v267, splat(0u32 as u32));
										v276 = bic_r(v267, v235);
										v277 = any(&v276);
										if v277 {
											v281 = bsl_r(v276, add_r(v261, splat(1u32 as u32)), v261);
											(v260, v261) = (v276, v281);
											continue 'l29;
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
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0e97248c9cbb7bc0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v53, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `seq_b`, called.
pub(super) unsafe fn icf9b8f4241e927bd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) {
	let mut v0: R<2>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v33: u32;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	'b3: {
		v0 = k;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		v28 = fla(cx.fp as u64 + 3840, 32);
		if ((a2 == 0u32)) {
			v33 = 3u32;
			break 'b3;
		} else {
			v33 = 4u32;
			break 'b3;
		}
	}
	{ let i = words2(iota(0)); stj_u32(v0, splat(v33 as u32), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a2 as u32), |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 3860, 32);
	v51 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v54 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v51), 1);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v54, splat(a2 as u32)), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v57 = fla(cx.fp as u64 + 3864, 32);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), splat(a2 as u32)), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v65 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v67 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `k0_relation`, called.
pub(super) unsafe fn icfb88b11b2768e7b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = i954b75713a03b28b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wave_filter_write_items`'s chunk of every lane.
pub(super) unsafe fn icfd3a8909820a5f7(cx: Cx) {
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
	i709768461e14bd02(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `member_serves`, called.
pub(super) unsafe fn id056668dc25a4906(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	'b5: {
		v3 = k;
		v11 = (l64(a0)[first(&v3)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a2, splat(0u32 as u32));
			v19 = and_r(v3, v18);
			v20 = bic_r(v3, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v20), R([vdupq_n_u32(0); 2]));
					v29 = v28;
					v30 = and_r(v20, v29);
					v31 = bic_r(v20, v29);
					v32 = lda_u64(a0, v30);
					v39 = lda_u64(add64(v32, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v30);
					v41 = and_r(ne64(v39, splat64(0u64 as u64)), splat(1));
					v42 = any(&v31);
					if v42 {
						v45 = i9d3074f234c784ec(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2);
						v47 = bsl_r(v31, and_r(v45, splat(1)), v41);
						v50 = v47;
						break 'b8;
					} else {
						v50 = v41;
						break 'b8;
					}
				}
				v52 = bsl_r(v20, cne_r(v50, R([vdupq_n_u32(0); 2])), splat(if false { u32::MAX } else { 0 }));
				v25 = v52;
				break 'b5;
			} else {
				v25 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v23 = i9d66fc07fae4d20e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `semi_change_semi_items_inner`, called.
pub(super) unsafe fn id05fe842294ceb3c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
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
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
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
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `probe_val`, called.
pub(super) unsafe fn id089bf0b1e29a071(cx: Cx, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: i64;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v38: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: u64;
	let mut v76: R<4>;
	let mut v77: R<4>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 2]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v63, v66, v68, and_r((lo::<2, 4>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

