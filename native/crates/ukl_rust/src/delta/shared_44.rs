//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_semi_scan_inner`, called.
pub(super) unsafe fn ia7fddcf1d9fb0e52(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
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
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v161: u32;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v201: u32;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v197: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: u64;
	let mut v224: bool;
	let mut v233: u64;
	let mut v234: bool;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v269: u64;
	let mut v270: u32;
	let mut v277: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v332: u64;
	let mut v333: R<4>;
	let mut v334: u64;
	let mut v295: u32;
	let mut v301: u64;
	let mut v306: R<2>;
	let mut v308: u32;
	let mut v314: u64;
	let mut v319: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v321: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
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
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = splat(if ((v144 < v136)) { u32::MAX } else { 0 });
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b25: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v168 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v161.wrapping_mul(v144).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v171 = splat(if ((v168.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										if v178 {
											v189 = bsl_r(v174, add_r(v145, splat(((v168 & 268435455u32)) as u32)), v145);
											(v181, v182, v183) = (v189, v146, v147);
											break 'b25;
										} else {
											v193 = bsl_r(v174, add_r(v146, splat(((v168 & 268435455u32)) as u32)), v146);
											v195 = bsl_r(v174, add_r(v147, splat(1u32 as u32)), v147);
											(v181, v182, v183) = (v145, v193, v195);
											break 'b25;
										}
									} else {
										(v181, v182, v183) = (v145, v146, v147);
										break 'b25;
									}
								}
								v184 = bic_r(v156, v124);
								v185 = any(&v184);
								if v185 {
									v197 = v144.wrapping_add(1u32);
									(v143, v144, v145, v146, v147) = (v184, v197, v181, v182, v183);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v182, v181, v183);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b30: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b30;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b30;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v139);
						v223 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v224 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v223);
						if ((!v224)) {
							return ;
						} else {
							if v126 {
								v233 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v151))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v234 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v233);
								if ((!v234)) {
									return ;
								} else {
									if v126 {
										v241 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v242 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										ibd8bfb9d12f897a3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v242, v136, v140, 3u32);
										v245 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v246 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v245);
										v247 = (((v213 as u64)) as *const u32).read_unaligned();
										v248 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v247);
										v250 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v251 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v250);
										(v254, v255, v256, v257) = (v125, 0u32, splat(v217 as u32), splat(v212 as u32));
										'l39: loop {
											'b44: {
												v258 = any(&v254);
												if v258 {
													v264 = splat(if ((v255 < v136)) { u32::MAX } else { 0 });
													v265 = and_r(v254, v264);
													v266 = any(&v265);
													if v266 {
														'b51: {
															v269 = v134.wrapping_add(324u64);
															v270 = (((v269 as u64)) as *const u32).read_unaligned();
															v277 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v270.wrapping_mul(v255).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v280 = splat(if ((v277.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
															v281 = and_r(v265, v280);
															v282 = bic_r(v265, v281);
															v283 = bic_r(v282, v124);
															v284 = any(&v283);
															if v284 {
																v287 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v283, v131, v134, v255, v140);
																if v287 {
																	v295 = (((v269 as u64)) as *const u32).read_unaligned();
																	v301 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v295.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v301 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v256))[last(&v283)] as u32));
																	v306 = bsl_r(v283, add_r(v256, splat(((v277 & 268435455u32)) as u32)), v256);
																	(v290, v291) = (v306, v257);
																	break 'b51;
																} else {
																	v308 = (((v269 as u64)) as *const u32).read_unaligned();
																	v314 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v308.wrapping_mul(v255).wrapping_add(3u32))) as u64)));
																	(((v314 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v257))[last(&v283)] as u32));
																	v319 = bsl_r(v283, add_r(v257, splat(((v277 & 268435455u32)) as u32)), v257);
																	(v290, v291) = (v256, v319);
																	break 'b51;
																}
															} else {
																(v290, v291) = (v256, v257);
																break 'b51;
															}
														}
														v292 = bic_r(v265, v124);
														v293 = any(&v292);
														if v293 {
															v321 = v255.wrapping_add(1u32);
															(v254, v255, v256, v257) = (v292, v321, v290, v291);
															continue 'l39;
														} else {
															(v260, v261) = (v291, v290);
															break 'b44;
														}
													} else {
														(v260, v261) = (v257, v256);
														break 'b44;
													}
												} else {
													(v260, v261) = (v257, v256);
													break 'b44;
												}
											}
											if v126 {
												(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v260)[last(&v125)] as u32));
												(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v125)] as u32));
												(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v332 = v251.wrapping_add(336u64);
												v333 = cat_w(v152, R([vdupq_n_u32(0); 2]));
												v334 = (((v332 as u64)) as *const u64).read_unaligned();
												(((v332 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v334 as u64), v333))[last(&v125)] as u64));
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

/// `po_waits_on`, called.
pub(super) unsafe fn ia84fb52a15c3b07f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: bool, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v28: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v134: u32;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	(v20, v21, v22, v23) = (v4, 0u32, v13, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = lda_u32(add64(a1, splat64(52u64 as u64)), v20);
				v34 = clt_r(splat(v21 as u32), v32);
				v35 = and_r(v20, v34);
				v36 = any(&v35);
				if v36 {
					'b9: {
						v39 = ceq_r(splat(v21 as u32), a2);
						v40 = v39;
						v41 = bic_r(v35, v40);
						if a4 {
							v44 = (v21 as u64);
							v48 = bsl_r(v41, eq64(and_r(shr64(a3, (v44 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v51 = v48;
							break 'b9;
						} else {
							v51 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v52 = orr_r(v39, v51);
						v53 = v52;
						v54 = bic_r(v35, v53);
						v55 = any(&v54);
						if v55 {
							v57 = i597bb819f9935ba5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v54, a0, a1, splat(v21 as u32));
							v59 = bsl_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 2])), v52);
							v62 = v59;
							break 'b12;
						} else {
							v62 = v52;
							break 'b12;
						}
					}
					'b17: {
						v63 = v62;
						v64 = and_r(v35, v63);
						v65 = bic_r(v35, v64);
						v66 = bic_r(v65, v22);
						v67 = any(&v66);
						if v67 {
							'b18: {
								v69 = a5;
								v70 = and_r(v66, v69);
								v71 = any(&v70);
								if v71 {
									v80 = lda_u32(add64(a0, splat64(180u64 as u64)), v70);
									v81 = i328b9f4eb8e9a50a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v70, a0, a1, splat(v21 as u32));
									v82 = iea3dc74fa5441a43(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v70, a0, v80, v81, splat(5u32 as u32));
									v84 = eq64(v82, a6);
									v85 = and_r(v70, v84);
									v86 = bsl_r(v85, splat(if true { u32::MAX } else { 0 }), v23);
									v87 = orr_r(v22, v85);
									v88 = bic_r(v70, v64);
									v89 = bic_r(v88, v87);
									v90 = orr_r(v64, v89);
									(v93, v94, v95) = (v90, v87, v86);
									break 'b18;
								} else {
									(v93, v94, v95) = (v64, v22, v23);
									break 'b18;
								}
							}
							v96 = bic_r(v66, v93);
							v97 = bic_r(v96, v94);
							v98 = any(&v97);
							if v98 {
								v100 = i3167a7dee36343a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v97, a0, a1, splat(v21 as u32));
								(v103, v104, v105, v106) = (v97, 0u32, v95, v94);
								'l23: loop {
									v107 = any(&v103);
									if v107 {
										v110 = clt_r(splat(v104 as u32), v100);
										v111 = and_r(v103, v110);
										v112 = any(&v111);
										if v112 {
											v115 = fla((cx.fp as u64).wrapping_add(11008), 8);
											v116 = i75b7bd244b898dd4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v111, a0, a1, splat(v21 as u32), v104, v115);
											v117 = ceq_r(v116, splat(1u32 as u32));
											v118 = v117;
											v119 = and_r(v111, v118);
											v120 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
											v123 = and_r(v117, eq64(v120, a6));
											v124 = and_r(v111, v123);
											v125 = bsl_r(v124, splat(if true { u32::MAX } else { 0 }), v105);
											v126 = orr_r(v106, v124);
											v127 = bic_r(v111, v126);
											v128 = any(&v127);
											if v128 {
												v131 = v104.wrapping_add(1u32);
												(v103, v104, v105, v106) = (v127, v131, v125, v126);
												continue 'l23;
											} else {
												(v74, v75) = (v126, v125);
												break 'b17;
											}
										} else {
											(v74, v75) = (v106, v105);
											break 'b17;
										}
									} else {
										(v74, v75) = (v106, v105);
										break 'b17;
									}
								}
							} else {
								(v74, v75) = (v94, v95);
								break 'b17;
							}
						} else {
							(v74, v75) = (v22, v23);
							break 'b17;
						}
					}
					v76 = bic_r(v35, v74);
					v77 = any(&v76);
					if v77 {
						v134 = v21.wrapping_add(1u32);
						(v20, v21, v22, v23) = (v76, v134, v74, v75);
						continue 'l1;
					} else {
						(v26, v27) = (v74, v75);
						break 'b6;
					}
				} else {
					(v26, v27) = (v22, v23);
					break 'b6;
				}
			} else {
				(v26, v27) = (v22, v23);
				break 'b6;
			}
		}
		v28 = bic_r(v4, v26);
		return bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v27);
	}
}

/// `sk_label_grow`, called.
pub(super) unsafe fn ia885de0726a294c7(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v48: u64;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v73: bool;
	let mut v91: u32;
	let mut v75: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v100: bool;
	let mut v106: u32;
	let mut v114: u32;
	let mut v83: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v126: u32;
	let mut v130: i64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v141: u32;
	let mut v146: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v164: u64;
	let mut v151: bool;
	let mut v168: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						v47 = 0u32;
						'l9: loop {
							'b18: {
								v48 = a0.wrapping_add(18768u64);
								v51 = v48.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
								v55 = (((v51.wrapping_add((((v47 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
								v56 = (v55 as u64);
								v57 = a0.wrapping_add(51536u64);
								v58 = 4u32.wrapping_mul(v37);
								v60 = v58.wrapping_add(2u32.wrapping_mul(v47));
								v63 = v57.wrapping_add((((v60 as u64)).wrapping_mul(4u64)));
								(((v63 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
								v69 = v57.wrapping_add((((v60.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v69 as u64)) as *mut u32).write_unaligned(((v56.wrapping_shr(32u64 as u32) as u32)));
								v73 = any(&v4);
								if v73 {
									v75 = v47.wrapping_add(1u32);
									if v73 {
										if ((v75 < 2u32)) {
											v47 = v75;
											continue 'l9;
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								} else {
									break 'b18;
								}
							}
							if v73 {
								v83 = v37.wrapping_add(1u32);
								if v73 {
									if ((v83 < v23)) {
										v37 = v83;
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
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v39 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v39 as u64)));
				if ((0u32 < v39)) {
					v91 = 0u32;
					'l14: loop {
						v92 = a0.wrapping_add(18768u64);
						v95 = v92.wrapping_add((((v91 as u64)).wrapping_mul(16u64)));
						(((v95.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v95.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v100 = any(&v4);
						if v100 {
							v106 = v91.wrapping_add(1u32);
							if v100 {
								if ((v106 < v39)) {
									v91 = v106;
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
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v114 = 0u32;
				'l29: loop {
					'b38: {
						v115 = a0.wrapping_add(51536u64);
						v116 = 4u32.wrapping_mul(v114);
						v120 = (((v115.wrapping_add((((v116 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v121 = (v120 as u64);
						v126 = (((v115.wrapping_add((((v116.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v130 = (((v121 | (((v126 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v135 = (((v115.wrapping_add((((v116.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 as u64);
						v141 = (((v115.wrapping_add((((v116.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v146 = (((((v136 | (((v141 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v130 == (-1i64 as i64))) {
							break 'b38;
						} else {
							v154 = i1df203ae2c2f6d8a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, v130);
							v155 = a0.wrapping_add(18768u64);
							v158 = v155.wrapping_add((((v154 as u64)).wrapping_mul(16u64)));
							(((v158.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v130);
							v161 = v158.wrapping_add(8u64);
							(((v161 as u64)) as *mut i64).write_unaligned(((v146 as i64)));
							v164 = (((v24 as u64)) as *const u64).read_unaligned();
							(((v24 as u64)) as *mut u64).write_unaligned(v164.wrapping_add(1u64));
							break 'b38;
						}
					}
					v151 = any(&v4);
					if v151 {
						v168 = v114.wrapping_add(1u32);
						if v151 {
							if ((v168 < v23)) {
								v114 = v168;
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
}

/// `room_of_room_of_items_inner`, called.
pub(super) unsafe fn ia90edd9d3838e548(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
				v61 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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

/// `merge_stats_items_n`, called.
pub(super) unsafe fn ia9223f81d21cca26(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v60: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14336);
		i75ef08ba90d77e6a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(55296);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 216);
		v16 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = (cx.fp as u64).wrapping_add(21248);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(23296);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v20, v16);
		v23 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v26 = (((v18 as u64)) as *const u32).read_unaligned();
		v27 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v17 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v36 = (cx.fp as u64).wrapping_add(25600);
			i6a04ac345c0da672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v9, v27);
			v38 = (cx.fp as u64).wrapping_add(60416);
			core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 288);
			v40 = (cx.fp as u64).wrapping_add(35328);
			core::ptr::copy((v36 as u64) as *const u8, (v40 as u64) as *mut u8, 288);
			v42 = (cx.fp as u64).wrapping_add(35340);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (cx.fp as u64).wrapping_add(35352);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = v43.wrapping_mul(v45);
			v47 = (cx.fp as u64).wrapping_add(35344);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			v49 = (cx.fp as u64).wrapping_add(35356);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v48.wrapping_mul(v50));
			v53 = (cx.fp as u64).wrapping_add(35348);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = (cx.fp as u64).wrapping_add(35360);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v58 = v52.wrapping_add(v54.wrapping_mul(v56));
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `probe_bound`, called.
#[inline(never)]
pub(super) unsafe fn ia9531932d9dd22c5(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v203: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v205: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v206: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v311: bool;
	let mut v250: R<2>;
	let mut v258: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v349: R<2>;
	let mut v362: bool;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: u32;
	let mut v424: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v385: bool;
	let mut v425: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v427: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: u32;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v455: R<2>;
	let mut v518: R<4>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v470: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<4>;
	let mut v479: u64;
	let mut v484: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v541: R<4>;
	let mut v542: R<4>;
	let mut v543: R<4>;
	let mut v544: u64;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v566: R<2>;
	let mut v567: u32;
	let mut v568: R<2>;
	let mut v487: u32;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v552: R<4>;
	let mut v556: R<4>;
	let mut v569: bool;
	let mut v560: R<4>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v579: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v571: R<2>;
	let mut v499: u32;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: u32;
	let mut v602: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v603: bool;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v605: R<2>;
	let mut v620: R<4>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v627: R<4>;
	let mut v629: u64;
	let mut v634: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v637: u32;
	let mut v644: R<2>;
	let mut v645: u32;
	let mut v646: R<4>;
	let mut v642: R<2>;
	let mut v647: bool;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v649: R<4>;
	let mut v670: u32;
	let mut v661: R<4>;
	let mut v663: R<4>;
	let mut v664: R<4>;
	let mut v650: R<4>;
	let mut v652: R<2>;
	let mut v667: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v38 = false;
		v43 = 0u64;
		v44 = (l64(a0)[first(&v11) & 7] as u64);
		v46 = eq64(a0, splat64(v44 as u64));
		v47 = bic_r(v11, v46);
		v48 = any(&v47);
		if v48 {
			v51 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v11, v51, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v69 = any(&v57);
				if v69 {
					v72 = cne_r(v58, splat(4294967295u32 as u32));
					v73 = and_r(v57, v72);
					v74 = any(&v73);
					if v74 {
						'b11: {
							v77 = fla((cx.fp as u64).wrapping_add(768), 80);
							v78 = fla((cx.fp as u64).wrapping_add(3328), 80);
							v79 = (l64(a0)[first(&v73) & 7] as u64);
							v81 = eq64(a0, splat64(v79 as u64));
							v82 = bic_r(v73, v81);
							v83 = any(&v82);
							if v83 {
								i1ffe82143349197e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, a0, v58);
								v87 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v73, 80);
								break 'b11;
							} else {
								i1dc32ed0aa14eea3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, v79, v58);
								v91 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v73, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v73, 80);
						v96 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v100 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v110 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v112 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v113 = bsl_w(v73, v96, v59);
						v114 = bsl_w(v73, v98, v60);
						v115 = bsl_w(v73, v100, v61);
						v116 = bsl_r(v73, v102, v62);
						v117 = bsl_r(v73, v104, v63);
						v118 = bsl_r(v73, v106, v64);
						v119 = bsl_r(v73, v108, v65);
						v120 = bsl_r(v73, v110, v66);
						v121 = bsl_r(v73, v112, v67);
						v122 = sub_r(v118, v117);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(768), iota(0), 80), &v73, 80);
						v126 = ceq_r(v122, splat(0u32 as u32));
						v127 = and_r(v73, v126);
						v128 = bic_r(v73, v127);
						v129 = any(&v128);
						if v129 {
							'b18: {
								v131 = v121;
								v132 = and_r(v128, v131);
								v133 = any(&v132);
								if v133 {
									'b19: {
										v136 = add64(a0, splat64(304u64 as u64));
										v137 = lda_u32(v136, v132);
										v139 = cne_r(v137, splat(0u32 as u32));
										v140 = and_r(v132, v139);
										v141 = bic_r(v132, v139);
										v142 = any(&v140);
										if v142 {
											v151 = lda_u64(add64(a0, splat64(280u64 as u64)), v140);
											v159 = lda_u64(add64(v113, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v151, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v140);
											v162 = v159;
											break 'b19;
										} else {
											v162 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v163 = bsl_w(v141, splat64(0u64 as u64), v162);
									v165 = eq64(v163, splat64(0u64 as u64));
									v166 = and_r(v132, v165);
									v168 = bsl_r(v166, add_r(v68, v122), v68);
									v169 = orr_r(v127, v166);
									v170 = bic_r(v132, v169);
									v171 = any(&v170);
									if v171 {
										v174 = lda_u32(add64(v113, splat64(632u64 as u64)), v170);
										v176 = v163;
										v183 = mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v174, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v184 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v170, a0, 0u32);
										v197 = lda_u32(add64(v113, add64(v163, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v184, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v174)), R([vdupq_n_u32(0); 2])))), v170);
										(v200, v201, v202) = (v170, v197, v168);
										'l26: loop {
											'b34: {
												v203 = any(&v200);
												if v203 {
													v209 = cne_r(v201, splat(0u32 as u32));
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														'b43: {
															v215 = sub_r(add_r(v117, v201), splat(1u32 as u32));
															v216 = lda_u32(v136, v210);
															v217 = ic1c8860fed2b67da(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v210, a0, v77, v215, v216);
															v218 = ceq_r(v217, splat((0i64 as i32) as u32));
															v219 = v218;
															v220 = and_r(v210, v219);
															v221 = any(&v220);
															if v221 {
																'b45: {
																	v224 = fla((cx.fp as u64).wrapping_add(9472), 80);
																	cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(768), &v220, 80);
																	v226 = add64(a0, splat64(352u64 as u64));
																	v227 = lda_u32(v226, v220);
																	v228 = cne_r(v227, splat(4294967295u32 as u32));
																	v229 = v228;
																	v230 = and_r(v220, v229);
																	v231 = any(&v230);
																	if v231 {
																		v240 = lda_u32(v226, v230);
																		v241 = i9436e2294987fa3c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v230, v224, v215, v240);
																		v243 = lda_u64(add64(a0, splat64(360u64 as u64)), v230);
																		v245 = bsl_r(v230, ge64s(v241, v243), v228);
																		v248 = v245;
																		break 'b45;
																	} else {
																		v248 = v228;
																		break 'b45;
																	}
																}
																v250 = bsl_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])), v218);
																v234 = v250;
																break 'b43;
															} else {
																v234 = v218;
																break 'b43;
															}
														}
														v235 = v234;
														v236 = and_r(v210, v235);
														v238 = bsl_r(v236, add_r(v202, splat(1u32 as u32)), v202);
														if v211 {
															v258 = lda_u32(add64(v113, add64(v183, cat_w(mul_r(splat(4u32 as u32), sub_r(v201, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v210);
															(v200, v201, v202) = (v210, v258, v238);
															continue 'l26;
														} else {
															v205 = v238;
															break 'b34;
														}
													} else {
														v205 = v202;
														break 'b34;
													}
												} else {
													v205 = v202;
													break 'b34;
												}
											}
											v206 = orr_r(v169, v170);
											(v145, v146) = (v206, v205);
											break 'b18;
										}
									} else {
										(v145, v146) = (v169, v168);
										break 'b18;
									}
								} else {
									(v145, v146) = (v127, v68);
									break 'b18;
								}
							}
							v147 = bic_r(v128, v145);
							v148 = any(&v147);
							if v148 {
								'b27: {
									v261 = add64(a0, splat64(304u64 as u64));
									v262 = lda_u32(v261, v147);
									v263 = cne_r(v262, splat(0u32 as u32));
									v264 = v263;
									v265 = and_r(v147, v264);
									v266 = any(&v265);
									if v266 {
										v269 = i42bd8fe0d0662766(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v265, a0, v58);
										v271 = bsl_r(v265, ceq_r(v269, R([vdupq_n_u32(0); 2])), v263);
										v274 = v271;
										break 'b27;
									} else {
										v274 = v263;
										break 'b27;
									}
								}
								v275 = v274;
								v276 = and_r(v147, v275);
								v277 = orr_r(v145, v276);
								v278 = bic_r(v147, v277);
								v279 = any(&v278);
								if v279 {
									v281 = i26052ec30a031539(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v278, a0, v77);
									v282 = v281;
									v283 = and_r(v278, v282);
									v284 = add64(a0, splat64(332u64 as u64));
									v285 = lda_u32(v284, v283);
									v286 = add64(a0, splat64(328u64 as u64));
									v287 = lda_u32(v286, v283);
									v290 = bsl_r(v283, add_r(v146, sub_r(v285, v287)), v146);
									v291 = orr_r(v277, v283);
									v292 = bic_r(v278, v291);
									v293 = any(&v292);
									if v293 {
										v296 = lda_u32(v261, v292);
										v298 = ceq_r(v296, splat(0u32 as u32));
										v299 = and_r(v292, v298);
										v301 = bsl_r(v299, add_r(v290, v122), v290);
										v302 = orr_r(v291, v299);
										v303 = bic_r(v292, v302);
										v304 = any(&v303);
										if v304 {
											(v309, v310) = (v303, splat(0u32 as u32));
											'l44: loop {
												'b52: {
													v311 = any(&v309);
													if v311 {
														'b53: {
															v319 = lda_u32(v261, v309);
															v320 = clt_r(v310, v319);
															v322 = and_r(v320, clt_r(v310, v120));
															v323 = v322;
															v324 = and_r(v309, v323);
															v325 = any(&v324);
															if v325 {
																v330 = lda_u8(add64(v114, cat_w(v310, R([vdupq_n_u32(0); 2]))), v324);
																v331 = v330;
																v333 = lda_u64(add64(a0, splat64(280u64 as u64)), v324);
																v340 = bsl_r(v324, ceq_r(v331, and_r((lo::<2, 4>(shrv64(v333, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v310), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v322);
																v343 = v340;
																break 'b53;
															} else {
																v343 = v322;
																break 'b53;
															}
														}
														v344 = v343;
														v345 = and_r(v309, v344);
														v346 = any(&v345);
														if v346 {
															v349 = bsl_r(v345, add_r(v310, splat(1u32 as u32)), v310);
															(v309, v310) = (v345, v349);
															continue 'l44;
														} else {
															break 'b52;
														}
													} else {
														break 'b52;
													}
												}
												'b59: {
													v313 = lda_u32(v261, v303);
													v315 = ceq_r(v310, v313);
													v316 = and_r(v303, v315);
													v317 = any(&v316);
													if v317 {
														(v359, v360, v361) = (v316, v117, v118);
														'l58: loop {
															'b66: {
																v362 = any(&v359);
																if v362 {
																	v365 = clt_r(v360, v361);
																	v366 = and_r(v359, v365);
																	v367 = any(&v366);
																	if v367 {
																		v371 = R(core::array::from_fn(|r| vshlq_u32(add_r(v360, v361).0[r], vdupq_n_s32(-1))));
																		v372 = ic1c8860fed2b67da(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v366, a0, v77, v371, v310);
																		v374 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v372.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v375 = and_r(v366, v374);
																		v376 = bic_r(v366, v374);
																		v378 = bsl_r(v375, add_r(v371, splat(1u32 as u32)), v360);
																		v379 = bsl_r(v376, v371, v361);
																		(v359, v360, v361) = (v366, v378, v379);
																		continue 'l58;
																	} else {
																		(v382, v383, v384) = (v316, v360, v118);
																		break 'b66;
																	}
																} else {
																	(v382, v383, v384) = (v316, v360, v118);
																	break 'b66;
																}
															}
															'l66: loop {
																'b74: {
																	v385 = any(&v382);
																	if v385 {
																		v393 = clt_r(v383, v384);
																		v394 = and_r(v382, v393);
																		v395 = any(&v394);
																		if v395 {
																			v399 = R(core::array::from_fn(|r| vshlq_u32(add_r(v383, v384).0[r], vdupq_n_s32(-1))));
																			v400 = ic1c8860fed2b67da(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v394, a0, v77, v399, v310);
																			v402 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v400.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v403 = and_r(v394, v402);
																			v404 = bic_r(v394, v402);
																			v406 = bsl_r(v403, add_r(v399, splat(1u32 as u32)), v383);
																			v407 = bsl_r(v404, v399, v384);
																			(v382, v383, v384) = (v394, v406, v407);
																			continue 'l66;
																		} else {
																			break 'b74;
																		}
																	} else {
																		break 'b74;
																	}
																}
																v389 = bsl_r(v316, add_r(v301, sub_r(v383, v360)), v301);
																v390 = orr_r(v302, v316);
																(v354, v355) = (v390, v389);
																break 'b59;
															}
														}
													} else {
														(v354, v355) = (v302, v301);
														break 'b59;
													}
												}
												v356 = bic_r(v303, v354);
												v357 = any(&v356);
												if v357 {
													v410 = fla((cx.fp as u64).wrapping_add(9216), 80);
													cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v356, 80);
													v412 = fla((cx.fp as u64).wrapping_add(9280), 80);
													v413 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v414 = v413;
													v415 = bic_r(v356, v414);
													v416 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v418 = lda_u32(add64(v416, splat64(36u64 as u64)), v415);
													v419 = bsl_r(v415, v418, splat(0u32 as u32));
													(v422, v423, v424) = (v356, 0u32, splat(4294967295u32 as u32));
													'l67: loop {
														'b77: {
															v425 = any(&v422);
															if v425 {
																v429 = clt_r(splat(v423 as u32), v419);
																v432 = and_r(v429, ceq_r(v424, splat(4294967295u32 as u32)));
																v433 = and_r(v422, v432);
																v434 = any(&v433);
																if v434 {
																	v437 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v433, v77, v423);
																	v439 = lda_u32(add64(v437, splat64(4u64 as u64)), v433);
																	v440 = ceq_r(v439, splat(2u32 as u32));
																	v441 = v440;
																	v442 = and_r(v433, v441);
																	v444 = lda_u32(add64(v437, splat64(0u64 as u64)), v442);
																	v445 = lda_u32(v261, v442);
																	v447 = and_r(v440, cge_r(v444, v445));
																	(v450, v451, v452) = (v433, 0u32, v447);
																	'l78: loop {
																		'b87: {
																			v453 = any(&v450);
																			if v453 {
																				v462 = lda_u32(v261, v450);
																				v465 = and_r(clt_r(splat(v451 as u32), v462), v452);
																				v466 = and_r(v450, v465);
																				v467 = any(&v466);
																				if v467 {
																					v470 = add64(v437, splat64(8u64 as u64));
																					v474 = lda_u16(add64(v470, splat64(((2u32.wrapping_mul(v451) as u64)) as u64)), v466);
																					v475 = v474;
																					v477 = lda_u64(add64(a0, splat64(280u64 as u64)), v466);
																					v479 = (4u32.wrapping_mul(v451) as u64);
																					v484 = bsl_r(v466, ceq_r(v475, and_r((lo::<2, 4>(shr64(v477, (v479 as u32) % 64))), splat(15u32 as u32))), v452);
																					if v467 {
																						v487 = v451.wrapping_add(1u32);
																						(v450, v451, v452) = (v466, v487, v484);
																						continue 'l78;
																					} else {
																						v455 = v484;
																						break 'b87;
																					}
																				} else {
																					v455 = v452;
																					break 'b87;
																				}
																			} else {
																				v455 = v452;
																				break 'b87;
																			}
																		}
																		'b98: {
																			v457 = ceq_r(v455, R([vdupq_n_u32(0); 2]));
																			v458 = and_r(v433, v457);
																			v459 = bic_r(v433, v458);
																			v460 = any(&v459);
																			if v460 {
																				i7caa7f12b03fa8ab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v459, a0, v437);
																				v491 = lda_u32(v284, v459);
																				v492 = lda_u32(v286, v459);
																				v494 = bsl_r(v459, sub_r(v491, v492), v424);
																				v497 = v494;
																				break 'b98;
																			} else {
																				v497 = v424;
																				break 'b98;
																			}
																		}
																		if v434 {
																			v499 = v423.wrapping_add(1u32);
																			(v422, v423, v424) = (v433, v499, v497);
																			continue 'l67;
																		} else {
																			v427 = v497;
																			break 'b77;
																		}
																	}
																} else {
																	v427 = v424;
																	break 'b77;
																}
															} else {
																v427 = v424;
																break 'b77;
															}
														}
														if v357 {
															'b90: {
																v502 = ceq_r(v427, splat(4294967295u32 as u32));
																v503 = v502;
																v504 = and_r(v356, v503);
																v505 = lda_u32(v261, v504);
																v507 = and_r(v502, ceq_r(v505, splat(1u32 as u32)));
																v509 = and_r(v507, ne64(v115, splat64(0u64 as u64)));
																v512 = and_r(v509, cne_r(v116, splat(2u32 as u32)));
																v513 = and_r(v356, v512);
																v514 = any(&v513);
																if v514 {
																	v518 = lda_u64(add64(a0, splat64(280u64 as u64)), v513);
																	v522 = id0b7c3071b283b24(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v513, v115, and_r((lo::<2, 4>(shr64(v518, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v524 = v522;
																	v526 = ne64(v524, splat64(0u64 as u64));
																	v527 = and_r(v513, v526);
																	v528 = any(&v527);
																	if v528 {
																		'b99: {
																			v541 = fla((cx.fp as u64).wrapping_add(7168), 8);
																			v542 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, a0, 0u32);
																			v543 = fla((cx.fp as u64).wrapping_add(7424), 8);
																			v544 = (l64(v524)[first(&v527) & 7] as u64);
																			v546 = eq64(v524, splat64(v544 as u64));
																			v547 = bic_r(v527, v546);
																			v548 = any(&v547);
																			if v548 {
																				i9068ca621a4b61de(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, v524, v542);
																				v552 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v527, 8);
																				break 'b99;
																			} else {
																				iea66201b4a70aec3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, v544, v542);
																				v556 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v527, 8);
																				break 'b99;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v527, 8);
																		v560 = fla((cx.fp as u64).wrapping_add(7172), 8);
																		v561 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																		v562 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																		v564 = bsl_r(v527, sub_r(v561, v562), v427);
																		v531 = v564;
																		break 'b90;
																	} else {
																		v531 = v427;
																		break 'b90;
																	}
																} else {
																	v531 = v427;
																	break 'b90;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v356, 80);
															v533 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v534 = v533;
															v535 = bic_r(v356, v534);
															v536 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
															v538 = lda_u32(add64(v536, splat64(36u64 as u64)), v535);
															v539 = bsl_r(v535, v538, splat(0u32 as u32));
															(v566, v567, v568) = (v356, 0u32, v531);
															'l97: loop {
																'b106: {
																	v569 = any(&v566);
																	if v569 {
																		v579 = clt_r(splat(v567 as u32), v539);
																		v582 = and_r(v579, ceq_r(v568, splat(4294967295u32 as u32)));
																		v583 = and_r(v566, v582);
																		v584 = any(&v583);
																		if v584 {
																			v587 = i4ad48a693a569d99(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v583, v77, v567);
																			v589 = lda_u32(add64(v587, splat64(4u64 as u64)), v583);
																			v590 = ceq_r(v589, splat(0u32 as u32));
																			v591 = v590;
																			v592 = and_r(v583, v591);
																			v594 = lda_u32(add64(v587, splat64(0u64 as u64)), v592);
																			v595 = lda_u32(v261, v592);
																			v597 = and_r(v590, ceq_r(v594, v595));
																			(v600, v601, v602) = (v583, 0u32, v597);
																			'l107: loop {
																				'b112: {
																					v603 = any(&v600);
																					if v603 {
																						v612 = lda_u32(v261, v600);
																						v615 = and_r(clt_r(splat(v601 as u32), v612), v602);
																						v616 = and_r(v600, v615);
																						v617 = any(&v616);
																						if v617 {
																							v620 = add64(v587, splat64(8u64 as u64));
																							v624 = lda_u16(add64(v620, splat64(((2u32.wrapping_mul(v601) as u64)) as u64)), v616);
																							v625 = v624;
																							v627 = lda_u64(add64(a0, splat64(280u64 as u64)), v616);
																							v629 = (4u32.wrapping_mul(v601) as u64);
																							v634 = bsl_r(v616, ceq_r(v625, and_r((lo::<2, 4>(shr64(v627, (v629 as u32) % 64))), splat(15u32 as u32))), v602);
																							if v617 {
																								v637 = v601.wrapping_add(1u32);
																								(v600, v601, v602) = (v616, v637, v634);
																								continue 'l107;
																							} else {
																								v605 = v634;
																								break 'b112;
																							}
																						} else {
																							v605 = v602;
																							break 'b112;
																						}
																					} else {
																						v605 = v602;
																						break 'b112;
																					}
																				}
																				'b118: {
																					v607 = ceq_r(v605, R([vdupq_n_u32(0); 2]));
																					v608 = and_r(v583, v607);
																					v609 = bic_r(v583, v608);
																					v610 = any(&v609);
																					if v610 {
																						(v644, v645, v646) = (v609, 0u32, splat64(2611923443488327891u64 as u64));
																						'l117: loop {
																							'b125: {
																								v647 = any(&v644);
																								if v647 {
																									v654 = lda_u32(v261, v644);
																									v656 = clt_r(splat(v645 as u32), v654);
																									v657 = and_r(v644, v656);
																									v658 = any(&v657);
																									if v658 {
																										v661 = i766b640bccf12b22(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v657, a0, v645);
																										v663 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v657, v113, 0u32, v646, v661);
																										v664 = bsl_w(v657, v663, v646);
																										if v658 {
																											v667 = v645.wrapping_add(1u32);
																											(v644, v645, v646) = (v657, v667, v664);
																											continue 'l117;
																										} else {
																											v649 = v664;
																											break 'b125;
																										}
																									} else {
																										v649 = v646;
																										break 'b125;
																									}
																								} else {
																									v649 = v646;
																									break 'b125;
																								}
																							}
																							v650 = idb00dafe7dd0e91e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v609, v113, 0u32, v567, v649);
																							v652 = bsl_r(v609, (lo::<2, 4>(v650)), v568);
																							v642 = v652;
																							break 'b118;
																						}
																					} else {
																						v642 = v568;
																						break 'b118;
																					}
																				}
																				if v584 {
																					v670 = v567.wrapping_add(1u32);
																					(v566, v567, v568) = (v583, v670, v642);
																					continue 'l97;
																				} else {
																					v571 = v642;
																					break 'b106;
																				}
																			}
																		} else {
																			v571 = v568;
																			break 'b106;
																		}
																	} else {
																		v571 = v568;
																		break 'b106;
																	}
																}
																v573 = ceq_r(v571, splat(4294967295u32 as u32));
																v574 = bic_r(v356, v573);
																v577 = bsl_r(v356, add_r(v355, bsl_r(v574, v571, v122)), v355);
																(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v577);
																continue 'l3;
															}
														} else {
															(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v355);
															continue 'l3;
														}
													}
												} else {
													(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v355);
													continue 'l3;
												}
											}
										} else {
											(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v301);
											continue 'l3;
										}
									} else {
										(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v290);
										continue 'l3;
									}
								} else {
									(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
									continue 'l3;
								}
							} else {
								(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
								continue 'l3;
							}
						} else {
							(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v68);
							continue 'l3;
						}
					} else {
						v55 = v68;
						break 'b4;
					}
				} else {
					v55 = v68;
					break 'b4;
				}
			}
		} else {
			v53 = i78bdb5896cc7cd8e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v44);
			v55 = v53;
			break 'b4;
		}
	}
	return v55;
}

/// `clif_f16_size`, called.
pub(super) unsafe fn ia98addaefc84e69f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = ieafce36360690268(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `consolidate_sort`'s chunk of every lane.
pub(super) unsafe fn ia99bb7a466b99f2d(cx: Cx) {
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
	i711d8e4f10355b9f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn ia9baab9a11c13eb3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn ia9f94c5342efbb69(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
				v68 = icc3af96d88238ef3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i9a1bf513c064efd8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `fx_rounds_own`, called.
pub(super) unsafe fn iaa0b81d7e871c17c(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = id30f4e7ee48f685f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i04086903577342e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `po_line`, called.
pub(super) unsafe fn iaa1c25d83586eab7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>, a6: u64) {
	let mut v8: R<2>;
	let mut v25: R<2>;
	let mut v32: u32;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v122: R<4>;
	let mut v126: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v178: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v193: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v304: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v305: bool;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v307: R<2>;
	let mut v223: u32;
	let mut v334: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v310: R<4>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v224: bool;
	let mut v344: u32;
	let mut v347: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v352: R<2>;
	let mut v253: R<4>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	'b3: {
		v8 = k;
		v25 = R([vdupq_n_u32(0); 2]);
		v32 = 0u32;
		v43 = lda_u32(add64(a1, splat64(488u64 as u64)), v8);
		v48 = lda_u32(add64(a1, cat_w(add_r(v43, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v8);
		v50 = add_r(splat(336u32 as u32), mul_r(splat(2216u32 as u32), a5));
		v54 = lda_u32(add64(a1, cat_w(add_r(v48, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v58 = lda_u32(add64(a1, cat_w(add_r(v48, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v62 = lda_u32(add64(a1, cat_w(add_r(v48, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v66 = lda_u32(add64(a1, cat_w(add_r(v48, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v8);
		v69 = add64(a2, cat_w(add_r(v50, splat(416u32 as u32)), R([vdupq_n_u32(0); 2])));
		v70 = lda_u32(v69, v8);
		sta_u32(v69, v8, splat(0u32 as u32));
		v72 = ceq_r(v58, splat(0u32 as u32));
		v73 = v72;
		v74 = bic_r(v8, v73);
		v80 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v62)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
		v83 = orr_r(v72, cne_r(v80, splat(0u32 as u32)));
		v84 = and_r(v8, v83);
		v85 = any(&v84);
		if v85 {
			sta_u32(add64(a2, cat_w(add_r(v50, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v84, splat(0u32 as u32));
			v93 = v84;
			break 'b3;
		} else {
			v93 = v25;
			break 'b3;
		}
	}
	v94 = bic_r(v8, v93);
	v95 = any(&v94);
	if v95 {
		'b8: {
			v97 = fla((cx.fp as u64).wrapping_add(10240), 64);
			v98 = fla((cx.fp as u64).wrapping_add(12288), 64);
			v99 = (l64(a0)[first(&v94) & 7] as u64);
			v101 = eq64(a0, splat64(v99 as u64));
			v102 = bic_r(v94, v101);
			v103 = (l64(a1)[first(&v94) & 7] as u64);
			v105 = eq64(a1, splat64(v103 as u64));
			v106 = bic_r(v94, v105);
			v107 = orr_r(v102, v106);
			v108 = (l64(a3)[first(&v94) & 7] as u64);
			v110 = eq64(a3, splat64(v108 as u64));
			v111 = bic_r(v94, v110);
			v112 = orr_r(v107, v111);
			v113 = (l64(a2)[first(&v94) & 7] as u64);
			v115 = eq64(a2, splat64(v113 as u64));
			v116 = bic_r(v94, v115);
			v117 = orr_r(v112, v116);
			v118 = any(&v117);
			if v118 {
				icb451399ec395d5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a0, a1, a3, a2, a5, v48);
				v122 = fla((cx.fp as u64).wrapping_add(33280), 64);
				cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(33280), &v94, 64);
				break 'b8;
			} else {
				ic3ad547143c3e5ac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v99, v103, v108, v113, a5, v48);
				v126 = fla((cx.fp as u64).wrapping_add(33280), 64);
				cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(33280), &v94, 64);
				break 'b8;
			}
		}
		'b11: {
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(12288), &v94, 64);
			v131 = ceq_r(v54, splat(4294967295u32 as u32));
			v132 = bic_r(v94, v131);
			v135 = bsl_w(v132, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v54, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64));
			v139 = lda_u32(add64(a2, cat_w(add_r(v50, splat(420u32 as u32)), R([vdupq_n_u32(0); 2]))), v94);
			v140 = cat_w(v139, R([vdupq_n_u32(0); 2]));
			v142 = eq64(v140, splat64(0u64 as u64));
			v143 = and_r(v94, v142);
			v144 = bsl_w(v143, splat64(1u64 as u64), v140);
			v145 = fla((cx.fp as u64).wrapping_add(14848), 8);
			{ let i = words2(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(14848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v147 = fla((cx.fp as u64).wrapping_add(15104), 8);
			{ let i = words2(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v149 = fla((cx.fp as u64).wrapping_add(15360), 8);
			{ let i = words2(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v151 = fla((cx.fp as u64).wrapping_add(15616), 8);
			{ let i = words2(iota(0)); stj_u64(v94, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v153 = fla((cx.fp as u64).wrapping_add(16128), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16128)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v155 = fla((cx.fp as u64).wrapping_add(16384), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16384)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v157 = fla((cx.fp as u64).wrapping_add(16640), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16640)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v159 = fla((cx.fp as u64).wrapping_add(16896), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(16896)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v161 = fla((cx.fp as u64).wrapping_add(17152), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17152)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v163 = fla((cx.fp as u64).wrapping_add(17408), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17408)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v165 = fla((cx.fp as u64).wrapping_add(17664), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17664)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v167 = fla((cx.fp as u64).wrapping_add(17920), 4);
			{ let i = words2(iota(0)); stj_u32(v94, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(17920)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			if ((a6 != 0u64)) {
				i915b7efe3a85e7cf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a2, v50, a6, a5);
				v178 = splat(4u32 as u32);
				break 'b11;
			} else {
				'b15: {
					v173 = i9d679f00b273cedd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a0, v97, v135, splat(0u32 as u32), v147, v161, a2, false, v155);
					v174 = v173;
					v175 = and_r(v94, v174);
					v176 = any(&v175);
					if v176 {
						v206 = i9d679f00b273cedd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v175, a0, v97, v135, splat(1u32 as u32), v149, v163, a2, false, v157);
						v207 = bsl_r(v175, v206, v173);
						v210 = v207;
						break 'b15;
					} else {
						v210 = v173;
						break 'b15;
					}
				}
				'b23: {
					v211 = ceq_r(v173, R([vdupq_n_u32(0); 2]));
					v214 = orr_r(v211, ceq_r(v210, R([vdupq_n_u32(0); 2])));
					v215 = and_r(v94, v214);
					v216 = bic_r(v94, v214);
					v217 = any(&v215);
					if v217 {
						i8c6fda86600afa18(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v215, a2, v50);
						{ let i = words2(iota(0)); stj_u64(v215, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(15104)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v223 = 3u32;
						break 'b23;
					} else {
						v223 = v32;
						break 'b23;
					}
				}
				v224 = any(&v216);
				if v224 {
					'b33: {
						v226 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(4 * r))));
						v227 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v228 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(4 * r))));
						v229 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v230 = clt_r(v226, v228);
						v231 = ceq_r(v226, v228);
						v235 = orr_r(v230, and_r(v231, lt64(v227, v229)));
						v236 = bic_r(v216, v235);
						v237 = bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32));
						v238 = and_r(v216, v235);
						v239 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
						v240 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
						v241 = bsl_w(v236, v240, v239);
						v242 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17408)) as *const u32).add(4 * r))));
						v243 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17152)) as *const u32).add(4 * r))));
						v244 = bsl_r(v236, v243, v242);
						v246 = bsl_r(v216, bsl_r(v236, splat(1u32 as u32), splat(2u32 as u32)), splat(v223 as u32));
						v247 = ceq_r(v70, splat(2u32 as u32));
						v248 = v247;
						v249 = bic_r(v216, v248);
						v250 = any(&v249);
						if v250 {
							v253 = ld64n((cx.fp as u64).wrapping_add(15360) as u64);
							v255 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v249, shr64(v253, (16u64 as u32) % 64), v144);
							v257 = bsl_r(v249, ge64(v255, splat64(250u64 as u64)), v247);
							v260 = v257;
							break 'b33;
						} else {
							v260 = v247;
							break 'b33;
						}
					}
					'b36: {
						v261 = v260;
						v262 = and_r(v216, v261);
						v263 = any(&v262);
						if v263 {
							v267 = ic9a34ba7986cb6e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v262, a0, v97, v135, a4, add_r(splat(320u32 as u32), mul_r(splat(114704u32 as u32), a5)), a2);
							v268 = bsl_r(v262, v267, v260);
							v271 = v268;
							break 'b36;
						} else {
							v271 = v260;
							break 'b36;
						}
					}
					'b39: {
						v272 = v271;
						v273 = and_r(v216, v272);
						v274 = any(&v273);
						if v274 {
							v276 = i9d679f00b273cedd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v273, a0, v97, v135, splat(2u32 as u32), v151, v165, a2, false, v159);
							v277 = bsl_r(v273, v276, v271);
							v280 = v277;
							break 'b39;
						} else {
							v280 = v271;
							break 'b39;
						}
					}
					'b42: {
						v281 = v280;
						v282 = and_r(v216, v281);
						v283 = any(&v282);
						if v283 {
							v285 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17664)) as *const u32).add(4 * r))));
							v286 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
							v287 = clt_r(v285, v244);
							v288 = ceq_r(v285, v244);
							v292 = bsl_r(v282, orr_r(v287, and_r(v288, lt64(v286, v241))), v280);
							v295 = v292;
							break 'b42;
						} else {
							v295 = v280;
							break 'b42;
						}
					}
					v296 = v295;
					v297 = and_r(v216, v296);
					v298 = bsl_r(v297, splat(2u32 as u32), v237);
					v299 = bsl_r(v297, splat(5u32 as u32), v246);
					v300 = i9d679f00b273cedd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v216, a0, v97, v135, v298, v145, v167, a2, true, v153);
					v178 = v299;
					break 'b11;
				} else {
					v178 = splat(v223 as u32);
					break 'b11;
				}
			}
		}
		v181 = add64(a2, cat_w(add_r(v50, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
		v182 = ld64n((cx.fp as u64).wrapping_add(14848) as u64);
		sta_u64(v181, v94, shr64(v182, (16u64 as u32) % 64));
		v187 = add64(a2, cat_w(add_r(v50, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		v188 = ld64n((cx.fp as u64).wrapping_add(15104) as u64);
		sta_u64(v187, v94, shr64(v188, (16u64 as u32) % 64));
		v193 = add64(a2, cat_w(add_r(v50, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		sta_u32(v193, v94, v178);
		v197 = add64(a2, cat_w(add_r(v50, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
		v198 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(16128)) as *const u32).add(4 * r))));
		sta_u32(v197, v94, v198);
		v202 = add64(a1, cat_w(add_r(v48, splat(44u32 as u32)), R([vdupq_n_u32(0); 2])));
		v203 = lda_u32(v202, v94);
		v204 = add_r(v48, splat(48u32 as u32));
		(v302, v303, v304) = (v94, 0u32, v204);
		'l14: loop {
			'b22: {
				v305 = any(&v302);
				if v305 {
					v324 = lda_u32(add64(a1, cat_w(add_r(v48, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v302);
					v326 = clt_r(splat(v303 as u32), v324);
					v327 = and_r(v302, v326);
					v328 = any(&v327);
					if v328 {
						v334 = lda_u32(add64(a1, cat_w(add_r(v304, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v327);
						v339 = bsl_r(v327, add_r(v304, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v334)))), v304);
						v340 = bic_r(v327, v93);
						v341 = any(&v340);
						if v341 {
							v344 = v303.wrapping_add(1u32);
							(v302, v303, v304) = (v340, v344, v339);
							continue 'l14;
						} else {
							v307 = v339;
							break 'b22;
						}
					} else {
						v307 = v304;
						break 'b22;
					}
				} else {
					v307 = v304;
					break 'b22;
				}
			}
			'b30: {
				v310 = add64(a1, cat_w(add_r(v307, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
				v311 = lda_u32(v310, v94);
				v312 = and_r(v311, splat(16777216u32 as u32));
				v313 = add_r(v50, splat(24u32 as u32));
				v314 = add_r(v50, splat(1704u32 as u32));
				v315 = i32ce14d89647545b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, a0, a1, v62, v66, v48, a2, v313, v314, true);
				v317 = cne_r(v315, splat(0u32 as u32));
				v318 = and_r(v94, v317);
				v319 = any(&v318);
				if v319 {
					v347 = i32ce14d89647545b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v318, a0, a1, v62, v66, v48, a2, v313, v314, false);
					sta_u32(v193, v318, splat(3u32 as u32));
					break 'b30;
				} else {
					break 'b30;
				}
			}
			sta_u32(v202, v94, v203);
			v352 = lda_u32(v310, v94);
			sta_u32(v310, v94, orr_r(v352, v312));
			return ;
		}
	} else {
		return ;
	}
}

/// `own_len`, called.
pub(super) unsafe fn iaa677c3874e3e397(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v9 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v10 = v9;
		v11 = and_r(v1, v10);
		v12 = bic_r(v1, v10);
		v14 = lda_u64(add64(a0, splat64(8u64 as u64)), v11);
		v16 = lda_u32(add64(v14, splat64(4u64 as u64)), v11);
		v17 = any(&v12);
		if v17 {
			v19 = lda_u64(a0, v12);
			v21 = lda_u32(add64(a0, splat64(16u64 as u64)), v12);
			v26 = lda_u32(add64(v19, cat_w(add_r(add_r(v21, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v12);
			v27 = bsl_r(v12, v26, v16);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v16;
			break 'b3;
		}
	}
	return v30;
}

/// `merge_sketch_inner`, called.
pub(super) unsafe fn iaa8162316f73629a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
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
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i98b1f216b959aaa6(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v139);
			v142 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v142);
			ib99739d7266c695d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v122, v140, v143, v79, a30, a31, a27, a28, v78);
			return ;
		}
	}
}

/// `order_rank_inner`, called.
pub(super) unsafe fn iaab17a98e38ddcf6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v4: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: u32;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<4>;
	v4 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v4, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v4, v94);
		v96 = bic_r(v4, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v109 = fla((cx.fp as u64).wrapping_add(24576), 144);
			ib0fa381162a9db60(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v63, v66);
			v111 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v96, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v96, 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(44u64)) as *const u8, iota(0), 144);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
			v119 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v120 = ic21ea0761de6c475(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v119);
			v121 = i29048e5198a71787(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108);
			v122 = (((cx.fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v96) as u64 * 144)) as *const u32).read_unaligned();
			v123 = i92419e9732a9cc0a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108, v122, v77);
			v125 = add_r(v121, mul_r(splat(4u32 as u32), v123));
			v127 = add64(splat64(v120 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
			{ let i = words2(v125); stj_u32(v96, add_r(v115, v77), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `uglycl_gate_run`'s chunk of every lane.
pub(super) unsafe fn iaae685eb8fad238c(cx: Cx) {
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
	ie6c911b20424f14b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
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

