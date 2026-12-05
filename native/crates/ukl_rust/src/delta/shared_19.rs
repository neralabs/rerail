//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe fn i526266972d19be49(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = ide48e073bb99331c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wave_semi_scan_inner`, called.
pub(super) unsafe fn i5266086a73415d55(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v42: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v151: u32;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v208: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v184: bool;
	let mut v219: u32;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v186: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v225: u32;
	let mut v230: u64;
	let mut v231: bool;
	let mut v199: u32;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v240: u64;
	let mut v241: bool;
	let mut v248: u32;
	let mut v249: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v257: R<2>;
	let mut v258: u32;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: R<2>;
	let mut v270: u32;
	let mut v274: u32;
	let mut v275: R<2>;
	let mut v276: u32;
	let mut v279: u32;
	let mut v358: u64;
	let mut v359: R<4>;
	let mut v360: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v303: bool;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v305: bool;
	let mut v342: u32;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v310: u32;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v318: u64;
	let mut v323: R<2>;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v327: u32;
	let mut v331: u32;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v335: u64;
	let mut v340: R<2>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				'b17: {
					v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
					v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
					v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v139 = 4u32.wrapping_add(v138);
					v140 = (((v79 as u64)) as *const u32).read_unaligned();
					if v126 {
						if ((0u32 < v136)) {
							(v143, v144, v145, v146, v147, v148, v149) = (v125, 0u32, splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l18: loop {
								'b25: {
									v151 = (((base_on(&v143, (v134.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
									v152 = bsl_r(v143, splat(v151 as u32), v145);
									v153 = v151;
									v157 = 384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v144).wrapping_add(3u32)));
									v158 = bsl_r(v143, splat(v157 as u32), v146);
									v159 = v157;
									v162 = (((base_on(&v143, (v134.wrapping_add(((v159 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v162.wrapping_shr(28u32 as u32) != 3u32)) {
										(v177, v178, v179) = (v147, v148, v149);
										break 'b25;
									} else {
										v184 = any(&v143);
										if v184 {
											v186 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v143, v131, v134, v144, v140);
											if v186 {
												v191 = bsl_r(v143, add_r(v147, splat(((v162 & 268435455u32)) as u32)), v147);
												(v177, v178, v179) = (v191, v148, v149);
												break 'b25;
											} else {
												v195 = bsl_r(v143, add_r(v148, splat(((v162 & 268435455u32)) as u32)), v148);
												v197 = bsl_r(v143, add_r(v149, splat(1u32 as u32)), v149);
												(v177, v178, v179) = (v147, v195, v197);
												break 'b25;
											}
										} else {
											(v177, v178, v179) = (v147, v148, v149);
											break 'b25;
										}
									}
								}
								v180 = bic_r(v143, v124);
								v181 = any(&v180);
								if v181 {
									v199 = v144.wrapping_add(1u32);
									if v181 {
										if ((v199 < v136)) {
											(v143, v144, v145, v146, v147, v148, v149) = (v180, v199, v152, v158, v177, v178, v179);
											continue 'l18;
										} else {
											(v166, v167, v168) = (v178, v177, v179);
											break 'b17;
										}
									} else {
										(v166, v167, v168) = (v178, v177, v179);
										break 'b17;
									}
								} else {
									(v166, v167, v168) = (v178, v177, v179);
									break 'b17;
								}
							}
						} else {
							(v166, v167, v168) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b17;
						}
					} else {
						(v166, v167, v168) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				}
				v169 = bic_r(v125, v124);
				v170 = any(&v169);
				if v170 {
					'b28: {
						v208 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v208 != 0u32)) {
							v219 = 0u32;
							break 'b28;
						} else {
							v214 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v214);
							v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v219 = v217;
							break 'b28;
						}
					}
					v220 = v76.wrapping_add(28u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v221);
					v224 = (((v222.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v225 = 4u32.wrapping_mul(v139);
					v230 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v219 as u32), v166))), R([vdupq_n_u32(0); 2])))[first(&v169) & 7] as u64);
					v231 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v87, 4u32, v230);
					if ((!v231)) {
						return ;
					} else {
						if v170 {
							v240 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v225 as u32), add_r(splat(v224 as u32), v167))), R([vdupq_n_u32(0); 2])))[first(&v169) & 7] as u64);
							v241 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v87, 7u32, v240);
							if ((!v241)) {
								return ;
							} else {
								if v170 {
									'b49: {
										v248 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v249 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v248);
										v250 = (((v220 as u64)) as *const u32).read_unaligned();
										v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v250);
										v253 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v254 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, v62, v253);
										if v170 {
											if ((0u32 < v136)) {
												(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v169, 0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v224 as u32), splat(v42 as u32), splat(v42 as u32), splat(v219 as u32));
												'l50: loop {
													'b55: {
														v267 = v134.wrapping_add(324u64);
														v268 = (((base_on(&v257, (v267 as u64)) as u64)) as *const u32).read_unaligned();
														v269 = bsl_r(v257, splat(v268 as u32), v259);
														v270 = v268;
														v274 = 384u32.wrapping_add(4u32.wrapping_mul(v270.wrapping_mul(v258).wrapping_add(3u32)));
														v275 = bsl_r(v257, splat(v274 as u32), v260);
														v276 = v274;
														v279 = (((base_on(&v257, (v134.wrapping_add(((v276 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
														if ((v279.wrapping_shr(28u32 as u32) != 3u32)) {
															(v293, v294, v295, v296, v297, v298) = (v261, v262, v263, v264, v265, v266);
															break 'b55;
														} else {
															v303 = any(&v257);
															if v303 {
																v305 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v257, v131, v134, v258, v140);
																if v305 {
																	v308 = (((v267 as u64)) as *const u32).read_unaligned();
																	v309 = bsl_r(v257, splat(v308 as u32), v261);
																	v310 = v308;
																	v314 = 384u32.wrapping_add(4u32.wrapping_mul(v310.wrapping_mul(v258).wrapping_add(3u32)));
																	v315 = bsl_r(v257, splat(v314 as u32), v262);
																	v316 = v314;
																	v318 = v134.wrapping_add(((v316 as u64)));
																	(((v318 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v263))[last(&v257)] as u32));
																	v323 = bsl_r(v257, add_r(v263, splat(((v279 & 268435455u32)) as u32)), v263);
																	(v293, v294, v295, v296, v297, v298) = (v309, v315, v323, v264, v265, v266);
																	break 'b55;
																} else {
																	v325 = (((v267 as u64)) as *const u32).read_unaligned();
																	v326 = bsl_r(v257, splat(v325 as u32), v264);
																	v327 = v325;
																	v331 = 384u32.wrapping_add(4u32.wrapping_mul(v327.wrapping_mul(v258).wrapping_add(3u32)));
																	v332 = bsl_r(v257, splat(v331 as u32), v265);
																	v333 = v331;
																	v335 = v134.wrapping_add(((v333 as u64)));
																	(((v335 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v266))[last(&v257)] as u32));
																	v340 = bsl_r(v257, add_r(v266, splat(((v279 & 268435455u32)) as u32)), v266);
																	(v293, v294, v295, v296, v297, v298) = (v261, v262, v263, v326, v332, v340);
																	break 'b55;
																}
															} else {
																(v293, v294, v295, v296, v297, v298) = (v261, v262, v263, v264, v265, v266);
																break 'b55;
															}
														}
													}
													v299 = bic_r(v257, v124);
													v300 = any(&v299);
													if v300 {
														v342 = v258.wrapping_add(1u32);
														if v300 {
															if ((v342 < v136)) {
																(v257, v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v299, v342, v269, v275, v293, v294, v295, v296, v297, v298);
																continue 'l50;
															} else {
																(v283, v284) = (v298, v295);
																break 'b49;
															}
														} else {
															(v283, v284) = (v298, v295);
															break 'b49;
														}
													} else {
														(v283, v284) = (v298, v295);
														break 'b49;
													}
												}
											} else {
												(v283, v284) = (splat(v219 as u32), splat(v224 as u32));
												break 'b49;
											}
										} else {
											(v283, v284) = (splat(v219 as u32), splat(v224 as u32));
											break 'b49;
										}
									}
									v285 = bic_r(v169, v124);
									v286 = any(&v285);
									if v286 {
										(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v283)[last(&v285)] as u32));
										(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v284)[last(&v285)] as u32));
										(((v251.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										v358 = v254.wrapping_add(336u64);
										v359 = cat_w(v168, R([vdupq_n_u32(0); 2]));
										v360 = (((v358 as u64)) as *const u64).read_unaligned();
										(((v358 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v360 as u64), v359))[last(&v285)] as u64));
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

/// `kill_rank`, called.
pub(super) unsafe fn i5268f09ca2b738a4(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v23: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i662be0dc83b2e621(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v50 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19, v20) = (v27, v50, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `wave_gate_lowest_items_inner`, called.
pub(super) unsafe fn i52882af577abffb0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = ib8bd6781c9813a82(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `sk_register`, called.
pub(super) unsafe fn i529cd7ddc7183324(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: u8;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v10, v5);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v14, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v14, v13);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v32, v31);
						continue 'l1;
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `consolidate_count_inner`, called.
pub(super) unsafe fn i52c77054fb783ecc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v5: R<2>;
	let mut v37: u32;
	let mut v53: i32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<2>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v125: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v194: u32;
	let mut v202: u32;
	v5 = k;
	v37 = 0u32;
	v53 = 0i32;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64).wrapping_add(8704);
	v60 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(57344);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a5, a3, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words2(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = (cx.fp as u64).wrapping_add(27648);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v73, v76, true);
			v130 = (cx.fp as u64).wrapping_add(59904);
			core::ptr::copy((v130 as u64) as *const u8, (v128 as u64) as *mut u8, 208);
			v133 = (((v128.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v134 = v73.wrapping_add(4u64);
			v135 = (((v134 as u64)) as *const u32).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v135);
			v137 = (cx.fp as u64).wrapping_add(36352);
			i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v136, v133);
			v139 = (cx.fp as u64).wrapping_add(43520);
			core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 64);
			v142 = (((v137.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v144 = (((v137.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v146 = (((v137.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v148 = (((v137.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v134 as u64)) as *const u32).read_unaligned();
			v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v59, v149);
			(v152, v153, v154, v155, v156, v157) = (0u32, splat(v53 as u32), splat(v37 as u32), 0u32, splat(v37 as u32), 0u32);
			'l14: loop {
				'b19: {
					v160 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v152) as u32), a30);
					v162 = clt_r(add_r(splat(v152 as u32), a30), splat(64u32 as u32));
					v165 = and_r(v162, clt_r(v160, splat(v133 as u32)));
					v166 = and_r(v5, v165);
					v167 = bic_r(v5, v165);
					v169 = add_r(splat(v144 as u32), mul_r(splat(4u32 as u32), v160));
					v172 = ld_u32(base_on(&v166, 0u64.wrapping_add((v142 as u64))), ix_on(v166, v169), 1);
					v174 = bsl_r(v167, splat((0i64 as i32) as u32), bsl_r(v166, v172, v153));
					v176 = cne_r(v174, splat((0i64 as i32) as u32));
					v177 = and_r(v5, v176);
					v178 = bic_r(v5, v176);
					v180 = bsl_r(v178, splat(0u32 as u32), bsl_r(v177, splat(1u32 as u32), v154));
					v181 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v180, a30, a31, a27);
					v182 = v155.wrapping_add(v181);
					v184 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v174.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v185 = and_r(v5, v184);
					v186 = bic_r(v5, v184);
					v188 = bsl_r(v186, splat(0u32 as u32), bsl_r(v185, splat(1u32 as u32), v156));
					v189 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v5, v188, a30, a31, a27);
					v190 = v157.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v194 = v152.wrapping_add(a31);
						if v191 {
							if ((v194 < 64u32)) {
								(v152, v153, v154, v155, v156, v157) = (v194, v174, v180, v182, v188, v190);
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
				if v89 {
					v202 = 4u32.wrapping_mul(v85);
					(((v142.wrapping_add(((v146.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v182);
					(((v142.wrapping_add(((v148.wrapping_add(v202) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `seq_val`, called.
pub(super) unsafe fn i52ee758bb62280e2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v4: i64;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	'b3: {
		v0 = k;
		v4 = 0i64;
		v8 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		v9 = lda_u32(a1, v0);
		v11 = ceq_r(v9, splat(0u32 as u32));
		v12 = and_r(v0, v11);
		v13 = bic_r(v0, v11);
		v14 = any(&v12);
		if v14 {
			v16 = add64(a1, splat64(8u64 as u64));
			v17 = lda_u32(v16, v12);
			v18 = lda_u32(v16, v12);
			v20 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, a0, a1, a2, cge_r(v18, splat(3u32 as u32)));
			v21 = ifec66faf3ca05934(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v12, v17, v8, v20);
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat64(v4 as u64);
			break 'b3;
		}
	}
	return bsl_w(v13, v8, v24);
}

/// `span_set`, called.
pub(super) unsafe fn i53410e3ed883f9be(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words2(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words2(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `cands_of`, called.
pub(super) unsafe fn i5358ecae08eb1ca1(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v37: bool;
	let mut v40: bool;
	let mut v19: u32;
	let mut v20: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v35: bool;
	let mut v44: bool;
	let mut v57: bool;
	let mut v55: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v15 = i99b0eef847ec2bd4(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v12);
		v16 = i99b0eef847ec2bd4(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v14);
		v17 = (v14 != 4294967295u32);
		if v17 {
			v37 = (v14 != v12);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v17;
			break 'b3;
		}
	}
	'b7: {
		if v40 {
			(v19, v20) = (v14, 0u32);
			'l6: loop {
				v21 = (cx.fp as u64).wrapping_add(7168);
				v22 = (cx.fp as u64).wrapping_add(9728);
				i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
				v24 = (cx.fp as u64).wrapping_add(22016);
				core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
				core::ptr::copy((v22 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
				v28 = (((v22.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v29 = icc6477d0af03c93d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v21);
				v30 = v20.wrapping_add(v29);
				v31 = any(&v0);
				if v31 {
					'b15: {
						v44 = (v28 != 4294967295u32);
						if v44 {
							v47 = (v28 != v12);
							v50 = v47;
							break 'b15;
						} else {
							v50 = v44;
							break 'b15;
						}
					}
					if v50 {
						(v19, v20) = (v28, v30);
						continue 'l6;
					} else {
						(v33, v34) = (v28, v30);
						break 'b7;
					}
				} else {
					(v33, v34) = (v28, v30);
					break 'b7;
				}
			}
		} else {
			(v33, v34) = (v14, 0u32);
			break 'b7;
		}
	}
	'b14: {
		v35 = (v12 == 4294967295u32);
		if v35 {
			v57 = v35;
			break 'b14;
		} else {
			v55 = (v33 != v12);
			v57 = v55;
			break 'b14;
		}
	}
	'b22: {
		if v57 {
			if ((v15 > v16)) {
				v64 = v15;
				break 'b22;
			} else {
				v64 = v16;
				break 'b22;
			}
		} else {
			v62 = v16.wrapping_sub(v15).wrapping_add(v34);
			v64 = v62;
			break 'b22;
		}
	}
	v65 = (cx.fp as u64).wrapping_add(12288);
	(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v12);
	(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v14);
	(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v15);
	(((v65.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v16);
	(((v65.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v65.wrapping_add(20u64) as u64)) as *mut u8).write_unaligned((v57 as u8));
	return ;
}

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn i53ce05d1694f1ca5(cx: Cx) {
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
	i4c0f4104af9f76b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `drop_parts_clear_inner`, called.
pub(super) unsafe fn i53d1df73d435c7a7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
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

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i53fd598916aebeae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v196: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v193: u32;
	let mut v228: bool;
	let mut v208: bool;
	let mut v214: u32;
	let mut v211: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v216: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v260: u32;
	let mut v262: u32;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v832: R<2>;
	let mut v833: u32;
	let mut v834: R<2>;
	let mut v835: R<4>;
	let mut v838: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v288: bool;
	let mut v836: bool;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v290: R<2>;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v299: bool;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v344: u64;
	let mut v345: u32;
	let mut v338: R<2>;
	let mut v853: R<2>;
	let mut v310: u32;
	let mut v305: u32;
	let mut v307: R<2>;
	let mut v320: R<2>;
	let mut v321: u32;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v844: R<2>;
	let mut v845: u32;
	let mut v846: R<2>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v1007: R<2>;
	let mut v327: u32;
	let mut v333: u32;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v400: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v899: u32;
	let mut v900: u64;
	let mut v901: u32;
	let mut v902: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v912: R<4>;
	let mut v999: R<2>;
	let mut v1000: u32;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v405: bool;
	let mut v401: R<2>;
	let mut v867: u32;
	let mut v869: R<2>;
	let mut v872: R<2>;
	let mut v913: bool;
	let mut v1004: u32;
	let mut v356: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v915: R<2>;
	let mut v916: u32;
	let mut v917: R<2>;
	let mut v918: R<4>;
	let mut v989: u32;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1023: bool;
	let mut v1057: R<2>;
	let mut v1058: u32;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<4>;
	let mut v1065: R<4>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v387: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: u32;
	let mut v412: u32;
	let mut v414: u32;
	let mut v415: bool;
	let mut v877: u32;
	let mut v878: u32;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v1027: bool;
	let mut v1063: bool;
	let mut v1066: R<2>;
	let mut v1067: bool;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v930: u32;
	let mut v932: R<2>;
	let mut v935: R<2>;
	let mut v1045: u32;
	let mut v1030: u32;
	let mut v1031: R<2>;
	let mut v1036: R<2>;
	let mut v1038: R<4>;
	let mut v1042: R<2>;
	let mut v1077: R<2>;
	let mut v1197: u64;
	let mut v1198: u64;
	let mut v429: R<2>;
	let mut v430: u32;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v887: u32;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: bool;
	let mut v1071: R<2>;
	let mut v1072: u32;
	let mut v1073: R<2>;
	let mut v1078: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: bool;
	let mut v438: u32;
	let mut v443: u32;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v447: u32;
	let mut v452: u32;
	let mut v453: R<2>;
	let mut v454: u32;
	let mut v458: u32;
	let mut v459: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v940: u32;
	let mut v941: u32;
	let mut v943: R<2>;
	let mut v946: R<2>;
	let mut v1074: u32;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1117: u32;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<4>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v576: R<2>;
	let mut v577: u64;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v1091: bool;
	let mut v1099: R<2>;
	let mut v1131: bool;
	let mut v471: R<2>;
	let mut v472: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v956: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v966: R<2>;
	let mut v967: R<4>;
	let mut v1096: R<2>;
	let mut v1100: R<2>;
	let mut v1101: bool;
	let mut v1133: R<2>;
	let mut v1134: u32;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<4>;
	let mut v1189: u32;
	let mut v477: u32;
	let mut v561: u32;
	let mut v588: u64;
	let mut v589: bool;
	let mut v971: u32;
	let mut v972: u32;
	let mut v974: R<2>;
	let mut v975: u32;
	let mut v978: R<4>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v1103: u32;
	let mut v1139: u32;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v500: bool;
	let mut v593: R<2>;
	let mut v981: u32;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<4>;
	let mut v1155: bool;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v504: bool;
	let mut v596: u32;
	let mut v597: u64;
	let mut v600: R<2>;
	let mut v601: u32;
	let mut v1151: R<2>;
	let mut v1152: bool;
	let mut v1158: bool;
	let mut v553: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v516: bool;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v602: bool;
	let mut v1181: u32;
	let mut v1161: u32;
	let mut v1162: R<2>;
	let mut v1167: R<2>;
	let mut v1169: R<4>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1176: R<2>;
	let mut v1178: R<4>;
	let mut v522: u32;
	let mut v523: R<2>;
	let mut v527: R<2>;
	let mut v525: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v604: R<2>;
	let mut v607: u32;
	let mut v612: u32;
	let mut v613: bool;
	let mut v531: bool;
	let mut v630: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v633: R<2>;
	let mut v634: u32;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v539: R<2>;
	let mut v643: u32;
	let mut v648: u32;
	let mut v649: R<2>;
	let mut v650: u32;
	let mut v652: u32;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v674: R<2>;
	let mut v675: u32;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v681: u32;
	let mut v819: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v706: bool;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v710: bool;
	let mut v811: u32;
	let mut v712: u32;
	let mut v713: u32;
	let mut v714: R<2>;
	let mut v715: u32;
	let mut v716: u32;
	let mut v718: R<2>;
	let mut v723: u32;
	let mut v724: u64;
	let mut v726: u32;
	let mut v727: bool;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v733: u32;
	let mut v734: R<2>;
	let mut v738: R<2>;
	let mut v736: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v749: R<2>;
	let mut v751: R<4>;
	let mut v754: R<2>;
	let mut v758: R<2>;
	let mut v762: R<2>;
	let mut v764: R<4>;
	let mut v781: R<2>;
	let mut v782: u32;
	let mut v783: bool;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v799: u32;
	let mut v800: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v785: R<2>;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v808: u32;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				'b17: {
					v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
					v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
					v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
					v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
					v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
					v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
					v172 = (((v104 as u64)) as *const u32).read_unaligned();
					v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v177 = (cx.fp as u64).wrapping_add(22528);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = (cx.fp as u64).wrapping_add(24064);
					if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
					v186 = (cx.fp as u64).wrapping_add(34816);
					core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
					core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
					if v151 {
						if ((0u32 < v176)) {
							(v191, v192) = (0u32, 0u32);
							'l18: loop {
								'b28: {
									v193 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v156, v165, v168, v191, v172, v174);
									if ((v193 != 4294967295u32)) {
										v208 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v156, v165, v168, v191, v172);
										if v208 {
											v211 = v192.wrapping_add(1u32);
											v214 = v211;
											break 'b28;
										} else {
											v214 = v192;
											break 'b28;
										}
									} else {
										v214 = v192;
										break 'b28;
									}
								}
								if v151 {
									v216 = v191.wrapping_add(1u32);
									if v151 {
										if ((v216 < v176)) {
											(v191, v192) = (v216, v214);
											continue 'l18;
										} else {
											v196 = v214;
											break 'b17;
										}
									} else {
										v196 = v214;
										break 'b17;
									}
								} else {
									v196 = v214;
									break 'b17;
								}
							}
						} else {
							v196 = 0u32;
							break 'b17;
						}
					} else {
						v196 = 0u32;
						break 'b17;
					}
				}
				'b25: {
					v197 = (((v178 as u64)) as *const u32).read_unaligned();
					v198 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
					v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v196 > 0u32)) {
						v228 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v112, 14u32, ((448u32.wrapping_add(32u32.wrapping_mul(v200.wrapping_add(v196))) as u64)));
						if ((!v228)) {
							return ;
						} else {
							break 'b25;
						}
					} else {
						break 'b25;
					}
				}
				if v151 {
					'b39: {
						v235 = (((v178 as u64)) as *const u32).read_unaligned();
						v236 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v235);
						v238 = (((v236.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
						if ((v238 != 0u32)) {
							v242 = v236.wrapping_add(360u64);
							v243 = (((v242 as u64)) as *const u32).read_unaligned();
							if ((v243 == 0u32)) {
								'b47: {
									if v151 {
										(v253, v254, v255, v256, v257, v258) = (v150, 0u32, splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l46: loop {
											'b56: {
												v260 = v174.wrapping_mul(8u32).wrapping_add(v254);
												v262 = (((base_on(&v253, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v268 = (((base_on(&v253, (v165.wrapping_add(((v262.wrapping_add(128u32.wrapping_mul(v260)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v269 = (v268 != 0u32);
												v270 = bsl_r(v253, splat(if v269 { u32::MAX } else { 0 }), v255);
												v271 = v269;
												if ((!v271)) {
													(v281, v282, v283) = (v256, v257, v258);
													break 'b56;
												} else {
													v288 = any(&v253);
													if v288 {
														v290 = bsl_r(v253, splat(if true { u32::MAX } else { 0 }), v256);
														v295 = (((v101.wrapping_add((((5u32.wrapping_add(v254) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v296 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v253, v87, v295);
														v298 = (((v296.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v299 = (v298 == 810440018u32);
														v300 = bsl_r(v253, splat(if v299 { u32::MAX } else { 0 }), v257);
														v301 = v299;
														if v301 {
															v305 = (((v296.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v307 = bsl_r(v253, add_r(v258, splat(v305 as u32)), v258);
															(v281, v282, v283) = (v290, v300, v307);
															break 'b56;
														} else {
															(v281, v282, v283) = (v290, v300, v258);
															break 'b56;
														}
													} else {
														(v281, v282, v283) = (v256, v257, v258);
														break 'b56;
													}
												}
											}
											v284 = bic_r(v253, v149);
											v285 = any(&v284);
											if v285 {
												v310 = v254.wrapping_add(1u32);
												if v285 {
													if ((v310 < 8u32)) {
														(v253, v254, v255, v256, v257, v258) = (v284, v310, v270, v281, v282, v283);
														continue 'l46;
													} else {
														(v274, v275) = (v283, v281);
														break 'b47;
													}
												} else {
													(v274, v275) = (v283, v281);
													break 'b47;
												}
											} else {
												(v274, v275) = (v283, v281);
												break 'b47;
											}
										}
									} else {
										(v274, v275) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b47;
									}
								}
								v276 = bic_r(v150, v149);
								v277 = any(&v276);
								if v277 {
									'b71: {
										if v277 {
											v344 = v165.wrapping_add(320u64);
											v345 = (((v344 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v345)) {
												(v320, v321, v322, v323, v324, v325, v326) = (v276, 0u32, splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v274, splat(v54 as u32));
												'l79: loop {
													'b104: {
														v327 = 8u32.wrapping_mul(v321);
														v333 = (((base_on(&v320, (v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v327.wrapping_add(4u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v334 = bsl_r(v320, splat(v333 as u32), v322);
														v335 = v333;
														if ((v335 != 4294967295u32)) {
															if ((v335.checked_div(8u32).unwrap_or(0) == v174)) {
																v356 = (((base_on(&v320, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																v362 = (((base_on(&v320, (v165.wrapping_add(((v356.wrapping_add(128u32.wrapping_mul(v335)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v363 = (v362 != 0u32);
																v364 = bsl_r(v320, splat(if v363 { u32::MAX } else { 0 }), v323);
																v365 = v363;
																if v365 {
																	v373 = (((base_on(&v320, (v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v327.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v374 = bsl_r(v320, splat(v373 as u32), v324);
																	v375 = v373;
																	v376 = i99b0eef847ec2bd4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v320, v87, v375);
																	v378 = bsl_r(v320, add_r(v325, splat(v376 as u32)), v325);
																	(v381, v382, v383) = (v364, v374, v378);
																	break 'b104;
																} else {
																	(v381, v382, v383) = (v364, v324, v325);
																	break 'b104;
																}
															} else {
																(v381, v382, v383) = (v323, v324, v325);
																break 'b104;
															}
														} else {
															(v381, v382, v383) = (v323, v324, v325);
															break 'b104;
														}
													}
													v384 = bic_r(v320, v149);
													v385 = any(&v384);
													if v385 {
														v387 = v321.wrapping_add(1u32);
														if v385 {
															v390 = (((v344 as u64)) as *const u32).read_unaligned();
															v391 = bsl_r(v384, splat(v390 as u32), v326);
															v392 = v390;
															if ((v387 < v392)) {
																(v320, v321, v322, v323, v324, v325, v326) = (v384, v387, v334, v381, v382, v383, v391);
																continue 'l79;
															} else {
																v338 = v383;
																break 'b71;
															}
														} else {
															v338 = v383;
															break 'b71;
														}
													} else {
														v338 = v383;
														break 'b71;
													}
												}
											} else {
												v338 = v274;
												break 'b71;
											}
										} else {
											v338 = v274;
											break 'b71;
										}
									}
									'b93: {
										v339 = bic_r(v276, v149);
										v340 = v275;
										v341 = and_r(v339, v340);
										v342 = any(&v341);
										if v342 {
											(v403, v404) = (v341, splat(16u32 as u32));
											'l92: loop {
												'b122: {
													v405 = any(&v403);
													if v405 {
														v419 = clt_r(v404, mul_r(splat(2u32 as u32), v338));
														v420 = and_r(v403, v419);
														v421 = any(&v420);
														if v421 {
															v425 = bsl_r(v420, mul_r(v404, splat(2u32 as u32)), v404);
															v426 = bic_r(v420, v149);
															(v403, v404) = (v426, v425);
															continue 'l92;
														} else {
															break 'b122;
														}
													} else {
														break 'b122;
													}
												}
												'b154: {
													v407 = bic_r(v341, v149);
													v409 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v404));
													v410 = (words2(v409)[first(&v407) & 7] as u32);
													v412 = v410.wrapping_add(4u32).wrapping_add(160u32);
													v414 = (((base_on(&v407, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v415 = any(&v407);
													if v415 {
														if ((0u32 < v414)) {
															(v429, v430, v431, v432, v433, v434, v435, v436) = (v407, 0u32, splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v412 as u32));
															'l163: loop {
																'b189: {
																	v438 = (((base_on(&v429, (v156.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
																	v443 = (((base_on(&v429, (v156.wrapping_add(((v438.wrapping_add(4u32.wrapping_mul(v430)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v444 = bsl_r(v429, splat(v443 as u32), v431);
																	v445 = v443;
																	v447 = (((base_on(&v429, (v156.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
																	v452 = (((base_on(&v429, (v156.wrapping_add(((v447.wrapping_add(4u32.wrapping_mul(v445)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v453 = bsl_r(v429, splat(v452 as u32), v432);
																	v454 = v452;
																	v458 = (((base_on(&v429, (v156.wrapping_add(((v454.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v459 = any(&v429);
																	if v459 {
																		if ((1u32 < v458)) {
																			(v471, v472, v473, v474, v475, v476) = (v429, 1u32, v433, v434, v435, v436);
																			'l200: loop {
																				'b227: {
																					v477 = ie4386a9b7156c35c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v156, v165, v174, v430, v472);
																					if ((v477 == 0u32)) {
																						(v492, v493, v494, v495) = (v473, v474, v475, v476);
																						break 'b227;
																					} else {
																						v500 = i2eb60fbad263f2ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v156, v165, v174, v430, v472, v477);
																						if ((!v500)) {
																							(v492, v493, v494, v495) = (v473, v474, v475, v476);
																							break 'b227;
																						} else {
																							v504 = any(&v471);
																							if v504 {
																								'b262: {
																									v512 = (((v101.wrapping_add((((5u32.wrapping_add(((v477.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v513 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v87, v512);
																									v515 = (((v513.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v516 = (v515 == 810440018u32);
																									v517 = bsl_r(v471, splat(if v516 { u32::MAX } else { 0 }), v473);
																									v518 = v516;
																									if v518 {
																										v522 = (((v513.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v523 = bsl_r(v471, splat(v522 as u32), v474);
																										v527 = v523;
																										break 'b262;
																									} else {
																										v525 = bsl_r(v471, splat(0u32 as u32), v474);
																										v527 = v525;
																										break 'b262;
																									}
																								}
																								(v529, v530) = (v471, splat(16u32 as u32));
																								'l268: loop {
																									'b280: {
																										v531 = any(&v529);
																										if v531 {
																											v543 = clt_r(v530, mul_r(splat(2u32 as u32), v527));
																											v544 = and_r(v529, v543);
																											v545 = any(&v544);
																											if v545 {
																												v549 = bsl_r(v544, mul_r(v530, splat(2u32 as u32)), v530);
																												v550 = bic_r(v544, v149);
																												(v529, v530) = (v550, v549);
																												continue 'l268;
																											} else {
																												break 'b280;
																											}
																										} else {
																											break 'b280;
																										}
																									}
																									v533 = bic_r(v471, v149);
																									v535 = bsl_r(v533, add_r(v475, splat(1u32 as u32)), v475);
																									v539 = bsl_r(v533, add_r(v476, mul_r(splat(4u32 as u32), add_r(v530, v527))), v476);
																									(v492, v493, v494, v495) = (v517, v527, v535, v539);
																									break 'b227;
																								}
																							} else {
																								(v492, v493, v494, v495) = (v473, v474, v475, v476);
																								break 'b227;
																							}
																						}
																					}
																				}
																				v496 = bic_r(v471, v149);
																				v497 = any(&v496);
																				if v497 {
																					v553 = v472.wrapping_add(1u32);
																					if v497 {
																						if ((v553 < v458)) {
																							(v471, v472, v473, v474, v475, v476) = (v496, v553, v492, v493, v494, v495);
																							continue 'l200;
																						} else {
																							(v480, v481, v482, v483) = (v492, v493, v494, v495);
																							break 'b189;
																						}
																					} else {
																						(v480, v481, v482, v483) = (v492, v493, v494, v495);
																						break 'b189;
																					}
																				} else {
																					(v480, v481, v482, v483) = (v492, v493, v494, v495);
																					break 'b189;
																				}
																			}
																		} else {
																			(v480, v481, v482, v483) = (v433, v434, v435, v436);
																			break 'b189;
																		}
																	} else {
																		(v480, v481, v482, v483) = (v433, v434, v435, v436);
																		break 'b189;
																	}
																}
																v484 = bic_r(v429, v149);
																v485 = any(&v484);
																if v485 {
																	v561 = v430.wrapping_add(1u32);
																	if v485 {
																		if ((v561 < v414)) {
																			(v429, v430, v431, v432, v433, v434, v435, v436) = (v484, v561, v444, v453, v480, v481, v482, v483);
																			continue 'l163;
																		} else {
																			(v461, v462) = (v482, v483);
																			break 'b154;
																		}
																	} else {
																		(v461, v462) = (v482, v483);
																		break 'b154;
																	}
																} else {
																	(v461, v462) = (v482, v483);
																	break 'b154;
																}
															}
														} else {
															(v461, v462) = (splat(0u32 as u32), splat(v412 as u32));
															break 'b154;
														}
													} else {
														(v461, v462) = (splat(0u32 as u32), splat(v412 as u32));
														break 'b154;
													}
												}
												v463 = bic_r(v407, v149);
												v464 = any(&v463);
												if v464 {
													'b190: {
														v570 = cgt_r(v461, splat(8u32 as u32));
														v571 = and_r(v463, v570);
														v572 = any(&v571);
														if v572 {
															{ let a = [(v236.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v571); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
															v577 = v112.wrapping_add(360u64);
															(((v577 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
															v580 = orr_r(v149, v571);
															v583 = v580;
															break 'b190;
														} else {
															v583 = v149;
															break 'b190;
														}
													}
													v584 = bic_r(v463, v583);
													v585 = any(&v584);
													if v585 {
														v588 = (l64(cat_w(v462, R([vdupq_n_u32(0); 2])))[first(&v584) & 7] as u64);
														v589 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v584, v112, 15u32, v588);
														if ((!v589)) {
															v593 = orr_r(v583, v584);
															v400 = v593;
															break 'b93;
														} else {
															if v585 {
																v596 = (((v181 as u64)) as *const u32).read_unaligned();
																v597 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v584, v87, v596);
																(v600, v601) = (v584, 0u32);
																'l245: loop {
																	'b265: {
																		v602 = any(&v600);
																		if v602 {
																			v616 = clt_r(splat(v601 as u32), v404);
																			v617 = and_r(v600, v616);
																			v618 = any(&v617);
																			if v618 {
																				(((v597.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v601)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																				v626 = bic_r(v617, v583);
																				v627 = any(&v626);
																				if v627 {
																					v630 = v601.wrapping_add(1u32);
																					(v600, v601) = (v626, v630);
																					continue 'l245;
																				} else {
																					break 'b265;
																				}
																			} else {
																				break 'b265;
																			}
																		} else {
																			break 'b265;
																		}
																	}
																	'b277: {
																		v604 = bic_r(v584, v583);
																		if any(&v604) { (((v597.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v404)[last(&v604)] as u32)); }
																		v607 = (words2(v409)[first(&v604) & 7] as u32);
																		if any(&v604) { (((v597.wrapping_add(((v607 as u64))) as u64)) as *mut u32).write_unaligned((words2(v461)[last(&v604)] as u32)); }
																		v612 = v607.wrapping_add(4u32).wrapping_add(160u32);
																		v613 = any(&v604);
																		if v613 {
																			if ((0u32 < v414)) {
																				(v633, v634, v635, v636, v637, v638, v639, v640, v641) = (v604, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v612 as u32));
																				'l281: loop {
																					'b288: {
																						v643 = (((base_on(&v633, (v156.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
																						v648 = (((base_on(&v633, (v156.wrapping_add(((v643.wrapping_add(4u32.wrapping_mul(v634)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v649 = bsl_r(v633, splat(v648 as u32), v635);
																						v650 = v648;
																						v652 = (((base_on(&v633, (v156.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
																						v657 = (((base_on(&v633, (v156.wrapping_add(((v652.wrapping_add(4u32.wrapping_mul(v650)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v658 = bsl_r(v633, splat(v657 as u32), v636);
																						v659 = v657;
																						v663 = (((base_on(&v633, (v156.wrapping_add(((v659.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v664 = any(&v633);
																						if v664 {
																							if ((1u32 < v663)) {
																								(v674, v675, v676, v677, v678, v679, v680) = (v633, 1u32, v637, v638, v639, v640, v641);
																								'l289: loop {
																									'b296: {
																										v681 = ie4386a9b7156c35c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v156, v165, v174, v634, v675);
																										if ((v681 == 0u32)) {
																											(v697, v698, v699, v700, v701) = (v676, v677, v678, v679, v680);
																											break 'b296;
																										} else {
																											v706 = i2eb60fbad263f2ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v156, v165, v174, v634, v675, v681);
																											if ((!v706)) {
																												(v697, v698, v699, v700, v701) = (v676, v677, v678, v679, v680);
																												break 'b296;
																											} else {
																												v710 = any(&v674);
																												if v710 {
																													'b311: {
																														v712 = v681.wrapping_sub(1u32);
																														v713 = (v712 & 255u32);
																														v714 = bsl_r(v674, v409, v676);
																														v715 = (words2(v714)[first(&v674) & 7] as u32);
																														v716 = v715.wrapping_add(4u32);
																														v718 = add_r(splat(v716 as u32), mul_r(splat(20u32 as u32), v677));
																														v723 = (((v101.wrapping_add((((5u32.wrapping_add(v713) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v724 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v87, v723);
																														v726 = (((v724.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v727 = (v726 == 810440018u32);
																														v728 = bsl_r(v674, splat(if v727 { u32::MAX } else { 0 }), v678);
																														v729 = v727;
																														if v729 {
																															v733 = (((v724.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																															v734 = bsl_r(v674, splat(v733 as u32), v679);
																															v738 = v734;
																															break 'b311;
																														} else {
																															v736 = bsl_r(v674, splat(0u32 as u32), v679);
																															v738 = v736;
																															break 'b311;
																														}
																													}
																													(v740, v741) = (v674, splat(16u32 as u32));
																													'l312: loop {
																														'b317: {
																															v742 = any(&v740);
																															if v742 {
																																v771 = clt_r(v741, mul_r(splat(2u32 as u32), v738));
																																v772 = and_r(v740, v771);
																																v773 = any(&v772);
																																if v773 {
																																	v777 = bsl_r(v772, mul_r(v741, splat(2u32 as u32)), v741);
																																	v778 = bic_r(v772, v583);
																																	(v740, v741) = (v778, v777);
																																	continue 'l312;
																																} else {
																																	break 'b317;
																																}
																															} else {
																																break 'b317;
																															}
																														}
																														v744 = bic_r(v674, v583);
																														v745 = add_r(v718, splat(0u32 as u32));
																														{ let i = words2(v745); stj_u32(v744, splat(v713 as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v749 = add_r(v718, splat(4u32 as u32));
																														v751 = add64(splat64(v597 as u64), cat_w(v749, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v749); stj_u32(v744, splat(v712.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v754 = add_r(v718, splat(8u32 as u32));
																														{ let i = words2(v754); stj_u32(v744, v741, |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v758 = add_r(v718, splat(12u32 as u32));
																														{ let i = words2(v758); stj_u32(v744, v680, |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v762 = add_r(v718, splat(16u32 as u32));
																														v764 = add64(splat64(v597 as u64), cat_w(v762, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v762); stj_u32(v744, add_r(v680, mul_r(splat(4u32 as u32), v741)), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v781, v782) = (v744, 0u32);
																														'l318: loop {
																															'b323: {
																																v783 = any(&v781);
																																if v783 {
																																	v794 = clt_r(splat(v782 as u32), v741);
																																	v795 = and_r(v781, v794);
																																	v796 = any(&v795);
																																	if v796 {
																																		v799 = 4u32.wrapping_mul(v782);
																																		v800 = add_r(v680, splat(v799 as u32));
																																		{ let i = words2(v800); stj_u32(v795, splat(0u32 as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v804 = bic_r(v795, v583);
																																		v805 = any(&v804);
																																		if v805 {
																																			v808 = v782.wrapping_add(1u32);
																																			(v781, v782) = (v804, v808);
																																			continue 'l318;
																																		} else {
																																			break 'b323;
																																		}
																																	} else {
																																		break 'b323;
																																	}
																																} else {
																																	break 'b323;
																																}
																															}
																															v785 = bic_r(v744, v583);
																															v789 = bsl_r(v785, add_r(v680, mul_r(splat(4u32 as u32), add_r(v741, v738))), v680);
																															v791 = bsl_r(v785, add_r(v677, splat(1u32 as u32)), v677);
																															(v697, v698, v699, v700, v701) = (v714, v791, v728, v738, v789);
																															break 'b296;
																														}
																													}
																												} else {
																													(v697, v698, v699, v700, v701) = (v676, v677, v678, v679, v680);
																													break 'b296;
																												}
																											}
																										}
																									}
																									v702 = bic_r(v674, v583);
																									v703 = any(&v702);
																									if v703 {
																										v811 = v675.wrapping_add(1u32);
																										if v703 {
																											if ((v811 < v663)) {
																												(v674, v675, v676, v677, v678, v679, v680) = (v702, v811, v697, v698, v699, v700, v701);
																												continue 'l289;
																											} else {
																												(v684, v685, v686, v687, v688) = (v697, v698, v699, v700, v701);
																												break 'b288;
																											}
																										} else {
																											(v684, v685, v686, v687, v688) = (v697, v698, v699, v700, v701);
																											break 'b288;
																										}
																									} else {
																										(v684, v685, v686, v687, v688) = (v697, v698, v699, v700, v701);
																										break 'b288;
																									}
																								}
																							} else {
																								(v684, v685, v686, v687, v688) = (v637, v638, v639, v640, v641);
																								break 'b288;
																							}
																						} else {
																							(v684, v685, v686, v687, v688) = (v637, v638, v639, v640, v641);
																							break 'b288;
																						}
																					}
																					v689 = bic_r(v633, v583);
																					v690 = any(&v689);
																					if v690 {
																						v819 = v634.wrapping_add(1u32);
																						if v690 {
																							if ((v819 < v414)) {
																								(v633, v634, v635, v636, v637, v638, v639, v640, v641) = (v689, v819, v649, v658, v684, v685, v686, v687, v688);
																								continue 'l281;
																							} else {
																								break 'b277;
																							}
																						} else {
																							break 'b277;
																						}
																					} else {
																						break 'b277;
																					}
																				}
																			} else {
																				break 'b277;
																			}
																		} else {
																			break 'b277;
																		}
																	}
																	v666 = bic_r(v604, v583);
																	v667 = any(&v666);
																	if v667 {
																		(((v242 as u64)) as *mut u32).write_unaligned((words2(v404)[last(&v666)] as u32));
																		v400 = v583;
																		break 'b93;
																	} else {
																		v400 = v583;
																		break 'b93;
																	}
																}
															} else {
																v400 = v583;
																break 'b93;
															}
														}
													} else {
														v400 = v583;
														break 'b93;
													}
												} else {
													v400 = v149;
													break 'b93;
												}
											}
										} else {
											v400 = v149;
											break 'b93;
										}
									}
									v401 = bic_r(v339, v400);
									(v249, v250) = (v401, v400);
									break 'b39;
								} else {
									(v249, v250) = (v276, v149);
									break 'b39;
								}
							} else {
								(v249, v250) = (v150, v149);
								break 'b39;
							}
						} else {
							(v249, v250) = (v150, v149);
							break 'b39;
						}
					}
					v251 = any(&v249);
					if v251 {
						'b55: {
							if v251 {
								(v832, v833, v834, v835) = (v249, 0u32, splat(v54 as u32), splat64(0u64 as u64));
								'l54: loop {
									'b74: {
										v836 = any(&v832);
										if v836 {
											if ((0u32 < v176)) {
												(v844, v845, v846) = (v832, 0u32, splat(0u32 as u32));
												'l82: loop {
													'b107: {
														v847 = iec2744a8477fcec2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v844, v87, v156, v159, v162, v165, v177, v168, v171, v845, v172, v174);
														v848 = cne_r(v847, splat(4294967295u32 as u32));
														v849 = v848;
														v850 = and_r(v844, v849);
														v851 = any(&v850);
														if v851 {
															v867 = ie7aa40187026ea8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v850, v156, v165, v168, v845, v172);
															v869 = bsl_r(v850, splat(if ((v867 == v833)) { u32::MAX } else { 0 }), v848);
															v872 = v869;
															break 'b107;
														} else {
															v872 = v848;
															break 'b107;
														}
													}
													'b137: {
														v873 = v872;
														v874 = and_r(v844, v873);
														v875 = any(&v874);
														if v875 {
															v877 = (words2(v847)[first(&v874) & 7] as u32);
															v878 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, v171, v877);
															v880 = bsl_r(v874, add_r(v846, splat(v878 as u32)), v846);
															v883 = v880;
															break 'b137;
														} else {
															v883 = v846;
															break 'b137;
														}
													}
													v884 = bic_r(v844, v250);
													v885 = any(&v884);
													if v885 {
														v887 = v845.wrapping_add(1u32);
														if v885 {
															if ((v887 < v176)) {
																(v844, v845, v846) = (v884, v887, v883);
																continue 'l82;
															} else {
																v853 = v883;
																break 'b74;
															}
														} else {
															v853 = v883;
															break 'b74;
														}
													} else {
														v853 = v883;
														break 'b74;
													}
												}
											} else {
												v853 = splat(0u32 as u32);
												break 'b74;
											}
										} else {
											v853 = splat(0u32 as u32);
											break 'b74;
										}
									}
									'b98: {
										v854 = bic_r(v832, v250);
										v856 = ceq_r(v853, splat(0u32 as u32));
										v857 = and_r(v854, v856);
										v858 = bic_r(v854, v857);
										v859 = bic_r(v858, v250);
										v860 = any(&v859);
										if v860 {
											v899 = (((v101.wrapping_add((((5u32.wrapping_add(v833) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v900 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, v87, v899);
											v901 = (words2(v853)[first(&v859) & 7] as u32);
											v902 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, v900, v901);
											v904 = ceq_r(v902, splat(4294967295u32 as u32));
											v905 = and_r(v859, v904);
											v906 = bic_r(v859, v904);
											v908 = bsl_r(v906, v902, bsl_r(v905, splat(268435455u32 as u32), v834));
											if v860 {
												if ((0u32 < v176)) {
													(v915, v916, v917, v918) = (v859, 0u32, v908, v835);
													'l125: loop {
														'b157: {
															v919 = iec2744a8477fcec2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v87, v156, v159, v162, v165, v177, v168, v171, v916, v172, v174);
															v920 = ceq_r(v919, splat(4294967295u32 as u32));
															v921 = v920;
															v922 = bic_r(v915, v921);
															v923 = any(&v922);
															if v923 {
																v930 = ie7aa40187026ea8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v922, v156, v165, v168, v916, v172);
																v932 = bsl_r(v922, splat(if ((v930 != v833)) { u32::MAX } else { 0 }), v920);
																v935 = v932;
																break 'b157;
															} else {
																v935 = v920;
																break 'b157;
															}
														}
														'b181: {
															v936 = v935;
															v937 = bic_r(v915, v936);
															v938 = any(&v937);
															if v938 {
																v940 = (words2(v919)[first(&v937) & 7] as u32);
																v941 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v937, v171, v940);
																v943 = bsl_r(v937, splat(if ((v941 == 0u32)) { u32::MAX } else { 0 }), v935);
																v946 = v943;
																break 'b181;
															} else {
																v946 = v935;
																break 'b181;
															}
														}
														'b207: {
															v947 = v946;
															v948 = and_r(v915, v947);
															v949 = bic_r(v915, v948);
															v950 = bic_r(v949, v250);
															v951 = any(&v950);
															if v951 {
																v956 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v919), splat(3u32 as u32))));
																{ let i = words2(v956); stj_u32(v950, v917, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v961 = cne_r(v917, splat(268435455u32 as u32));
																v962 = and_r(v950, v961);
																v963 = any(&v962);
																if v963 {
																	v971 = (words2(v919)[first(&v962) & 7] as u32);
																	v972 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v962, v171, v971);
																	v974 = bsl_r(v962, add_r(v917, splat(v972 as u32)), v917);
																	v975 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v962, v171, v971);
																	v978 = bsl_w(v962, add64(v918, splat64(((v975 as u64)) as u64)), v918);
																	(v966, v967) = (v974, v978);
																	break 'b207;
																} else {
																	(v966, v967) = (v917, v918);
																	break 'b207;
																}
															} else {
																(v966, v967) = (v917, v918);
																break 'b207;
															}
														}
														v968 = bic_r(v915, v250);
														v969 = any(&v968);
														if v969 {
															v981 = v916.wrapping_add(1u32);
															if v969 {
																if ((v981 < v176)) {
																	(v915, v916, v917, v918) = (v968, v981, v966, v967);
																	continue 'l125;
																} else {
																	(v911, v912) = (v908, v967);
																	break 'b98;
																}
															} else {
																(v911, v912) = (v908, v967);
																break 'b98;
															}
														} else {
															(v911, v912) = (v908, v967);
															break 'b98;
														}
													}
												} else {
													(v911, v912) = (v908, v835);
													break 'b98;
												}
											} else {
												(v911, v912) = (v908, v835);
												break 'b98;
											}
										} else {
											(v911, v912) = (v834, v835);
											break 'b98;
										}
									}
									v913 = any(&v854);
									if v913 {
										v989 = v833.wrapping_add(1u32);
										if v913 {
											if ((v989 < 8u32)) {
												(v832, v833, v834, v835) = (v854, v989, v911, v912);
												continue 'l54;
											} else {
												v838 = v912;
												break 'b55;
											}
										} else {
											v838 = v912;
											break 'b55;
										}
									} else {
										v838 = v912;
										break 'b55;
									}
								}
							} else {
								v838 = splat64(0u64 as u64);
								break 'b55;
							}
						}
						v839 = bic_r(v249, v250);
						v840 = any(&v839);
						if v840 {
							'b87: {
								if v840 {
									if ((0u32 < v176)) {
										(v999, v1000, v1001, v1002, v1003) = (v839, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
										'l99: loop {
											'b128: {
												v1004 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v999, v156, v165, v168, v1000, v172, v174);
												if ((v1004 == 4294967295u32)) {
													(v1016, v1017, v1018) = (v1001, v1002, v1003);
													break 'b128;
												} else {
													v1023 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v999, v156, v165, v168, v1000, v172);
													if ((!v1023)) {
														(v1016, v1017, v1018) = (v1001, v1002, v1003);
														break 'b128;
													} else {
														v1027 = any(&v999);
														if v1027 {
															v1030 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v1031 = bsl_r(v999, splat(v1030 as u32), v1001);
															v1036 = bsl_r(v999, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1031, splat(v1000 as u32)), splat(3u32 as u32)))), v1002);
															v1038 = add64(splat64(v168 as u64), cat_w(v1036, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v1036); stj_u32(v999, orr_r(splat(1610612736u32 as u32), v1003), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1042 = bsl_r(v999, add_r(v1003, splat(1u32 as u32)), v1003);
															(v1016, v1017, v1018) = (v1031, v1036, v1042);
															break 'b128;
														} else {
															(v1016, v1017, v1018) = (v1001, v1002, v1003);
															break 'b128;
														}
													}
												}
											}
											v1019 = bic_r(v999, v250);
											v1020 = any(&v1019);
											if v1020 {
												v1045 = v1000.wrapping_add(1u32);
												if v1020 {
													if ((v1045 < v176)) {
														(v999, v1000, v1001, v1002, v1003) = (v1019, v1045, v1016, v1017, v1018);
														continue 'l99;
													} else {
														v1007 = v1018;
														break 'b87;
													}
												} else {
													v1007 = v1018;
													break 'b87;
												}
											} else {
												v1007 = v1018;
												break 'b87;
											}
										}
									} else {
										v1007 = splat(v200 as u32);
										break 'b87;
									}
								} else {
									v1007 = splat(v200 as u32);
									break 'b87;
								}
							}
							v1008 = bic_r(v839, v250);
							v1009 = any(&v1008);
							if v1009 {
								'b132: {
									(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1007)[last(&v1008)] as u32));
									if v1009 {
										(v1057, v1058, v1059, v1060, v1061, v1062) = (v1008, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v838);
										'l131: loop {
											'b162: {
												v1063 = any(&v1057);
												if v1063 {
													if ((0u32 < v176)) {
														(v1071, v1072, v1073) = (v1057, 0u32, splat(0u32 as u32));
														'l172: loop {
															'b195: {
																v1074 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1071, v156, v165, v168, v1072, v172, v174);
																if ((v1074 == v1058)) {
																	v1091 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1071, v156, v165, v168, v1072, v172);
																	if ((!v1091)) {
																		v1096 = bsl_r(v1071, add_r(v1073, splat(1u32 as u32)), v1073);
																		v1099 = v1096;
																		break 'b195;
																	} else {
																		v1099 = v1073;
																		break 'b195;
																	}
																} else {
																	v1099 = v1073;
																	break 'b195;
																}
															}
															v1100 = bic_r(v1071, v250);
															v1101 = any(&v1100);
															if v1101 {
																v1103 = v1072.wrapping_add(1u32);
																if v1101 {
																	if ((v1103 < v176)) {
																		(v1071, v1072, v1073) = (v1100, v1103, v1099);
																		continue 'l172;
																	} else {
																		v1077 = v1099;
																		break 'b162;
																	}
																} else {
																	v1077 = v1099;
																	break 'b162;
																}
															} else {
																v1077 = v1099;
																break 'b162;
															}
														}
													} else {
														v1077 = splat(0u32 as u32);
														break 'b162;
													}
												} else {
													v1077 = splat(0u32 as u32);
													break 'b162;
												}
											}
											'b186: {
												v1078 = bic_r(v1057, v250);
												v1080 = ceq_r(v1077, splat(0u32 as u32));
												v1081 = and_r(v1078, v1080);
												v1082 = bic_r(v1078, v1081);
												v1083 = bic_r(v1082, v250);
												v1084 = any(&v1083);
												if v1084 {
													v1115 = (((v101.wrapping_add((((5u32.wrapping_add(v1058) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v1116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v87, v1115);
													v1117 = (words2(v1077)[first(&v1083) & 7] as u32);
													v1118 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v1116, v1117);
													v1120 = ceq_r(v1118, splat(4294967295u32 as u32));
													v1121 = and_r(v1083, v1120);
													v1122 = bic_r(v1083, v1120);
													v1124 = bsl_r(v1122, v1118, bsl_r(v1121, splat(268435455u32 as u32), v1059));
													if v1084 {
														if ((0u32 < v176)) {
															(v1133, v1134, v1135, v1136, v1137, v1138) = (v1083, 0u32, v1060, v1061, v1124, v1062);
															'l210: loop {
																'b238: {
																	v1139 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1133, v156, v165, v168, v1134, v172, v174);
																	if ((v1139 != v1058)) {
																		(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																		break 'b238;
																	} else {
																		v1155 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1133, v156, v165, v168, v1134, v172);
																		if v1155 {
																			(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																			break 'b238;
																		} else {
																			v1158 = any(&v1133);
																			if v1158 {
																				v1161 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1162 = bsl_r(v1133, splat(v1161 as u32), v1135);
																				v1167 = bsl_r(v1133, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1162, splat(v1134 as u32)), splat(3u32 as u32)))), v1136);
																				v1169 = add64(splat64(v168 as u64), cat_w(v1167, R([vdupq_n_u32(0); 2])));
																				{ let i = words2(v1167); stj_u32(v1133, orr_r(splat(1610612736u32 as u32), v1137), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1173 = cne_r(v1137, splat(268435455u32 as u32));
																				v1174 = and_r(v1133, v1173);
																				v1176 = bsl_r(v1174, add_r(v1137, splat(1u32 as u32)), v1137);
																				v1178 = bsl_w(v1174, add64(v1138, splat64(1u64 as u64)), v1138);
																				(v1147, v1148, v1149, v1150) = (v1162, v1167, v1176, v1178);
																				break 'b238;
																			} else {
																				(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																				break 'b238;
																			}
																		}
																	}
																}
																v1151 = bic_r(v1133, v250);
																v1152 = any(&v1151);
																if v1152 {
																	v1181 = v1134.wrapping_add(1u32);
																	if v1152 {
																		if ((v1181 < v176)) {
																			(v1133, v1134, v1135, v1136, v1137, v1138) = (v1151, v1181, v1147, v1148, v1149, v1150);
																			continue 'l210;
																		} else {
																			(v1127, v1128, v1129, v1130) = (v1124, v1147, v1148, v1150);
																			break 'b186;
																		}
																	} else {
																		(v1127, v1128, v1129, v1130) = (v1124, v1147, v1148, v1150);
																		break 'b186;
																	}
																} else {
																	(v1127, v1128, v1129, v1130) = (v1124, v1147, v1148, v1150);
																	break 'b186;
																}
															}
														} else {
															(v1127, v1128, v1129, v1130) = (v1124, v1060, v1061, v1062);
															break 'b186;
														}
													} else {
														(v1127, v1128, v1129, v1130) = (v1124, v1060, v1061, v1062);
														break 'b186;
													}
												} else {
													(v1127, v1128, v1129, v1130) = (v1059, v1060, v1061, v1062);
													break 'b186;
												}
											}
											v1131 = any(&v1078);
											if v1131 {
												v1189 = v1058.wrapping_add(1u32);
												if v1131 {
													if ((v1189 < 8u32)) {
														(v1057, v1058, v1059, v1060, v1061, v1062) = (v1078, v1189, v1127, v1128, v1129, v1130);
														continue 'l131;
													} else {
														v1065 = v1130;
														break 'b132;
													}
												} else {
													v1065 = v1130;
													break 'b132;
												}
											} else {
												v1065 = v1130;
												break 'b132;
											}
										}
									} else {
										v1065 = v838;
										break 'b132;
									}
								}
								v1066 = bic_r(v1008, v250);
								v1067 = any(&v1066);
								if v1067 {
									v1197 = v236.wrapping_add(344u64);
									v1198 = (((v1197 as u64)) as *const u64).read_unaligned();
									(((v1197 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1198 as u64), v1065))[last(&v1066)] as u64));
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

