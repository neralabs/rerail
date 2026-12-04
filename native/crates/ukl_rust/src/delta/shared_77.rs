//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_enckeys_items_inner`, called.
pub(super) unsafe fn ic7ba112fcdd0b567(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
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
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i7e14f58657139f2a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `semi_change_semi_items_inner`, called.
pub(super) unsafe fn ic7c19022286fad9d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		i0b92f1281823ff2a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_header_inner`, called.
pub(super) unsafe fn ic8584de69912f3a4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v186: u64;
	let mut v240: bool;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v214: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: u64;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v250: R<4>;
	let mut v251: u64;
	let mut v252: u64;
	let mut v306: bool;
	let mut v296: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v280: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v335: R<4>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v312: u64;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v317: u64;
	let mut v318: u64;
	let mut v372: bool;
	let mut v362: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v346: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v425: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v399: R<4>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v377: R<4>;
	let mut v378: u64;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v438: bool;
	let mut v428: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v412: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v465: R<4>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: u64;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v448: R<4>;
	let mut v449: u64;
	let mut v450: u64;
	let mut v504: bool;
	let mut v494: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v478: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v547: R<4>;
	let mut v548: R<2>;
	let mut v549: R<4>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v557: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v526: R<2>;
	let mut v527: R<4>;
	let mut v528: R<2>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<4>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: R<4>;
	let mut v510: u64;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v514: R<4>;
	let mut v515: u64;
	let mut v516: u64;
	let mut v570: bool;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v544: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v592: R<2>;
	let mut v593: R<4>;
	let mut v594: R<2>;
	let mut v597: R<4>;
	let mut v598: R<2>;
	let mut v599: R<4>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v575: R<4>;
	let mut v576: u64;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v580: R<4>;
	let mut v581: u64;
	let mut v582: u64;
	let mut v628: bool;
	let mut v610: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v650: R<2>;
	let mut v651: R<4>;
	let mut v652: R<2>;
	let mut v655: R<4>;
	let mut v656: R<2>;
	let mut v657: R<4>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v630: R<2>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: R<4>;
	let mut v634: u64;
	let mut v635: R<2>;
	let mut v636: R<4>;
	let mut v638: R<4>;
	let mut v639: u64;
	let mut v640: u64;
	let mut v668: R<2>;
	v13 = k;
	v61 = (l64(a3)[first(&v13)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v13, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 37888);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v13, v75);
		v77 = bic_r(v13, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words2(v73)[first(&v77)] as u32);
				v83 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				'b13: {
					v141 = add64(v96, splat64(16u64 as u64));
					v142 = lda_u32(v141, v138);
					v146 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v147 = and_r(v138, v146);
					v148 = any(&v147);
					if v148 {
						v151 = add64(v90, splat64(52u64 as u64));
						v152 = lda_u32(v151, v147);
						v153 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v147, v67, v152);
						v155 = lda_u32(add64(v153, splat64(324u64 as u64)), v147);
						v157 = lda_u32(add64(v96, splat64(12u64 as u64)), v147);
						v161 = add_r(v155, mul_r(splat(128u32 as u32), add_r(mul_r(v157, splat(8u32 as u32)), splat(0u32 as u32))));
						(v172, v173) = (v147, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v174 = any(&v172);
								if v174 {
									v190 = clt_r(v173, splat(32u32 as u32));
									v191 = and_r(v172, v190);
									v192 = any(&v191);
									if v192 {
										v196 = lda_u32(add64(v90, splat64(20u64 as u64)), v191);
										v197 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v196);
										v198 = mul_r(splat(4u32 as u32), v173);
										v201 = add64(v197, cat_w(add_r(splat(344u32 as u32), v198), R([vdupq_n_u32(0); 2])));
										v202 = lda_u32(v151, v191);
										v203 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v202);
										v207 = lda_u32(add64(v203, cat_w(add_r(v161, v198), R([vdupq_n_u32(0); 2]))), v191);
										sta_u32(v201, v191, v207);
										v209 = bic_r(v191, v137);
										v210 = any(&v209);
										if v210 {
											v214 = bsl_r(v209, add_r(v173, splat(1u32 as u32)), v173);
											(v172, v173) = (v209, v214);
											continue 'l12;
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
							v176 = bic_r(v147, v137);
							v177 = add64(v90, splat64(20u64 as u64));
							v178 = lda_u32(v177, v176);
							v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v67, v178);
							v180 = (((base_on(&v176, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v181 = lda_u32(v177, v176);
							v182 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v180, v181);
							v184 = lda_u64(add64(v182, splat64(24u64 as u64)), v176);
							v185 = (l64(v179)[first(&v176)] as u64);
							v186 = (l64(v184)[first(&v176)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v185, v186);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v164 = lda_u32(v141, v138);
					v168 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v169 = and_r(v138, v168);
					v170 = any(&v169);
					if v170 {
						v217 = add64(v90, splat64(52u64 as u64));
						v218 = lda_u32(v217, v169);
						v219 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v169, v67, v218);
						v221 = lda_u32(add64(v219, splat64(324u64 as u64)), v169);
						v223 = lda_u32(add64(v96, splat64(12u64 as u64)), v169);
						v227 = add_r(v221, mul_r(splat(128u32 as u32), add_r(mul_r(v223, splat(8u32 as u32)), splat(1u32 as u32))));
						(v238, v239) = (v169, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v240 = any(&v238);
								if v240 {
									v256 = clt_r(v239, splat(32u32 as u32));
									v257 = and_r(v238, v256);
									v258 = any(&v257);
									if v258 {
										v262 = lda_u32(add64(v90, splat64(24u64 as u64)), v257);
										v263 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v262);
										v264 = mul_r(splat(4u32 as u32), v239);
										v267 = add64(v263, cat_w(add_r(splat(344u32 as u32), v264), R([vdupq_n_u32(0); 2])));
										v268 = lda_u32(v217, v257);
										v269 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v268);
										v273 = lda_u32(add64(v269, cat_w(add_r(v227, v264), R([vdupq_n_u32(0); 2]))), v257);
										sta_u32(v267, v257, v273);
										v275 = bic_r(v257, v137);
										v276 = any(&v275);
										if v276 {
											v280 = bsl_r(v275, add_r(v239, splat(1u32 as u32)), v239);
											(v238, v239) = (v275, v280);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v242 = bic_r(v169, v137);
							v243 = add64(v90, splat64(24u64 as u64));
							v244 = lda_u32(v243, v242);
							v245 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v67, v244);
							v246 = (((base_on(&v242, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v247 = lda_u32(v243, v242);
							v248 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v246, v247);
							v250 = lda_u64(add64(v248, splat64(24u64 as u64)), v242);
							v251 = (l64(v245)[first(&v242)] as u64);
							v252 = (l64(v250)[first(&v242)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v251, v252);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v230 = lda_u32(v141, v138);
					v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v235 = and_r(v138, v234);
					v236 = any(&v235);
					if v236 {
						v283 = add64(v90, splat64(52u64 as u64));
						v284 = lda_u32(v283, v235);
						v285 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v235, v67, v284);
						v287 = lda_u32(add64(v285, splat64(324u64 as u64)), v235);
						v289 = lda_u32(add64(v96, splat64(12u64 as u64)), v235);
						v293 = add_r(v287, mul_r(splat(128u32 as u32), add_r(mul_r(v289, splat(8u32 as u32)), splat(2u32 as u32))));
						(v304, v305) = (v235, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v306 = any(&v304);
								if v306 {
									v322 = clt_r(v305, splat(32u32 as u32));
									v323 = and_r(v304, v322);
									v324 = any(&v323);
									if v324 {
										v328 = lda_u32(add64(v90, splat64(28u64 as u64)), v323);
										v329 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v328);
										v330 = mul_r(splat(4u32 as u32), v305);
										v333 = add64(v329, cat_w(add_r(splat(344u32 as u32), v330), R([vdupq_n_u32(0); 2])));
										v334 = lda_u32(v283, v323);
										v335 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v334);
										v339 = lda_u32(add64(v335, cat_w(add_r(v293, v330), R([vdupq_n_u32(0); 2]))), v323);
										sta_u32(v333, v323, v339);
										v341 = bic_r(v323, v137);
										v342 = any(&v341);
										if v342 {
											v346 = bsl_r(v341, add_r(v305, splat(1u32 as u32)), v305);
											(v304, v305) = (v341, v346);
											continue 'l32;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								} else {
									break 'b42;
								}
							}
							v308 = bic_r(v235, v137);
							v309 = add64(v90, splat64(28u64 as u64));
							v310 = lda_u32(v309, v308);
							v311 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v67, v310);
							v312 = (((base_on(&v308, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v313 = lda_u32(v309, v308);
							v314 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v312, v313);
							v316 = lda_u64(add64(v314, splat64(24u64 as u64)), v308);
							v317 = (l64(v311)[first(&v308)] as u64);
							v318 = (l64(v316)[first(&v308)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v317, v318);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v296 = lda_u32(v141, v138);
					v300 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v296.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v301 = and_r(v138, v300);
					v302 = any(&v301);
					if v302 {
						v349 = add64(v90, splat64(52u64 as u64));
						v350 = lda_u32(v349, v301);
						v351 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v301, v67, v350);
						v353 = lda_u32(add64(v351, splat64(324u64 as u64)), v301);
						v355 = lda_u32(add64(v96, splat64(12u64 as u64)), v301);
						v359 = add_r(v353, mul_r(splat(128u32 as u32), add_r(mul_r(v355, splat(8u32 as u32)), splat(3u32 as u32))));
						(v370, v371) = (v301, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v372 = any(&v370);
								if v372 {
									v388 = clt_r(v371, splat(32u32 as u32));
									v389 = and_r(v370, v388);
									v390 = any(&v389);
									if v390 {
										v394 = lda_u32(add64(v90, splat64(32u64 as u64)), v389);
										v395 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v394);
										v396 = mul_r(splat(4u32 as u32), v371);
										v399 = add64(v395, cat_w(add_r(splat(344u32 as u32), v396), R([vdupq_n_u32(0); 2])));
										v400 = lda_u32(v349, v389);
										v401 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v400);
										v405 = lda_u32(add64(v401, cat_w(add_r(v359, v396), R([vdupq_n_u32(0); 2]))), v389);
										sta_u32(v399, v389, v405);
										v407 = bic_r(v389, v137);
										v408 = any(&v407);
										if v408 {
											v412 = bsl_r(v407, add_r(v371, splat(1u32 as u32)), v371);
											(v370, v371) = (v407, v412);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v374 = bic_r(v301, v137);
							v375 = add64(v90, splat64(32u64 as u64));
							v376 = lda_u32(v375, v374);
							v377 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v67, v376);
							v378 = (((base_on(&v374, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v379 = lda_u32(v375, v374);
							v380 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v378, v379);
							v382 = lda_u64(add64(v380, splat64(24u64 as u64)), v374);
							v383 = (l64(v377)[first(&v374)] as u64);
							v384 = (l64(v382)[first(&v374)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v383, v384);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v362 = lda_u32(v141, v138);
					v366 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v362.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v367 = and_r(v138, v366);
					v368 = any(&v367);
					if v368 {
						v415 = add64(v90, splat64(52u64 as u64));
						v416 = lda_u32(v415, v367);
						v417 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v367, v67, v416);
						v419 = lda_u32(add64(v417, splat64(324u64 as u64)), v367);
						v421 = lda_u32(add64(v96, splat64(12u64 as u64)), v367);
						v425 = add_r(v419, mul_r(splat(128u32 as u32), add_r(mul_r(v421, splat(8u32 as u32)), splat(4u32 as u32))));
						(v436, v437) = (v367, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v438 = any(&v436);
								if v438 {
									v454 = clt_r(v437, splat(32u32 as u32));
									v455 = and_r(v436, v454);
									v456 = any(&v455);
									if v456 {
										v460 = lda_u32(add64(v90, splat64(36u64 as u64)), v455);
										v461 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v460);
										v462 = mul_r(splat(4u32 as u32), v437);
										v465 = add64(v461, cat_w(add_r(splat(344u32 as u32), v462), R([vdupq_n_u32(0); 2])));
										v466 = lda_u32(v415, v455);
										v467 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v466);
										v471 = lda_u32(add64(v467, cat_w(add_r(v425, v462), R([vdupq_n_u32(0); 2]))), v455);
										sta_u32(v465, v455, v471);
										v473 = bic_r(v455, v137);
										v474 = any(&v473);
										if v474 {
											v478 = bsl_r(v473, add_r(v437, splat(1u32 as u32)), v437);
											(v436, v437) = (v473, v478);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v440 = bic_r(v367, v137);
							v441 = add64(v90, splat64(36u64 as u64));
							v442 = lda_u32(v441, v440);
							v443 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v67, v442);
							v444 = (((base_on(&v440, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v445 = lda_u32(v441, v440);
							v446 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v444, v445);
							v448 = lda_u64(add64(v446, splat64(24u64 as u64)), v440);
							v449 = (l64(v443)[first(&v440)] as u64);
							v450 = (l64(v448)[first(&v440)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v449, v450);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v428 = lda_u32(v141, v138);
					v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v433 = and_r(v138, v432);
					v434 = any(&v433);
					if v434 {
						v481 = add64(v90, splat64(52u64 as u64));
						v482 = lda_u32(v481, v433);
						v483 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v433, v67, v482);
						v485 = lda_u32(add64(v483, splat64(324u64 as u64)), v433);
						v487 = lda_u32(add64(v96, splat64(12u64 as u64)), v433);
						v491 = add_r(v485, mul_r(splat(128u32 as u32), add_r(mul_r(v487, splat(8u32 as u32)), splat(5u32 as u32))));
						(v502, v503) = (v433, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v504 = any(&v502);
								if v504 {
									v520 = clt_r(v503, splat(32u32 as u32));
									v521 = and_r(v502, v520);
									v522 = any(&v521);
									if v522 {
										v526 = lda_u32(add64(v90, splat64(40u64 as u64)), v521);
										v527 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v526);
										v528 = mul_r(splat(4u32 as u32), v503);
										v531 = add64(v527, cat_w(add_r(splat(344u32 as u32), v528), R([vdupq_n_u32(0); 2])));
										v532 = lda_u32(v481, v521);
										v533 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v532);
										v537 = lda_u32(add64(v533, cat_w(add_r(v491, v528), R([vdupq_n_u32(0); 2]))), v521);
										sta_u32(v531, v521, v537);
										v539 = bic_r(v521, v137);
										v540 = any(&v539);
										if v540 {
											v544 = bsl_r(v539, add_r(v503, splat(1u32 as u32)), v503);
											(v502, v503) = (v539, v544);
											continue 'l65;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								} else {
									break 'b75;
								}
							}
							v506 = bic_r(v433, v137);
							v507 = add64(v90, splat64(40u64 as u64));
							v508 = lda_u32(v507, v506);
							v509 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v67, v508);
							v510 = (((base_on(&v506, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v511 = lda_u32(v507, v506);
							v512 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v510, v511);
							v514 = lda_u64(add64(v512, splat64(24u64 as u64)), v506);
							v515 = (l64(v509)[first(&v506)] as u64);
							v516 = (l64(v514)[first(&v506)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v515, v516);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v494 = lda_u32(v141, v138);
					v498 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v494.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v499 = and_r(v138, v498);
					v500 = any(&v499);
					if v500 {
						v547 = add64(v90, splat64(52u64 as u64));
						v548 = lda_u32(v547, v499);
						v549 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v499, v67, v548);
						v551 = lda_u32(add64(v549, splat64(324u64 as u64)), v499);
						v553 = lda_u32(add64(v96, splat64(12u64 as u64)), v499);
						v557 = add_r(v551, mul_r(splat(128u32 as u32), add_r(mul_r(v553, splat(8u32 as u32)), splat(6u32 as u32))));
						(v568, v569) = (v499, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v570 = any(&v568);
								if v570 {
									v586 = clt_r(v569, splat(32u32 as u32));
									v587 = and_r(v568, v586);
									v588 = any(&v587);
									if v588 {
										v592 = lda_u32(add64(v90, splat64(44u64 as u64)), v587);
										v593 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v592);
										v594 = mul_r(splat(4u32 as u32), v569);
										v597 = add64(v593, cat_w(add_r(splat(344u32 as u32), v594), R([vdupq_n_u32(0); 2])));
										v598 = lda_u32(v547, v587);
										v599 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v598);
										v603 = lda_u32(add64(v599, cat_w(add_r(v557, v594), R([vdupq_n_u32(0); 2]))), v587);
										sta_u32(v597, v587, v603);
										v605 = bic_r(v587, v137);
										v606 = any(&v605);
										if v606 {
											v610 = bsl_r(v605, add_r(v569, splat(1u32 as u32)), v569);
											(v568, v569) = (v605, v610);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v572 = bic_r(v499, v137);
							v573 = add64(v90, splat64(44u64 as u64));
							v574 = lda_u32(v573, v572);
							v575 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v67, v574);
							v576 = (((base_on(&v572, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v577 = lda_u32(v573, v572);
							v578 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v576, v577);
							v580 = lda_u64(add64(v578, splat64(24u64 as u64)), v572);
							v581 = (l64(v575)[first(&v572)] as u64);
							v582 = (l64(v580)[first(&v572)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v581, v582);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v560 = lda_u32(v141, v138);
				v564 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v560.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v565 = and_r(v138, v564);
				v566 = any(&v565);
				if v566 {
					v613 = add64(v90, splat64(52u64 as u64));
					v614 = lda_u32(v613, v565);
					v615 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v565, v67, v614);
					v617 = lda_u32(add64(v615, splat64(324u64 as u64)), v565);
					v619 = lda_u32(add64(v96, splat64(12u64 as u64)), v565);
					v623 = add_r(v617, mul_r(splat(128u32 as u32), add_r(mul_r(v619, splat(8u32 as u32)), splat(7u32 as u32))));
					(v626, v627) = (v565, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v628 = any(&v626);
							if v628 {
								v644 = clt_r(v627, splat(32u32 as u32));
								v645 = and_r(v626, v644);
								v646 = any(&v645);
								if v646 {
									v650 = lda_u32(add64(v90, splat64(48u64 as u64)), v645);
									v651 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v650);
									v652 = mul_r(splat(4u32 as u32), v627);
									v655 = add64(v651, cat_w(add_r(splat(344u32 as u32), v652), R([vdupq_n_u32(0); 2])));
									v656 = lda_u32(v613, v645);
									v657 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v656);
									v661 = lda_u32(add64(v657, cat_w(add_r(v623, v652), R([vdupq_n_u32(0); 2]))), v645);
									sta_u32(v655, v645, v661);
									v663 = bic_r(v645, v137);
									v664 = any(&v663);
									if v664 {
										v668 = bsl_r(v663, add_r(v627, splat(1u32 as u32)), v627);
										(v626, v627) = (v663, v668);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v630 = bic_r(v565, v137);
						v631 = add64(v90, splat64(48u64 as u64));
						v632 = lda_u32(v631, v630);
						v633 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v67, v632);
						v634 = (((base_on(&v630, (v67 as u64)) as u64)) as *const u64).read_unaligned();
						v635 = lda_u32(v631, v630);
						v636 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v634, v635);
						v638 = lda_u64(add64(v636, splat64(24u64 as u64)), v630);
						v639 = (l64(v633)[first(&v630)] as u64);
						v640 = (l64(v638)[first(&v630)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v639, v640);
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
		iec0d27853fda10cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_held_at`, called.
pub(super) unsafe fn ic860aee396367414(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v89: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v107: R<4>;
	let mut v108: u32;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	'b5: {
		v2 = k;
		v18 = add_r(a8, splat(8u32 as u32));
		v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = ceq_r(a9, splat(4294967295u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = fla(cx.fp as u64 + 9472, 352);
				v29 = fla(cx.fp as u64 + 20736, 352);
				i2b693e42d052462c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v25, a0, a9);
				v31 = fla(cx.fp as u64 + 50688, 352);
				cpy(at((cx.fp as u64 + 20736), iota(0), 352), at((cx.fp as u64 + 50688), iota(0), 352), &v25, 352);
				cpy(at((cx.fp as u64 + 9472), iota(0), 352), at((cx.fp as u64 + 20736), iota(0), 352), &v25, 352);
				v34 = fla(cx.fp as u64 + 9772, 352);
				v36 = clt_r(v21, splat(2u32 as u32));
				v37 = bic_r(v25, v36);
				{ let i = words2(iota(0)); stj_u32(v25, bsl_r(v37, splat(2u32 as u32), v21), |j| (((cx.fp as u64 + 9772)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v40 = fla(cx.fp as u64 + 9752, 352);
				{ let i = words2(iota(0)); stj_u64(v25, splat64(16u64 as u64), |j| (((cx.fp as u64 + 9752)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v43 = cgt_r(v21, splat(0u32 as u32));
				v44 = and_r(v25, v43);
				v45 = any(&v44);
				if v45 {
					v50 = fla(cx.fp as u64 + 9736, 352);
					v51 = i876640cf8f1c3abd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, 0u32);
					{ let i = words2(iota(0)); stj_u64(v44, v51, |j| (((cx.fp as u64 + 9736)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v56 = cgt_r(v21, splat(1u32 as u32));
				v57 = and_r(v25, v56);
				v58 = any(&v57);
				if v58 {
					v60 = fla(cx.fp as u64 + 9744, 352);
					v61 = i876640cf8f1c3abd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v57, a0, a1, a2, a3, a4, a5, a6, a7, a8, 1u32);
					{ let i = words2(iota(0)); stj_u64(v57, v61, |j| (((cx.fp as u64 + 9744)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v65 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v25, v28);
			(v67, v68, v69, v70) = (v25, v65, v24, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v71 = any(&v67);
					if v71 {
						v79 = cne_r(v68, splat(4294967295u32 as u32));
						v80 = and_r(v67, v79);
						v81 = any(&v80);
						if v81 {
							(v86, v87, v88) = (v80, splat(2u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l16: loop {
								'b21: {
									v89 = any(&v86);
									if v89 {
										v102 = and_r(clt_r(v87, v21), v88);
										v103 = and_r(v86, v102);
										v104 = any(&v103);
										if v104 {
											v107 = ie5bd4561ee01f0b7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, a0, a9, v68, v87);
											v108 = (words2(v87)[first(&v103)] as u32);
											v109 = if17f520cbbb49b4f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v103, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a7, a8, v108);
											v111 = bsl_r(v103, eq64(v107, v109), v88);
											v112 = bic_r(v103, v69);
											v113 = any(&v112);
											if v113 {
												v117 = bsl_r(v112, add_r(v87, splat(1u32 as u32)), v87);
												(v86, v87, v88) = (v112, v117, v111);
												continue 'l16;
											} else {
												v91 = v111;
												break 'b21;
											}
										} else {
											v91 = v88;
											break 'b21;
										}
									} else {
										v91 = v88;
										break 'b21;
									}
								}
								v92 = bic_r(v80, v69);
								v93 = v91;
								v94 = and_r(v92, v93);
								v95 = bsl_r(v94, v68, v70);
								v96 = orr_r(v69, v94);
								v97 = bic_r(v80, v96);
								v98 = any(&v97);
								if v98 {
									v120 = i2adb367525713d5f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v97, v28);
									v121 = bsl_r(v97, v120, v68);
									(v67, v68, v69, v70) = (v97, v121, v96, v95);
									continue 'l10;
								} else {
									(v73, v74) = (v96, v95);
									break 'b15;
								}
							}
						} else {
							(v73, v74) = (v69, v70);
							break 'b15;
						}
					} else {
						(v73, v74) = (v69, v70);
						break 'b15;
					}
				}
				v75 = bic_r(v25, v73);
				v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
				v48 = v76;
				break 'b5;
			}
		} else {
			v48 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `wave_gate_pick_items`'s chunk of every lane.
pub(super) unsafe fn ic895709e2efe30a1(cx: Cx) {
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
	iaa3e6c545508b207(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_cell`, called.
pub(super) unsafe fn ic8968a56182a6655(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v18)) as u32), a4), 1u32);
		v23 = lo::<2, 4>(v22);
		v25 = cne_r(v23, splat(255u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i8d64527d9d0fffe5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, a6, a7);
			v30 = bsl_r(v26, v29, v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	return v33;
}

/// `perm_span`, called.
pub(super) unsafe fn ic8983afed1aaf506(cx: Cx, k: R<2>, a0: u64, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = ib14a126129add671(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zro(at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i8d5e749cd19053fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i8d5e749cd19053fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i8d5e749cd19053fb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpy(at((cx.fp as u64 + 1536), iota(0), 8), at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
	return ;
}

/// `order_open_inner`, called.
pub(super) unsafe fn ic8edbbc464e45895(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v49: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v84: R<4>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v194: u64;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v225: u32;
	v5 = k;
	v49 = (l64(a3)[first(&v5)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v5, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 51712);
		{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v5, v63);
		v65 = bic_r(v5, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words2(v61)[first(&v65)] as u32);
				v71 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(8u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				v129 = fla(cx.fp as u64 + 19968, 144);
				v130 = fla(cx.fp as u64 + 24576, 144);
				v131 = (l64(v78)[first(&v126)] as u64);
				v132 = (l64(v84)[first(&v126)] as u64);
				i1d7af85dd9a50f7e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v55, v131, v132);
				v134 = fla(cx.fp as u64 + 49152, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v126, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v126, 144);
				v138 = lda_u32(add64(v78, splat64(4u64 as u64)), v126);
				v139 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v55, v138);
				v140 = fla(cx.fp as u64 + 20100, 144);
				v141 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
				v142 = fla(cx.fp as u64 + 20076, 144);
				v143 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				v145 = add_r(v141, mul_r(splat(4u32 as u32), v143));
				v146 = (l64(v139)[first(&v126)] as u64);
				v147 = i275aaaae5514b05e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v146);
				v149 = cat_w(add_r(v145, splat(v147 as u32)), R([vdupq_n_u32(0); 2]));
				v150 = (l64(v94)[first(&v126)] as u64);
				v151 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v150, 1u32, v149);
				v153 = ceq_r(v151, R([vdupq_n_u32(0); 2]));
				v154 = and_r(v126, v153);
				v155 = orr_r(v125, v154);
				v156 = bic_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					'b15: {
						v160 = (l64(v139)[first(&v156)] as u64);
						iea47196c1ba77668(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v156, v160);
						v162 = fla(cx.fp as u64 + 29440, 144);
						v163 = (l64(v78)[first(&v156)] as u64);
						v164 = (l64(v84)[first(&v156)] as u64);
						i1d7af85dd9a50f7e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v156, v55, v163, v164);
						cpy(at((cx.fp as u64 + 29440), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v156, 144);
						cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 29440), iota(0), 144), &v156, 144);
						v168 = fla(cx.fp as u64 + 20084, 144);
						v169 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
						v171 = add64(v139, cat_w(v169, R([vdupq_n_u32(0); 2])));
						v172 = fla(cx.fp as u64 + 20072, 144);
						v173 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
						sta_u32(v171, v156, v173);
						v175 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
						v178 = add64(v139, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						v179 = fla(cx.fp as u64 + 20064, 144);
						v180 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
						sta_u32(v178, v156, v180);
						if v157 {
							v184 = 0u32;
							'l14: loop {
								v185 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
								v188 = add64(add64(v139, cat_w(v185, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v191 = add64(v188, splat64(((2u32.wrapping_mul(v184) as u64)) as u64));
								v192 = add64(v129, splat64(80u64 as u64));
								v194 = ((v184 as u64)).wrapping_mul(4u64);
								v196 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v194 as u64))) as *const u8, iota(0), 144);
								sta_u16(v191, v156, and_r(v196, splat(0xffff)));
								if v157 {
									v225 = v184.wrapping_add(1u32);
									if v157 {
										if ((v225 < 4u32)) {
											v184 = v225;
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
					v200 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v203 = add64(v139, cat_w(add_r(v200, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
					v204 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
					sta_u32(v203, v156, v204);
					v206 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v209 = add64(v139, cat_w(add_r(v206, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
					v210 = fla(cx.fp as u64 + 20080, 144);
					v211 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
					sta_u32(v209, v156, v211);
					v213 = fla(cx.fp as u64 + 20096, 144);
					v214 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
					sta_u32(add64(v139, cat_w(v214, R([vdupq_n_u32(0); 2]))), v156, splat(64u32 as u32));
					sta_u32(add64(v139, cat_w(add_r(v214, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v156, splat(0u32 as u32));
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
		i568393400265d84e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_sketch_items`'s chunk of every lane.
pub(super) unsafe fn ic8f0c31aba825a7d(cx: Cx) {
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
	ibfa09bbf73079408(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_header_items_inner`, called.
pub(super) unsafe fn ic8f8f33e15a9707f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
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
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
		i20c0b2eec060cff0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe fn ic910cfa48a634d58(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = ib8d8222a9a60497a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `ord_a0`, called.
pub(super) unsafe fn ic933d04a65781bd3(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v28: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v52: R<4>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32(add64(a0, splat64(108u64 as u64)), v2);
			(v23, v24, v25) = (v2, splat64(64u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v26 = any(&v23);
					if v26 {
						v42 = lt64(v24, cat_w(v17, R([vdupq_n_u32(0); 2])));
						v43 = and_r(v23, v42);
						v44 = any(&v43);
						if v44 {
							v48 = bsl_r(v43, add_r(v25, splat(1u32 as u32)), v25);
							if v44 {
								v52 = bsl_w(v43, mul64(v24, splat64(16u64 as u64)), v24);
								(v23, v24, v25) = (v43, v52, v48);
								continue 'l3;
							} else {
								v28 = v48;
								break 'b9;
							}
						} else {
							v28 = v25;
							break 'b9;
						}
					} else {
						v28 = v25;
						break 'b9;
					}
				}
				v31 = ceq_r(and_r(v28, splat(1)), splat(0u32 as u32));
				v32 = and_r(v2, v31);
				v33 = bic_r(v2, v31);
				v35 = lda_u32(add64(a0, splat64(120u64 as u64)), v32);
				v37 = lda_u32(add64(a0, splat64(132u64 as u64)), v33);
				v38 = bsl_r(v33, v37, v35);
				v21 = v38;
				break 'b4;
			}
		} else {
			v19 = i48d3435bcab98e45(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v21 = splat(v19 as u32);
			break 'b4;
		}
	}
	return v21;
}

/// `ch_rule_row`, called.
pub(super) unsafe fn ic93447900a5ede05(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = i5dd67cb039d476cf(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, splat(v6 as u32));
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i57bdd5af96a2a92c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, splat(v6 as u32), a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 2])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}

/// `probe_cmp`, called.
pub(super) unsafe fn ic934bf0e51ea7c0d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: i32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v37: u64;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: u32;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v27: R<2>;
	let mut v63: R<2>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = 0i32;
	(v17, v18, v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v14 as u32), splat(v14 as u32), v8);
	'l1: loop {
		'b6: {
			v23 = any(&v17);
			if v23 {
				v31 = clt_r(v18, a3);
				v32 = and_r(v17, v31);
				v33 = any(&v32);
				if v33 {
					v37 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v43 = bsl_r(v32, and_r((lo::<2, 4>(shrv64(splat64(v37 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v18), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v19);
					v44 = ia81b413772c421d1(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, a1, a2, v43);
					v45 = (words2(v18)[first(&v32)] as u32);
					v46 = if075702ba8151a3e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v32, splat64(a0 as u64), v45);
					v48 = ne64(v44, v46);
					v49 = and_r(v32, v48);
					v51 = lt64s(v44, v46);
					v52 = and_r(v49, v51);
					v53 = bic_r(v49, v51);
					v55 = bsl_r(v53, splat((1i64 as i32) as u32), bsl_r(v52, splat((-1i64 as i32) as u32), v20));
					v56 = bsl_r(v49, v55, v21);
					v57 = orr_r(v22, v49);
					v58 = bic_r(v32, v57);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20, v21, v22) = (v58, v63, v43, v55, v56, v57);
						continue 'l1;
					} else {
						(v25, v26) = (v57, v56);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v1, v25);
		return bsl_r(v27, splat((0i64 as i32) as u32), v26);
	}
}

/// `wave_filter_write_items_inner`, called.
pub(super) unsafe fn ic93f0a13007da74a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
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
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v177: R<2>;
	v7 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v154 = mul_r(v85, v153);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(v154, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v158 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v137, 176);
									v161 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v137, v154), 4);
									v162 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v137, v158, v161);
									v164 = lda_u32(add64(v162, splat64(320u64 as u64)), v137);
									v165 = bsl_r(v137, v164, v87);
									v168 = v165;
									break 'b23;
								} else {
									v168 = v87;
									break 'b23;
								}
							}
							v169 = bsl_r(v150, splat(0u32 as u32), v168);
							v170 = (l64(v106)[first(&v96)] as u64);
							v171 = (words2(v169)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v170, a3, v171);
							v173 = bic_r(v96, v59);
							v174 = any(&v173);
							if v174 {
								v177 = bsl_r(v173, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v173, v177, v135, v169);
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
		i5a36319924cc7fb6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_settled`, called.
pub(super) unsafe fn ic94a935db4ded2e1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v89: R<2>;
	'b5: {
		v0 = k;
		v11 = 0u32;
		v17 = mul_r(splat(8u32 as u32), a2);
		v20 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(0u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
		v27 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v23), splat(4u32 as u32))));
		v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v27), 1);
		v33 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(5u32 as u32))));
		v36 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v33), 1);
		v37 = ceq_r(v30, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v43 = orr_r(v37, cne_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v44 = and_r(v0, v43);
		v45 = bic_r(v0, v44);
		v46 = any(&v45);
		if v46 {
			'b6: {
				if ((a4 == 4u32)) {
					v53 = ceq_r(v36, splat(5u32 as u32));
					v56 = and_r(orr_r(v53, ceq_r(v36, splat(6u32 as u32))), splat(1));
					v60 = v56;
					break 'b6;
				} else {
					'b11: {
						v58 = (a4 == 3u32);
						if v58 {
							v68 = bsl_r(v45, ceq_r(v36, splat(0u32 as u32)), splat(if v58 { u32::MAX } else { 0 }));
							v71 = v68;
							break 'b11;
						} else {
							v71 = splat(if v58 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v72 = v71;
					v73 = and_r(v45, v72);
					v76 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
					v82 = and_r(and_r(v71, ceq_r(v79, splat(0u32 as u32))), splat(1));
					v60 = v82;
					break 'b6;
				}
			}
			'b12: {
				v62 = cne_r(v60, R([vdupq_n_u32(0); 2]));
				v63 = and_r(v45, v62);
				v64 = bic_r(v45, v62);
				v65 = any(&v63);
				if v65 {
					v84 = and_r(v30, splat(7));
					v87 = v84;
					break 'b12;
				} else {
					v87 = splat(v11 as u32);
					break 'b12;
				}
			}
			v89 = bsl_r(v45, bsl_r(v64, splat(4294967295u32 as u32), v87), splat(4294967295u32 as u32));
			v51 = v89;
			break 'b5;
		} else {
			v51 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `wave_head_clear_items_n`, called.
pub(super) unsafe fn ic9660538a6a0430f(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v10: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: u32;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v49 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v71 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v93 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v115 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v137 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v159 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v181 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v203 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = i47a84ce0afbe7f91(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `intern_hash_items`'s chunk of every lane.
pub(super) unsafe fn ic97c4bd0306aecd4(cx: Cx) {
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
	i679c149804048c37(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rel_seal`, called.
pub(super) unsafe fn ic988518b04cff925(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

