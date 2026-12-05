//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_filter_scan_inner`, called.
pub(super) unsafe fn iaa694d1a9746e911(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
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
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v159: u32;
	let mut v166: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v196: u32;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v192: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<2>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v316: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146) = (v125, 0u32, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v147 = any(&v143);
						if v147 {
							v153 = splat(if ((v144 < v136)) { u32::MAX } else { 0 });
							v154 = and_r(v143, v153);
							v155 = any(&v154);
							if v155 {
								'b25: {
									v159 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v159.wrapping_mul(v144).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v169 = splat(if ((v166.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
									v170 = and_r(v154, v169);
									v171 = bic_r(v154, v170);
									v172 = bic_r(v171, v124);
									v173 = any(&v172);
									if v173 {
										v176 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, v131, v134, v144, v140);
										if v176 {
											v186 = bsl_r(v172, add_r(v145, splat(((v166 & 268435455u32)) as u32)), v145);
											(v179, v180) = (v186, v146);
											break 'b25;
										} else {
											v190 = bsl_r(v172, add_r(v146, splat(((v166 & 268435455u32)) as u32)), v146);
											(v179, v180) = (v145, v190);
											break 'b25;
										}
									} else {
										(v179, v180) = (v145, v146);
										break 'b25;
									}
								}
								v181 = bic_r(v154, v124);
								v182 = any(&v181);
								if v182 {
									v192 = v144.wrapping_add(1u32);
									(v143, v144, v145, v146) = (v181, v192, v179, v180);
									continue 'l13;
								} else {
									(v149, v150) = (v180, v179);
									break 'b18;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b18;
							}
						} else {
							(v149, v150) = (v146, v145);
							break 'b18;
						}
					}
					if v126 {
						'b30: {
							v196 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v196 != 0u32)) {
								v207 = 0u32;
								break 'b30;
							} else {
								v202 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v202);
								v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v207 = v205;
								break 'b30;
							}
						}
						v208 = v76.wrapping_add(28u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v209);
						v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v213 = 4u32.wrapping_mul(v139);
						v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v149))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v219 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v218);
						if ((!v219)) {
							return ;
						} else {
							if v126 {
								v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v229 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v228);
								if ((!v229)) {
									return ;
								} else {
									if v126 {
										v236 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v237 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v236);
										i5f2a29165efb9fc0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v237, v136, v140, 5u32);
										v240 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v241 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v240);
										v242 = (((v208 as u64)) as *const u32).read_unaligned();
										v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v242);
										v245 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v246 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v245);
										(v249, v250, v251, v252) = (v125, 0u32, splat(v212 as u32), splat(v207 as u32));
										'l39: loop {
											'b44: {
												v253 = any(&v249);
												if v253 {
													v259 = splat(if ((v250 < v136)) { u32::MAX } else { 0 });
													v260 = and_r(v249, v259);
													v261 = any(&v260);
													if v261 {
														'b51: {
															v264 = v134.wrapping_add(324u64);
															v265 = (((v264 as u64)) as *const u32).read_unaligned();
															v272 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
															v276 = and_r(v260, v275);
															v277 = bic_r(v260, v276);
															v278 = bic_r(v277, v124);
															v279 = any(&v278);
															if v279 {
																v282 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v278, v131, v134, v250, v140);
																if v282 {
																	v290 = (((v264 as u64)) as *const u32).read_unaligned();
																	v296 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v296 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v251))[last(&v278)] as u32));
																	v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																	(v285, v286) = (v301, v252);
																	break 'b51;
																} else {
																	v303 = (((v264 as u64)) as *const u32).read_unaligned();
																	v309 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v309 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v252))[last(&v278)] as u32));
																	v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																	(v285, v286) = (v251, v314);
																	break 'b51;
																}
															} else {
																(v285, v286) = (v251, v252);
																break 'b51;
															}
														}
														v287 = bic_r(v260, v124);
														v288 = any(&v287);
														if v288 {
															v316 = v250.wrapping_add(1u32);
															(v249, v250, v251, v252) = (v287, v316, v285, v286);
															continue 'l39;
														} else {
															(v255, v256) = (v286, v285);
															break 'b44;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b44;
													}
												} else {
													(v255, v256) = (v252, v251);
													break 'b44;
												}
											}
											if v126 {
												(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v125)] as u32));
												(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v256)[last(&v125)] as u32));
												(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												return ;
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
	}
}

/// `consolidate_passes_items_inner`, called.
pub(super) unsafe fn iaa898a5bf9784ff0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v142 = i76d9cb65b8b70e7c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `wave_filter_write_items_inner`, called.
pub(super) unsafe fn iaaa0db5788fe8b02(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_flipped`, called.
pub(super) unsafe fn iaaab37c29635eaa8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: bool, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v77: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b3: {
		v1 = k;
		if a3 {
			v12 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v16 = v12;
			break 'b3;
		} else {
			v14 = lda_u32(a1, v1);
			v16 = v14;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v18 = lda_u32(a1, v1);
			v23 = v18;
			break 'b6;
		} else {
			v21 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v23 = v21;
			break 'b6;
		}
	}
	'b11: {
		v24 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, v16, a4);
		v25 = cne_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			'b12: {
				v30 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v31 = (l64(a0)[first(&v27) & 7] as u64);
				v33 = eq64(a0, splat64(v31 as u64));
				v34 = bic_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v27, a0, v24);
					v45 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v27, 80);
					break 'b12;
				} else {
					i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v27, v31, v24);
					v49 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v27, 80);
					break 'b12;
				}
			}
			v52 = i931f5fd36f603f78(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v27, a0, v16, v24, v30, a4);
			v53 = bsl_r(v27, v52, v25);
			v38 = v53;
			break 'b11;
		} else {
			v38 = v25;
			break 'b11;
		}
	}
	'b17: {
		v39 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
		v40 = v39;
		v41 = bic_r(v1, v40);
		v42 = any(&v41);
		if v42 {
			'b20: {
				v55 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v41, a0, v23, a4);
				v56 = cne_r(v55, splat(4294967295u32 as u32));
				v57 = v56;
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					'b23: {
						v68 = fla((cx.fp as u64).wrapping_add(14592), 80);
						v69 = (l64(a0)[first(&v58) & 7] as u64);
						v71 = eq64(a0, splat64(v69 as u64));
						v72 = bic_r(v58, v71);
						v73 = any(&v72);
						if v73 {
							i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v58, a0, v55);
							v80 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v58, 80);
							break 'b23;
						} else {
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v58, v69, v55);
							v84 = fla((cx.fp as u64).wrapping_add(26624), 80);
							cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v58, 80);
							break 'b23;
						}
					}
					v87 = i931f5fd36f603f78(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v58, a0, v23, v55, v68, a4);
					v88 = bsl_r(v58, v87, v56);
					v76 = v88;
					break 'b20;
				} else {
					v76 = v56;
					break 'b20;
				}
			}
			v77 = bsl_r(v41, v76, v39);
			v62 = v77;
			break 'b17;
		} else {
			v62 = v39;
			break 'b17;
		}
	}
	'b26: {
		v63 = v62;
		v64 = and_r(v1, v63);
		v65 = bic_r(v1, v64);
		v66 = any(&v65);
		if v66 {
			'b27: {
				v90 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v65, a0, v16, a4);
				v91 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v92 = (l64(a0)[first(&v65) & 7] as u64);
				v94 = eq64(a0, splat64(v92 as u64));
				v95 = bic_r(v65, v94);
				v96 = any(&v95);
				if v96 {
					i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v65, a0, v90);
					v102 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v65, 80);
					break 'b27;
				} else {
					i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v65, v92, v90);
					v106 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v65, 80);
					break 'b27;
				}
			}
			'b30: {
				v109 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v65, v91, a4, splat(a2 as u32));
				sta_u64(a5, v65, v109);
				v111 = lda_u64(a5, v65);
				v112 = (words2(v23)[first(&v65) & 7] as u32);
				v113 = iecab33740f127554(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v65, a0, v112, a2, v111);
				v115 = ceq_r(cne_r(v113, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 2]));
				v116 = v115;
				v117 = and_r(v65, v116);
				v118 = any(&v117);
				if v118 {
					v120 = lda_u64(a5, v117);
					v121 = (words2(v16)[first(&v117) & 7] as u32);
					v122 = iecab33740f127554(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v117, a0, v121, a2, v120);
					v124 = bsl_r(v117, ceq_r(v122, a4), v115);
					v127 = v124;
					break 'b30;
				} else {
					v127 = v115;
					break 'b30;
				}
			}
			v128 = bsl_r(v65, v127, splat(if false { u32::MAX } else { 0 }));
			v99 = v128;
			break 'b26;
		} else {
			v99 = splat(if false { u32::MAX } else { 0 });
			break 'b26;
		}
	}
	return v99;
}

/// `wave_head_header_inner`, called.
pub(super) unsafe fn iaab5f3935e229bf5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v166: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v188: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v180: u32;
	let mut v206: u32;
	let mut v201: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u64;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v233: u32;
	let mut v259: u32;
	let mut v254: u32;
	let mut v261: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v272: u32;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v357: u32;
	let mut v339: u32;
	let mut v365: u32;
	let mut v360: u32;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v392: u32;
	let mut v418: u32;
	let mut v413: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v431: u32;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v440: u64;
	let mut v453: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u32;
	let mut v459: u32;
	let mut v463: u32;
	let mut v445: u32;
	let mut v471: u32;
	let mut v466: u32;
	let mut v473: u32;
	let mut v474: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v484: u32;
	let mut v487: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v493: u64;
	let mut v506: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v510: u32;
	let mut v512: u32;
	let mut v516: u32;
	let mut v498: u32;
	let mut v519: u32;
	let mut v521: u32;
	let mut v522: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v532: u32;
	let mut v535: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v541: u64;
	let mut v546: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v65) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v97 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v102 = (((v93.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v97, splat(v102 as u32));
			v104 = v103;
			v105 = bic_r(v13, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v109 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v110 = (v109 != 0u32);
					if v110 {
						v125 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v123 = bsl_r(v105, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
						v125 = v123;
						break 'b8;
					}
				}
				v126 = bsl_r(v105, v125, v103);
				v113 = v126;
				break 'b7;
			} else {
				v113 = v103;
				break 'b7;
			}
		}
		v114 = v113;
		v115 = and_r(v13, v114);
		v116 = bic_r(v13, v115);
		v117 = any(&v116);
		if v117 {
			'b15: {
				v128 = v86.wrapping_add(16u64);
				v129 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v129.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v135 = v83.wrapping_add(52u64);
						v136 = (((v135 as u64)) as *const u32).read_unaligned();
						v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v136);
						v139 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v141 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v145 = v139.wrapping_add(128u32.wrapping_mul(v141.wrapping_mul(8u32).wrapping_add(0u32)));
						if v117 {
							v153 = 0u32;
							'l16: loop {
								v155 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v155);
								v157 = 4u32.wrapping_mul(v153);
								v160 = v156.wrapping_add(((344u32.wrapping_add(v157) as u64)));
								v161 = (((v135 as u64)) as *const u32).read_unaligned();
								v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v161);
								v166 = (((v162.wrapping_add(((v145.wrapping_add(v157) as u64))) as u64)) as *const u32).read_unaligned();
								(((v160 as u64)) as *mut u32).write_unaligned(v166);
								if v117 {
									v180 = v153.wrapping_add(1u32);
									if v117 {
										if ((v180 < 32u32)) {
											v153 = v180;
											continue 'l16;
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
					}
					v169 = v83.wrapping_add(20u64);
					v170 = (((v169 as u64)) as *const u32).read_unaligned();
					v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v170);
					v172 = (((v169 as u64)) as *const u32).read_unaligned();
					v173 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v172);
					v175 = (((v173.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v171, v175);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v148 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v188 = v83.wrapping_add(52u64);
						v189 = (((v188 as u64)) as *const u32).read_unaligned();
						v190 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v189);
						v192 = (((v190.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v194 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v198 = v192.wrapping_add(128u32.wrapping_mul(v194.wrapping_mul(8u32).wrapping_add(1u32)));
						if v117 {
							v206 = 0u32;
							'l27: loop {
								v208 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v209 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v208);
								v210 = 4u32.wrapping_mul(v206);
								v213 = v209.wrapping_add(((344u32.wrapping_add(v210) as u64)));
								v214 = (((v188 as u64)) as *const u32).read_unaligned();
								v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v214);
								v219 = (((v215.wrapping_add(((v198.wrapping_add(v210) as u64))) as u64)) as *const u32).read_unaligned();
								(((v213 as u64)) as *mut u32).write_unaligned(v219);
								if v117 {
									v233 = v206.wrapping_add(1u32);
									if v117 {
										if ((v233 < 32u32)) {
											v206 = v233;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v222 = v83.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v225);
					v228 = (((v226.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v224, v228);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v201 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v201.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v241 = v83.wrapping_add(52u64);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v242);
						v245 = (((v243.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v247 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v251 = v245.wrapping_add(128u32.wrapping_mul(v247.wrapping_mul(8u32).wrapping_add(2u32)));
						if v117 {
							v259 = 0u32;
							'l40: loop {
								v261 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v262 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v261);
								v263 = 4u32.wrapping_mul(v259);
								v266 = v262.wrapping_add(((344u32.wrapping_add(v263) as u64)));
								v267 = (((v241 as u64)) as *const u32).read_unaligned();
								v268 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v267);
								v272 = (((v268.wrapping_add(((v251.wrapping_add(v263) as u64))) as u64)) as *const u32).read_unaligned();
								(((v266 as u64)) as *mut u32).write_unaligned(v272);
								if v117 {
									v286 = v259.wrapping_add(1u32);
									if v117 {
										if ((v286 < 32u32)) {
											v259 = v286;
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
					v275 = v83.wrapping_add(28u64);
					v276 = (((v275 as u64)) as *const u32).read_unaligned();
					v277 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v276);
					v278 = (((v275 as u64)) as *const u32).read_unaligned();
					v279 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v277, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v254 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v254.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v83.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v117 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v117 {
									v339 = v312.wrapping_add(1u32);
									if v117 {
										if ((v339 < 32u32)) {
											v312 = v339;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v328 = v83.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v329);
					v331 = (((v328 as u64)) as *const u32).read_unaligned();
					v332 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v331);
					v334 = (((v332.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v330, v334);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v347 = v83.wrapping_add(52u64);
						v348 = (((v347 as u64)) as *const u32).read_unaligned();
						v349 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v348);
						v351 = (((v349.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v353 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v357 = v351.wrapping_add(128u32.wrapping_mul(v353.wrapping_mul(8u32).wrapping_add(4u32)));
						if v117 {
							v365 = 0u32;
							'l66: loop {
								v367 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v368 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v367);
								v369 = 4u32.wrapping_mul(v365);
								v372 = v368.wrapping_add(((344u32.wrapping_add(v369) as u64)));
								v373 = (((v347 as u64)) as *const u32).read_unaligned();
								v374 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v373);
								v378 = (((v374.wrapping_add(((v357.wrapping_add(v369) as u64))) as u64)) as *const u32).read_unaligned();
								(((v372 as u64)) as *mut u32).write_unaligned(v378);
								if v117 {
									v392 = v365.wrapping_add(1u32);
									if v117 {
										if ((v392 < 32u32)) {
											v365 = v392;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v381 = v83.wrapping_add(36u64);
					v382 = (((v381 as u64)) as *const u32).read_unaligned();
					v383 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v382);
					v384 = (((v381 as u64)) as *const u32).read_unaligned();
					v385 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v384);
					v387 = (((v385.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v383, v387);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v360 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v360.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v400 = v83.wrapping_add(52u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v401);
						v404 = (((v402.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v406 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v410 = v404.wrapping_add(128u32.wrapping_mul(v406.wrapping_mul(8u32).wrapping_add(5u32)));
						if v117 {
							v418 = 0u32;
							'l79: loop {
								v420 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v421 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v420);
								v422 = 4u32.wrapping_mul(v418);
								v425 = v421.wrapping_add(((344u32.wrapping_add(v422) as u64)));
								v426 = (((v400 as u64)) as *const u32).read_unaligned();
								v427 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v426);
								v431 = (((v427.wrapping_add(((v410.wrapping_add(v422) as u64))) as u64)) as *const u32).read_unaligned();
								(((v425 as u64)) as *mut u32).write_unaligned(v431);
								if v117 {
									v445 = v418.wrapping_add(1u32);
									if v117 {
										if ((v445 < 32u32)) {
											v418 = v445;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v434 = v83.wrapping_add(40u64);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v435);
					v437 = (((v434 as u64)) as *const u32).read_unaligned();
					v438 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v437);
					v440 = (((v438.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v436, v440);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v413 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v413.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v453 = v83.wrapping_add(52u64);
						v454 = (((v453 as u64)) as *const u32).read_unaligned();
						v455 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v454);
						v457 = (((v455.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v459 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v463 = v457.wrapping_add(128u32.wrapping_mul(v459.wrapping_mul(8u32).wrapping_add(6u32)));
						if v117 {
							v471 = 0u32;
							'l92: loop {
								v473 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v474 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v473);
								v475 = 4u32.wrapping_mul(v471);
								v478 = v474.wrapping_add(((344u32.wrapping_add(v475) as u64)));
								v479 = (((v453 as u64)) as *const u32).read_unaligned();
								v480 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v479);
								v484 = (((v480.wrapping_add(((v463.wrapping_add(v475) as u64))) as u64)) as *const u32).read_unaligned();
								(((v478 as u64)) as *mut u32).write_unaligned(v484);
								if v117 {
									v498 = v471.wrapping_add(1u32);
									if v117 {
										if ((v498 < 32u32)) {
											v471 = v498;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v487 = v83.wrapping_add(44u64);
					v488 = (((v487 as u64)) as *const u32).read_unaligned();
					v489 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v488);
					v490 = (((v487 as u64)) as *const u32).read_unaligned();
					v491 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v490);
					v493 = (((v491.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v489, v493);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v466 = (((v128 as u64)) as *const u32).read_unaligned();
			if ((((v466.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v506 = v83.wrapping_add(52u64);
					v507 = (((v506 as u64)) as *const u32).read_unaligned();
					v508 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v507);
					v510 = (((v508.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v512 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v516 = v510.wrapping_add(128u32.wrapping_mul(v512.wrapping_mul(8u32).wrapping_add(7u32)));
					if v117 {
						v519 = 0u32;
						'l104: loop {
							v521 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v522 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v521);
							v523 = 4u32.wrapping_mul(v519);
							v526 = v522.wrapping_add(((344u32.wrapping_add(v523) as u64)));
							v527 = (((v506 as u64)) as *const u32).read_unaligned();
							v528 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v527);
							v532 = (((v528.wrapping_add(((v516.wrapping_add(v523) as u64))) as u64)) as *const u32).read_unaligned();
							(((v526 as u64)) as *mut u32).write_unaligned(v532);
							if v117 {
								v546 = v519.wrapping_add(1u32);
								if v117 {
									if ((v546 < 32u32)) {
										v519 = v546;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v535 = v83.wrapping_add(48u64);
				v536 = (((v535 as u64)) as *const u32).read_unaligned();
				v537 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v536);
				v538 = (((v535 as u64)) as *const u32).read_unaligned();
				v539 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v538);
				v541 = (((v539.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v537, v541);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn iab6cbab15346494e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v142 = if8131b52555c6f5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `merge_ranks_inner`, called.
pub(super) unsafe fn iab7f7b616eca2281(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(115200);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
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
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v113 = fla((cx.fp as u64).wrapping_add(26880), 216);
				ia3971b5ce5c0acda(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, v53, v67, v70, false);
				v115 = fla((cx.fp as u64).wrapping_add(118272), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(118272), &v100, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v100, 216);
				v119 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v120 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v121 = v67.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, v53, v122);
				v124 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, v123, v119);
				v126 = fla((cx.fp as u64).wrapping_add(101376), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(101376), &v100, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v100, 64);
				v130 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v132 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v133 = (((v121 as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, v53, v133);
				v135 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v137 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, v53, v137);
				v139 = fla((cx.fp as u64).wrapping_add(98304), 64);
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v141 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v143 = lda_u32(add64(v141, splat64(4u64 as u64)), v100);
				v144 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, splat64(v138 as u64), v112, v143);
				v146 = fla((cx.fp as u64).wrapping_add(124416), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(124416), &v100, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v100, 104);
				v150 = ld_u64(((cx.fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v152 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v154 = lda_u32(add64(v130, splat64(20u64 as u64)), v100);
				v156 = clt_r(v81, v154);
				v157 = and_r(v100, v156);
				v158 = any(&v157);
				if v158 {
					i67a02c83082d1a47(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v157, v112, v120, v135, splat64(v134 as u64), v81);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v165 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v167 = lda_u32(add64(v165, splat64(0u64 as u64)), v100);
				v169 = clt_r(v81, v167);
				v170 = and_r(v100, v169);
				v171 = any(&v170);
				if v171 {
					cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v170, 64);
					v174 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v175 = fla((cx.fp as u64).wrapping_add(98328), 64);
					v176 = ld_u32(((cx.fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
					v177 = fla((cx.fp as u64).wrapping_add(98348), 64);
					v178 = ld_u32(((cx.fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
					v179 = fla((cx.fp as u64).wrapping_add(100864), 16);
					{ let i = words2(iota(0)); stj_u64(v170, v174, |j| (((cx.fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v170, v176, |j| (((cx.fp as u64).wrapping_add(100864).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v170, v178, |j| (((cx.fp as u64).wrapping_add(100864).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v186 = fla((cx.fp as u64).wrapping_add(44800), 16);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(100864), &v170, 16);
					cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v170, 64);
					v189 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(0u64 as u64)), v170);
					v192 = id9851094c348a293(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v170, v186, v191, v81);
					sta_u32(add64(v130, cat_w(add_r(v132, mul_r(splat(4u32 as u32), v192)), R([vdupq_n_u32(0); 2]))), v170, v81);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v200 = fla((cx.fp as u64).wrapping_add(45312), 216);
			i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, v112);
			v202 = fla((cx.fp as u64).wrapping_add(114176), 216);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(114176), &v100, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
			v205 = fla((cx.fp as u64).wrapping_add(52224), 216);
			i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v100, v112);
			cpyb((cx.fp as u64).wrapping_add(52224), (cx.fp as u64).wrapping_add(114176), &v100, 216);
			v209 = ld_u32(((cx.fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v210 = add_r(v204, v209);
			cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v100, 64);
			v212 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
			v214 = lda_u32(add64(v212, splat64(4u64 as u64)), v100);
			v217 = clt_r(v81, mul_r(v210, v214));
			v218 = and_r(v100, v217);
			v219 = any(&v218);
			if v219 {
				v221 = fla((cx.fp as u64).wrapping_add(68352), 480);
				i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v218, v112, splat64(v134 as u64));
				v223 = fla((cx.fp as u64).wrapping_add(135680), 480);
				cpyb((cx.fp as u64).wrapping_add(68352), (cx.fp as u64).wrapping_add(135680), &v218, 480);
				v225 = fla((cx.fp as u64).wrapping_add(59136), 288);
				ib8b5440f4f0ec24d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v218, v135, v221, splat64(v134 as u64));
				v227 = fla((cx.fp as u64).wrapping_add(126464), 288);
				cpyb((cx.fp as u64).wrapping_add(59136), (cx.fp as u64).wrapping_add(126464), &v218, 288);
				v229 = fla((cx.fp as u64).wrapping_add(83712), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v218, v112);
				cpyb((cx.fp as u64).wrapping_add(83712), (cx.fp as u64).wrapping_add(114176), &v218, 216);
				v232 = ld_u32(((cx.fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
				v233 = fla((cx.fp as u64).wrapping_add(90624), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v218, v112);
				cpyb((cx.fp as u64).wrapping_add(90624), (cx.fp as u64).wrapping_add(114176), &v218, 216);
				v237 = ld_u32(((cx.fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v238 = add_r(v232, v237);
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v218, 64);
				v240 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v242 = lda_u32(add64(v240, splat64(4u64 as u64)), v218);
				v244 = ib49cfb91b0dd8c1d(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v218, v225, mul_r(v238, v242), v81);
				sta_u32(add64(v150, cat_w(add_r(v152, mul_r(splat(4u32 as u32), v244)), R([vdupq_n_u32(0); 2]))), v218, v81);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe fn iab91c93e2c3df410(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v14.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32 == 0u32)) {
			v43 = 4294967295u32;
			break 'b3;
		} else {
			v36 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v21, a4);
			v40 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = i3ea521a0e95832c9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, v40);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `state_count`, called.
pub(super) unsafe fn iabe4689da6a0a9be(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v25: R<2>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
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
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0u64;
	v13 = 0u32;
	v14 = false;
	(v16, v17, v18, v19, v20, v21, v22) = (v1, a1, splat64(v12 as u64), splat(v13 as u32), splat(if v14 { u32::MAX } else { 0 }), splat(if v14 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v23 = any(&v16);
			if v23 {
				v29 = cne_r(v17, splat(4294967295u32 as u32));
				v30 = and_r(v16, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v34 = fla((cx.fp as u64).wrapping_add(6912), 80);
						v35 = fla((cx.fp as u64).wrapping_add(9472), 80);
						v36 = (l64(a0)[first(&v30) & 7] as u64);
						v38 = eq64(a0, splat64(v36 as u64));
						v39 = bic_r(v30, v38);
						v40 = any(&v39);
						if v40 {
							i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, a0, v17);
							v44 = fla((cx.fp as u64).wrapping_add(22016), 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v30, 80);
							break 'b9;
						} else {
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, v36, v17);
							v48 = fla((cx.fp as u64).wrapping_add(22016), 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v30, 80);
							break 'b9;
						}
					}
					'b14: {
						cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v30, 80);
						v53 = ld_u64(((cx.fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v57 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v58 = bsl_w(v30, v53, v18);
						v59 = bsl_r(v30, v55, v19);
						v60 = bsl_r(v30, v57, v20);
						v62 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
						v63 = and_r(v30, v62);
						v64 = any(&v63);
						if v64 {
							'b15: {
								v66 = fla((cx.fp as u64).wrapping_add(12032), 4);
								v67 = fla((cx.fp as u64).wrapping_add(12288), 4);
								v68 = if1bcda1ac5dd4e89(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v63, v34, a2, v66, v67);
								v69 = v68;
								v70 = and_r(v63, v69);
								v71 = any(&v70);
								if v71 {
									v79 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12032)) as *const u32).add(4 * r))));
									v80 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(4 * r))));
									v81 = i86a60ee75d9f556f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v70, v58, v79, v80, a3, a4);
									v82 = bsl_r(v70, v81, v68);
									v85 = v82;
									break 'b15;
								} else {
									v85 = v68;
									break 'b15;
								}
							}
							v86 = bsl_r(v63, v85, v21);
							v87 = orr_r(v22, v63);
							(v74, v75) = (v87, v86);
							break 'b14;
						} else {
							(v74, v75) = (v22, v21);
							break 'b14;
						}
					}
					v76 = bic_r(v30, v74);
					v77 = bsl_r(v76, v59, v17);
					(v16, v17, v18, v19, v20, v21, v22) = (v76, v77, v58, v59, v60, v75, v74);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = bic_r(v1, v22);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `merge_sketch`'s chunk of every lane.
pub(super) unsafe fn iac063198ca2e8b3b(cx: Cx) {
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
	ic1f90168d29d37be(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_counts`, called.
pub(super) unsafe fn iac526fa6dc74a09a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = i5f7fbb290d92393d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn iacb39b1657f49205(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	v4 = k;
	v20 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v4);
	v22 = and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(15u32 as u32));
	v24 = i190366a4936d29b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
	v29 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v22), 8u32);
	v31 = cge_r(v22, splat(8u32 as u32));
	v32 = bic_r(v4, v31);
	v33 = (!0u64);
	return and_r(v29, bsl_w(v32, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v22, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v33 as u64)));
}

/// `docs_of_docs_of`'s chunk of every lane.
pub(super) unsafe fn iacba69364bcbffb1(cx: Cx) {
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
	i8cb6568d98fcd493(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `anti_rows_header_items_inner`, called.
pub(super) unsafe fn iad0979d0efa7f94f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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

/// `wave_retract_write_items`'s chunk of every lane.
pub(super) unsafe fn iad1b7ab077a11bbc(cx: Cx) {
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
	i0704e367166a68c5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_kills`, called.
pub(super) unsafe fn iad1cbec140829369(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = ib21ccdf9e20db8ea(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `wv_rhead`, called.
pub(super) unsafe fn iad33990566bbc7c6(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (cx.fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i621eb1366089a0b3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v40, v17, a1, a2, a3);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `wave_head_clear`'s chunk of every lane.
pub(super) unsafe fn iad4a99ccae78d73a(cx: Cx) {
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
	id0c7ec858c36e9ef(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `blob_find`, called.
pub(super) unsafe fn iad87318852d5f7ce(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u64) -> bool {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v52: u32;
	let mut v47: R<2>;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: i64;
	let mut v62: i64;
	let mut v63: bool;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v72: bool;
	let mut v75: bool;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u32;
	let mut v92: i64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v99: i64;
	let mut v102: u64;
	let mut v103: u32;
	let mut v106: i64;
	let mut v109: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (cx.fp as u64).wrapping_add(6400);
		v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(37632);
		v22 = (cx.fp as u64).wrapping_add(49408);
		i1490985849d93c70(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v4, a0, a1);
		v24 = (cx.fp as u64).wrapping_add(91136);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 368);
		core::ptr::copy((v22 as u64) as *const u8, (v21 as u64) as *mut u8, 368);
		v27 = (cx.fp as u64).wrapping_add(37936);
		(((v27 as u64)) as *mut u32).write_unaligned(1u32);
		v29 = (cx.fp as u64).wrapping_add(37912);
		(((v29 as u64)) as *mut u64).write_unaligned(0u64);
		v31 = (cx.fp as u64).wrapping_add(37896);
		(((v31 as u64)) as *mut i64).write_unaligned(v20);
		v33 = (cx.fp as u64).wrapping_add(61440);
		core::ptr::copy((v21 as u64) as *const u8, (v33 as u64) as *mut u8, 368);
		v35 = (cx.fp as u64).wrapping_add(18176);
		core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 368);
		core::ptr::copy((v35 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
		v38 = i36ade677e565b9f2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v4, v18);
		if ((v38 != 4294967295u32)) {
			(v41, v42, v43) = (v38, v10, v17);
			'l3: loop {
				v52 = 1u32;
				'l5: loop {
					'b10: {
						v53 = if415171596defcf9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v4, a0, a1, v41);
						v54 = (cx.fp as u64).wrapping_add(37632);
						ibf258b9b68f78b71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v4, a0, v53);
						v56 = (cx.fp as u64).wrapping_add(49664);
						core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
						v58 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v4, v54, v41, v52);
						v62 = (((a2.wrapping_add((((v52 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
						v63 = (v58 == v62);
						v64 = bic_r(v4, v42);
						v65 = any(&v64);
						if v65 {
							v69 = v52.wrapping_add(1u32);
							if v65 {
								'b15: {
									v72 = (v69 < 4u32);
									if v72 {
										v75 = if any(&v64) { v63 } else { v72 };
										v78 = v75;
										break 'b15;
									} else {
										v78 = v72;
										break 'b15;
									}
								}
								if v78 {
									v52 = v69;
									continue 'l5;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b16: {
						if ((!v63)) {
							(v84, v85) = (v42, v43);
							break 'b16;
						} else {
							if v65 {
								v89 = if415171596defcf9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v41);
								ibf258b9b68f78b71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v89);
								core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
								v92 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v54, v41, 4u32);
								(((a3 as u64)) as *mut u32).write_unaligned(((v92 as u32)));
								v95 = a3.wrapping_add(4u64);
								v96 = if415171596defcf9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v41);
								ibf258b9b68f78b71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v96);
								core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
								v99 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v54, v41, 5u32);
								(((v95 as u64)) as *mut u32).write_unaligned(((v99 as u32)));
								v102 = a3.wrapping_add(8u64);
								v103 = if415171596defcf9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, a1, v41);
								ibf258b9b68f78b71(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, a0, v103);
								core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 80);
								v106 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v64, v54, v41, 6u32);
								(((v102 as u64)) as *mut u32).write_unaligned(((v106 as u32)));
								v109 = if any(&v64) { true } else { v43 };
								v110 = orr_r(v42, v64);
								(v84, v85) = (v110, v109);
								break 'b16;
							} else {
								(v84, v85) = (v42, v43);
								break 'b16;
							}
						}
					}
					v86 = bic_r(v4, v84);
					v87 = any(&v86);
					if v87 {
						v113 = i36ade677e565b9f2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v86, v18);
						if v87 {
							if ((v113 != 4294967295u32)) {
								(v41, v42, v43) = (v113, v84, v85);
								continue 'l3;
							} else {
								(v45, v46) = (v84, v85);
								break 'b4;
							}
						} else {
							(v45, v46) = (v84, v85);
							break 'b4;
						}
					} else {
						(v45, v46) = (v84, v85);
						break 'b4;
					}
				}
			}
		} else {
			(v45, v46) = (v10, v17);
			break 'b4;
		}
	}
	v47 = bic_r(v4, v45);
	return (if any(&v47) { false } else { v46 });
}

