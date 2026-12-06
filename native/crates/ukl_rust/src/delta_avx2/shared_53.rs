//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2cf3d298f473269(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v157: u32;
	let mut v161: u32;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v170: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v199: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v194: u32;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v220: u64;
	let mut v221: bool;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v254: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v265: R<1>;
	let mut v266: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v304: bool;
	let mut v269: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v283: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v339: u32;
	let mut v296: u32;
	let mut v299: u32;
	v13 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = cne_r(v92, splat(0u32 as u32));
			v125 = and_r(v111, v124);
			v126 = orr_r(v110, v125);
			v127 = bic_r(v111, v126);
			v128 = any(&v127);
			if v128 {
				v132 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v133 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v127, v64, v132);
				v134 = i85f50b0525f6e737(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v127, v64, v81);
				(v137, v138, v139, v140, v141, v142) = (v127, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v143 = any(&v137);
						if v143 {
							v151 = splat(if ((v138 < v134)) { u32::MAX } else { 0 });
							v152 = and_r(v137, v151);
							v153 = any(&v152);
							if v153 {
								'b22: {
									v157 = 2784u32.wrapping_add(16u32.wrapping_mul(v138));
									v161 = (((v133.wrapping_add(((v157.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v165 = (((v133.wrapping_add(((v157.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v167 = bsl_r(v152, add_r(v139, splat(v161 as u32)), v139);
									v170 = (((v133.wrapping_add(((v157 as u64))) as u64)) as *const u32).read_unaligned();
									v173 = bsl_r(v152, add_r(v140, splat(v161.wrapping_mul(v170) as u32)), v140);
									v174 = (v161 > 0u32);
									if v174 {
										v179 = bsl_r(v152, cgt_r(splat(((v165 & 65535u32)) as u32), v141), splat(if v174 { u32::MAX } else { 0 }));
										v182 = v179;
										break 'b22;
									} else {
										v182 = splat(if v174 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								v183 = v182;
								v184 = and_r(v152, v183);
								v186 = bsl_r(v184, splat(((v165 & 65535u32)) as u32), v141);
								v190 = bsl_r(v152, add_r(v142, splat(v161.wrapping_mul(v165.wrapping_shr(16u32 as u32)) as u32)), v142);
								v191 = bic_r(v152, v126);
								v192 = any(&v191);
								if v192 {
									v194 = v138.wrapping_add(1u32);
									(v137, v138, v139, v140, v141, v142) = (v191, v194, v167, v173, v186, v190);
									continue 'l13;
								} else {
									(v145, v146, v147, v148) = (v190, v167, v173, v186);
									break 'b18;
								}
							} else {
								(v145, v146, v147, v148) = (v142, v139, v140, v141);
								break 'b18;
							}
						} else {
							(v145, v146, v147, v148) = (v142, v139, v140, v141);
							break 'b18;
						}
					}
					(v197, v198) = (v127, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v199 = any(&v197);
							if v199 {
								v227 = clt_r(v198, mul_r(splat(2u32 as u32), add_r(v145, v146)));
								v228 = and_r(v197, v227);
								v229 = any(&v228);
								if v229 {
									v233 = bsl_r(v228, mul_r(v198, splat(2u32 as u32)), v198);
									v234 = bic_r(v228, v126);
									(v197, v198) = (v234, v233);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v203 = 2784u32.wrapping_add(16u32.wrapping_mul(v134)).wrapping_add(7u32);
						v204 = (!7u32);
						v205 = (v203 & v204);
						v207 = add_r(splat(v205 as u32), mul_r(splat(8u32 as u32), v198));
						v208 = mul_r(splat(4u32 as u32), v146);
						v209 = add_r(v207, v208);
						v212 = and_r(add_r(add_r(v209, v208), splat(7u32 as u32)), splat(v204 as u32));
						v214 = add_r(v212, mul_r(splat(4u32 as u32), v147));
						v216 = and_r(add_r(v214, splat(7u32 as u32)), splat(v204 as u32));
						v220 = (l64(cat_w(add_r(v216, splat(2776u32.wrapping_mul(v134) as u32)), R([vdupq_n_u32(0); 1])))[first(&v127) & 7] as u64);
						v221 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v127, v89, 11u32, v220);
						if ((!v221)) {
							return ;
						} else {
							if v128 {
								(v241, v242, v243, v244) = (v127, 0u32, splat(0u32 as u32), v212);
								'l34: loop {
									'b39: {
										v245 = any(&v241);
										if v245 {
											v248 = splat(if ((v242 < v134)) { u32::MAX } else { 0 });
											v249 = and_r(v241, v248);
											v250 = any(&v249);
											if v250 {
												v254 = 2784u32.wrapping_add(16u32.wrapping_mul(v242));
												v256 = v133.wrapping_add(((v254 as u64)));
												v257 = (((v256 as u64)) as *const u32).read_unaligned();
												v261 = (((v133.wrapping_add(((v254.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												(((v256 as u64)) as *mut u32).write_unaligned((words1(v243)[last(&v249)] as u32));
												(v265, v266, v267, v268) = (v249, 0u32, v243, v244);
												'l40: loop {
													'b50: {
														v269 = any(&v265);
														if v269 {
															v277 = splat(if ((v266 < v261)) { u32::MAX } else { 0 });
															v278 = and_r(v265, v277);
															v279 = any(&v278);
															if v279 {
																v283 = add_r(v207, mul_r(splat(4u32 as u32), v267));
																{ let i = words1(v283); stj_u32(v278, v268, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v288 = bsl_r(v278, add_r(v267, splat(1u32 as u32)), v267);
																v291 = bsl_r(v278, add_r(v268, splat(4u32.wrapping_mul(v257) as u32)), v268);
																v292 = bic_r(v278, v126);
																v293 = any(&v292);
																if v293 {
																	v296 = v266.wrapping_add(1u32);
																	(v265, v266, v267, v268) = (v292, v296, v288, v291);
																	continue 'l40;
																} else {
																	(v271, v272) = (v288, v291);
																	break 'b50;
																}
															} else {
																(v271, v272) = (v267, v268);
																break 'b50;
															}
														} else {
															(v271, v272) = (v267, v268);
															break 'b50;
														}
													}
													v273 = bic_r(v249, v126);
													v274 = any(&v273);
													if v274 {
														v299 = v242.wrapping_add(1u32);
														(v241, v242, v243, v244) = (v273, v299, v271, v272);
														continue 'l34;
													} else {
														(v302, v303) = (v127, 0u32);
														break 'b39;
													}
												}
											} else {
												(v302, v303) = (v127, 0u32);
												break 'b39;
											}
										} else {
											(v302, v303) = (v127, 0u32);
											break 'b39;
										}
									}
									'l39: loop {
										'b47: {
											v304 = any(&v302);
											if v304 {
												v325 = clt_r(splat(v303 as u32), mul_r(splat(2u32 as u32), v198));
												v326 = and_r(v302, v325);
												v327 = any(&v326);
												if v327 {
													(((v133.wrapping_add(((v205.wrapping_add(4u32.wrapping_mul(v303)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v335 = bic_r(v326, v126);
													v336 = any(&v335);
													if v336 {
														v339 = v303.wrapping_add(1u32);
														(v302, v303) = (v335, v339);
														continue 'l39;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
										(((v133.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v134);
										(((v133.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v146)[last(&v127)] as u32));
										(((v133.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v148)[last(&v127)] as u32));
										(((v133.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v198)[last(&v127)] as u32));
										(((v133.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v205);
										(((v133.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v207)[last(&v127)] as u32));
										(((v133.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v127)] as u32));
										(((v133.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v214)[last(&v127)] as u32));
										return ;
									}
								}
							} else {
								return ;
							}
						}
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

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2dc47efa6e5567c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v172: u32;
	let mut v179: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v228: u32;
	let mut v201: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v205: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v239: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v209: bool;
	let mut v224: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v250: u64;
	let mut v251: bool;
	let mut v212: R<1>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v218: u32;
	let mut v260: u64;
	let mut v261: bool;
	let mut v222: R<1>;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u32;
	let mut v281: u64;
	let mut v282: bool;
	let mut v291: u64;
	let mut v292: bool;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v304: u32;
	let mut v305: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v328: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: u32;
	let mut v399: bool;
	let mut v386: u32;
	let mut v350: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v352: R<1>;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v410: u64;
	let mut v411: u32;
	let mut v418: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v361: u32;
	let mut v359: u32;
	let mut v428: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v366: u32;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v436: u32;
	let mut v442: u64;
	let mut v448: R<1>;
	let mut v450: u32;
	let mut v456: u64;
	let mut v462: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v382: u32;
	let mut v380: u32;
	let mut v464: u32;
	let mut v384: R<1>;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v13, v102);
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
		v113 = and_r(v13, v112);
		v114 = bic_r(v13, v113);
		v115 = any(&v114);
		if v115 {
			v127 = cne_r(v95, splat(0u32 as u32));
			v128 = and_r(v114, v127);
			v129 = orr_r(v113, v128);
			v130 = bic_r(v114, v129);
			v131 = any(&v130);
			if v131 {
				v135 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v135);
				v138 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v139 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v138);
				v141 = (((v139.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v136.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v144 = 4u32.wrapping_add(v143);
				v145 = (((v84 as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				(((v146 as u64)) as *mut u32).write_unaligned(0u32);
				v148 = (cx.fp as u64).wrapping_add(22528);
				(((v148 as u64)) as *mut u32).write_unaligned(0u32);
				(v152, v153, v154, v155, v156, v157) = (v130, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v158 = any(&v152);
						if v158 {
							v166 = splat(if ((v153 < v141)) { u32::MAX } else { 0 });
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								'b25: {
									v172 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v179 = (((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v172.wrapping_mul(v153).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v182 = splat(if ((v179.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
									v183 = and_r(v167, v182);
									v184 = bic_r(v167, v183);
									v185 = bic_r(v184, v129);
									v186 = any(&v185);
									if v186 {
										'b28: {
											v189 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145);
											if v189 {
												v201 = bsl_r(v185, add_r(v154, splat(((v179 & 268435455u32)) as u32)), v154);
												(v207, v208) = (v201, v155);
												break 'b28;
											} else {
												v205 = bsl_r(v185, add_r(v155, splat(((v179 & 268435455u32)) as u32)), v155);
												(v207, v208) = (v154, v205);
												break 'b28;
											}
										}
										v209 = ia3e99653de2a5ed4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145, v146, v148);
										if v209 {
											'b40: {
												v212 = bsl_r(v185, add_r(v156, splat(1u32 as u32)), v156);
												v213 = (((v148 as u64)) as *const u32).read_unaligned();
												if ((v213 == 4294967295u32)) {
													v220 = 0u32;
													break 'b40;
												} else {
													v218 = (((v148 as u64)) as *const u32).read_unaligned();
													v220 = v218;
													break 'b40;
												}
											}
											v222 = bsl_r(v185, add_r(v157, splat(v220 as u32)), v157);
											(v192, v193, v194, v195) = (v207, v208, v212, v222);
											break 'b25;
										} else {
											(v192, v193, v194, v195) = (v207, v208, v156, v157);
											break 'b25;
										}
									} else {
										(v192, v193, v194, v195) = (v154, v155, v156, v157);
										break 'b25;
									}
								}
								v196 = bic_r(v167, v129);
								v197 = any(&v196);
								if v197 {
									v224 = v153.wrapping_add(1u32);
									(v152, v153, v154, v155, v156, v157) = (v196, v224, v192, v193, v194, v195);
									continue 'l13;
								} else {
									(v160, v161, v162, v163) = (v193, v192, v194, v195);
									break 'b18;
								}
							} else {
								(v160, v161, v162, v163) = (v155, v154, v156, v157);
								break 'b18;
							}
						} else {
							(v160, v161, v162, v163) = (v155, v154, v156, v157);
							break 'b18;
						}
					}
					if v131 {
						'b31: {
							v228 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v228 != 0u32)) {
								v239 = 0u32;
								break 'b31;
							} else {
								v234 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v234);
								v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v239 = v237;
								break 'b31;
							}
						}
						v240 = v81.wrapping_add(28u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v241);
						v244 = (((v242.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v245 = 4u32.wrapping_mul(v144);
						v250 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v239 as u32), v160))), R([vdupq_n_u32(0); 1])))[first(&v130) & 7] as u64);
						v251 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 4u32, v250);
						if ((!v251)) {
							return ;
						} else {
							if v131 {
								v260 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v244 as u32), v161))), R([vdupq_n_u32(0); 1])))[first(&v130) & 7] as u64);
								v261 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 7u32, v260);
								if ((!v261)) {
									return ;
								} else {
									if v131 {
										v267 = v81.wrapping_add(72u64);
										v268 = (((v267 as u64)) as *const u32).read_unaligned();
										v269 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v268);
										v271 = (((v269.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v272 = v81.wrapping_add(76u64);
										v273 = (((v272 as u64)) as *const u32).read_unaligned();
										v274 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v273);
										v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v281 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v271 as u32), v162))), R([vdupq_n_u32(0); 1])))[first(&v130) & 7] as u64);
										v282 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 18u32, v281);
										if ((!v282)) {
											return ;
										} else {
											if v131 {
												v291 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v276) as u32), v163), R([vdupq_n_u32(0); 1])))[first(&v130) & 7] as u64);
												v292 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 19u32, v291);
												if ((!v292)) {
													return ;
												} else {
													if v131 {
														v299 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
														v300 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v299);
														i8cc47f1d2181adbf(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v136, v139, v300, v141, v145, 9u32);
														v302 = (((v267 as u64)) as *const u32).read_unaligned();
														v303 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v302);
														v304 = (((v272 as u64)) as *const u32).read_unaligned();
														v305 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v304);
														v307 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
														v308 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v307);
														v309 = (((v240 as u64)) as *const u32).read_unaligned();
														v310 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v309);
														(v313, v314, v315, v316) = (v130, 0u32, splat(v271 as u32), splat(v276 as u32));
														'l53: loop {
															'b58: {
																v317 = any(&v313);
																if v317 {
																	v323 = splat(if ((v314 < v141)) { u32::MAX } else { 0 });
																	v324 = and_r(v313, v323);
																	v325 = any(&v324);
																	if v325 {
																		'b63: {
																			v328 = ia3e99653de2a5ed4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v324, v136, v139, v314, v145, v146, v148);
																			if ((!v328)) {
																				(v334, v335) = (v315, v316);
																				break 'b63;
																			} else {
																				if v325 {
																					'b73: {
																						v340 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v315));
																						v341 = add_r(v340, splat(8u32 as u32));
																						v343 = add64(splat64(v303 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
																						v344 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v344 == 4294967295u32)) {
																							v350 = splat(4294967295u32 as u32);
																							break 'b73;
																						} else {
																							v350 = v316;
																							break 'b73;
																						}
																					}
																					'b83: {
																						{ let i = words1(v341); stj_u32(v324, v350, |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v352 = add_r(v340, splat(12u32 as u32));
																						v354 = add64(splat64(v303 as u64), cat_w(v352, R([vdupq_n_u32(0); 1])));
																						v355 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v355 == 4294967295u32)) {
																							v361 = 0u32;
																							break 'b83;
																						} else {
																							v359 = (((v148 as u64)) as *const u32).read_unaligned();
																							v361 = v359;
																							break 'b83;
																						}
																					}
																					'b91: {
																						{ let i = words1(v352); stj_u32(v324, splat(v361 as u32), |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v363 = (((v146 as u64)) as *const u32).read_unaligned();
																						v364 = 4u32.wrapping_add(v363);
																						v366 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						(((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v366.wrapping_mul(v314).wrapping_add(v364))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v315)[last(&v324)] as u32));
																						v375 = bsl_r(v324, add_r(v315, splat(1u32 as u32)), v315);
																						v376 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v376 == 4294967295u32)) {
																							v382 = 0u32;
																							break 'b91;
																						} else {
																							v380 = (((v148 as u64)) as *const u32).read_unaligned();
																							v382 = v380;
																							break 'b91;
																						}
																					}
																					v384 = bsl_r(v324, add_r(v316, splat(v382 as u32)), v316);
																					(v334, v335) = (v375, v384);
																					break 'b63;
																				} else {
																					(v334, v335) = (v315, v316);
																					break 'b63;
																				}
																			}
																		}
																		v336 = bic_r(v324, v129);
																		v337 = any(&v336);
																		if v337 {
																			v386 = v314.wrapping_add(1u32);
																			(v313, v314, v315, v316) = (v336, v386, v334, v335);
																			continue 'l53;
																		} else {
																			(v319, v320) = (v334, v335);
																			break 'b58;
																		}
																	} else {
																		(v319, v320) = (v315, v316);
																		break 'b58;
																	}
																} else {
																	(v319, v320) = (v315, v316);
																	break 'b58;
																}
															}
															if v131 {
																(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v319)[last(&v130)] as u32));
																(((v305.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v130)] as u32));
																(v395, v396, v397, v398) = (v130, 0u32, splat(v244 as u32), splat(v239 as u32));
																'l66: loop {
																	'b76: {
																		v399 = any(&v395);
																		if v399 {
																			v405 = splat(if ((v396 < v141)) { u32::MAX } else { 0 });
																			v406 = and_r(v395, v405);
																			v407 = any(&v406);
																			if v407 {
																				'b86: {
																					v410 = v139.wrapping_add(324u64);
																					v411 = (((v410 as u64)) as *const u32).read_unaligned();
																					v418 = (((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v411.wrapping_mul(v396).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v421 = splat(if ((v418.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																					v422 = and_r(v406, v421);
																					v423 = bic_r(v406, v422);
																					v424 = bic_r(v423, v129);
																					v425 = any(&v424);
																					if v425 {
																						v428 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v424, v136, v139, v396, v145);
																						if v428 {
																							v436 = (((v410 as u64)) as *const u32).read_unaligned();
																							v442 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v436.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v442 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v397))[last(&v424)] as u32));
																							v448 = bsl_r(v424, add_r(v397, splat(((v418 & 268435455u32)) as u32)), v397);
																							(v431, v432) = (v448, v398);
																							break 'b86;
																						} else {
																							v450 = (((v410 as u64)) as *const u32).read_unaligned();
																							v456 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v450.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v456 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v398))[last(&v424)] as u32));
																							v462 = bsl_r(v424, add_r(v398, splat(((v418 & 268435455u32)) as u32)), v398);
																							(v431, v432) = (v397, v462);
																							break 'b86;
																						}
																					} else {
																						(v431, v432) = (v397, v398);
																						break 'b86;
																					}
																				}
																				v433 = bic_r(v406, v129);
																				v434 = any(&v433);
																				if v434 {
																					v464 = v396.wrapping_add(1u32);
																					(v395, v396, v397, v398) = (v433, v464, v431, v432);
																					continue 'l66;
																				} else {
																					(v401, v402) = (v432, v431);
																					break 'b76;
																				}
																			} else {
																				(v401, v402) = (v398, v397);
																				break 'b76;
																			}
																		} else {
																			(v401, v402) = (v398, v397);
																			break 'b76;
																		}
																	}
																	if v131 {
																		(((v308.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v401)[last(&v130)] as u32));
																		(((v308.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v144);
																		(((v310.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v402)[last(&v130)] as u32));
																		(((v310.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v144);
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

/// `intern_made_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2df8f002f086b6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u32;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: bool;
	let mut v168: R<1>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: u32;
	let mut v193: u32;
	let mut v191: u32;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v197: u32;
	v10 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v10, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v10, v83);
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
		v94 = and_r(v10, v93);
		v95 = bic_r(v10, v94);
		v96 = any(&v95);
		if v96 {
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				v116 = (((v65.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v117 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v111, v51, v116);
				v118 = (cx.fp as u64).wrapping_add(20224);
				v120 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v121 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v111, v51, v120);
				v122 = (cx.fp as u64).wrapping_add(23808);
				core::ptr::write_bytes((v122 as u64) as *mut u8, 0, 16);
				(((v122 as u64)) as *mut u64).write_unaligned(v121);
				v125 = (cx.fp as u64).wrapping_add(23816);
				v127 = (((v121.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v125 as u64)) as *mut u32).write_unaligned(v127);
				v129 = (cx.fp as u64).wrapping_add(24576);
				core::ptr::copy((v122 as u64) as *const u8, (v129 as u64) as *mut u8, 16);
				v131 = (cx.fp as u64).wrapping_add(20736);
				core::ptr::copy((v129 as u64) as *const u8, (v131 as u64) as *mut u8, 16);
				core::ptr::copy((v131 as u64) as *const u8, (v118 as u64) as *mut u8, 16);
				v135 = (((v117.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v136 = v117.wrapping_add(324u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				(v140, v141) = (v111, v137);
				'l13: loop {
					'b18: {
						v142 = any(&v140);
						if v142 {
							v146 = splat(if ((v141 < v135)) { u32::MAX } else { 0 });
							v147 = and_r(v140, v146);
							v148 = any(&v147);
							if v148 {
								'b23: {
									v154 = v117.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v141)) as u64)));
									v155 = (((v154 as u64)) as *const u64).read_unaligned();
									v156 = (v155 != 18446744073709551615u64);
									if v156 {
										v168 = splat(if v156 { u32::MAX } else { 0 });
										break 'b23;
									} else {
										v161 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v162 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v51, v161);
										v163 = (cx.fp as u64).wrapping_add(22016);
										v164 = i6469a613b4bd1898(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v117, v162, v141, v163);
										v166 = bsl_r(v147, splat(if ((!v164)) { u32::MAX } else { 0 }), splat(if v156 { u32::MAX } else { 0 }));
										v168 = v166;
										break 'b23;
									}
								}
								'b28: {
									v169 = v168;
									v170 = and_r(v147, v169);
									v171 = bic_r(v147, v170);
									v172 = bic_r(v171, v110);
									v173 = any(&v172);
									if v173 {
										'b29: {
											v175 = (cx.fp as u64).wrapping_add(22016);
											v176 = fla((cx.fp as u64).wrapping_add(23552), 16);
											cpy(at((cx.fp as u64).wrapping_add(23552), iota(0), 16), [(v118 as u64); 8], &v172, 16);
											v178 = fla((cx.fp as u64).wrapping_add(24064), 24);
											cpy(at((cx.fp as u64).wrapping_add(24064), iota(0), 24), [(v175 as u64); 8], &v172, 24);
											v180 = (l64(v178)[first(&v172) & 7] as u64);
											v181 = iaef9cb2b22e0f242(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v172, v180);
											v182 = (l64(v176)[first(&v172) & 7] as u64);
											v183 = i9a2d5c203fa8fb5c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v172, v182, v180, v181);
											if ((v183 != 4294967295u32)) {
												v193 = v183;
												break 'b29;
											} else {
												v191 = i1869e3a96d41a369(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v172, v182, v180, v181);
												v193 = v191;
												break 'b29;
											}
										}
										(((v154 as u64)) as *mut u64).write_unaligned(((v193 as u64)));
										break 'b28;
									} else {
										break 'b28;
									}
								}
								v187 = bic_r(v147, v110);
								v188 = any(&v187);
								if v188 {
									v197 = v141.wrapping_add(1u32);
									(v140, v141) = (v187, v197);
									continue 'l13;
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
					if v112 {
						(((v136 as u64)) as *mut u32).write_unaligned(v135);
						return ;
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

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib2f93e694ce28091(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v176: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 7] as u64);
				v71 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v149 = (l64(v146)[first(&v115) & 7] as u64);
								i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v142, v145, true);
								v151 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v151 as u64); 8], &v115, 216);
								v154 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v155 = bsl_r(v115, v154, v85);
								v156 = fla((cx.fp as u64).wrapping_add(41728), 64);
								v157 = v142.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v158);
								v160 = (words1(v155)[first(&v115) & 7] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 8], &v115, 64);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v166 = (((v157 as u64)) as *const u32).read_unaligned();
								v167 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v166);
								(v170, v171) = (v160, v155);
								break 'b25;
							} else {
								(v170, v171) = (v45, v85);
								break 'b25;
							}
						}
						v173 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v170 as u32)))[first(&v62) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v173);
						if v63 {
							v176 = v84.wrapping_add(1u32);
							if v63 {
								if ((v176 < v48)) {
									(v84, v85) = (v176, v171);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib32c04f33a7d028a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib354853c6cff304f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `wv_compare`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3f1a1786111700a(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3fe0a02d267d20b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = iba3207dc62643612(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla((cx.fp as u64).wrapping_add(6400), 80);
	i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla((cx.fp as u64).wrapping_add(18432), 80);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v0, 80);
	v10 = i351e914b5d4df270(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib416ba5ced2e6a46(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i63d0ef7119ece478(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4244bc04bf21cc1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v44: u32;
	let mut v47: u32;
	v1 = k;
	v9 = (l64(a0)[first(&v1) & 7] as u64);
	v11 = eq64(a0, splat64(v9 as u64));
	v12 = bic_r(v1, v11);
	v13 = any(&v12);
	if v13 {
		v15 = add64(a0, splat64(324u64 as u64));
		v16 = lda_u32(v15, v1);
		v17 = lda_u32(v15, v1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a1), splat(0u32 as u32))));
		(v25, v26) = (v1, 0u32);
		'l3: loop {
			v27 = any(&v25);
			if v27 {
				v30 = clt_r(splat(v26 as u32), v16);
				v31 = and_r(v25, v30);
				v32 = any(&v31);
				if v32 {
					'b10: {
						v38 = add64(a0, cat_w(add_r(v21, splat(4u32.wrapping_mul(v26) as u32)), R([vdupq_n_u32(0); 1])));
						if ((v26 == 0u32)) {
							v44 = 4294967295u32;
							break 'b10;
						} else {
							v44 = 0u32;
							break 'b10;
						}
					}
					sta_u32(v38, v31, splat(v44 as u32));
					if v32 {
						v47 = v26.wrapping_add(1u32);
						(v25, v26) = (v31, v47);
						continue 'l3;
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
		ifa57f1583d458002(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1);
		return ;
	}
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4306cdde3035d77(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ib958d5b33e294c85(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4732aa5f2efd314(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v29: u32;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27, v28) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				v29 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v25, a0, a1, v26);
				v33 = (((base_on(&v25, (a0.wrapping_add(((v29.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v35 = ceq_r(splat(v33 as u32), a2);
				v36 = and_r(v25, v35);
				v37 = bsl_r(v36, splat(v29 as u32), v27);
				v38 = orr_r(v28, v36);
				v39 = bic_r(v25, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v26.wrapping_add(1u32);
					if v40 {
						if ((v49 <= v22)) {
							(v25, v26, v27, v28) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v5, splat(v9 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat(4294967295u32 as u32), v43);
}

/// `fx_wants`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib48d919dd4081409(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v33: bool;
	let mut v36: bool;
	let mut v31: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				'b10: {
					v22 = (!a2);
					if v22 {
						v28 = v22;
						break 'b10;
					} else {
						v26 = (v14 != 1u32);
						v28 = v26;
						break 'b10;
					}
				}
				if v28 {
					v20 = splat(if v28 { u32::MAX } else { 0 });
					break 'b3;
				} else {
					v31 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v20 = v31;
					break 'b3;
				}
			} else {
				'b11: {
					if a2 {
						v33 = (v14 == 2u32);
						v36 = v33;
						break 'b11;
					} else {
						v36 = a2;
						break 'b11;
					}
				}
				if v36 {
					v38 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v20 = v38;
					break 'b3;
				} else {
					v20 = splat(if v36 { u32::MAX } else { 0 });
					break 'b3;
				}
			}
		}
	}
	return v20;
}

/// `killed_above`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib48d95f41bb9ad41(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	'b4: {
		v2 = k;
		v10 = 0i32;
		v14 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v15 = i766f743a5479fe5f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v18 = and_r(v2, v17);
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(if true { u32::MAX } else { 0 }), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(splat(v27 as u32), a1);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							'b12: {
								v45 = a0.wrapping_add((((v27 as u64)).wrapping_mul(80u64)));
								v46 = fla((cx.fp as u64).wrapping_add(2048), 80);
								cpy(at((cx.fp as u64).wrapping_add(2048), iota(0), 80), [(v45 as u64); 8], &v39, 80);
								v48 = fla((cx.fp as u64).wrapping_add(4608), 80);
								cpy(at((cx.fp as u64).wrapping_add(4608), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), a1, 80), &v39, 80);
								v50 = fla((cx.fp as u64).wrapping_add(2112), 80);
								v51 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v52 = v51;
								v53 = and_r(v39, v52);
								v54 = bic_r(v39, v52);
								v55 = any(&v53);
								if v55 {
									v58 = i4c2e69a4efd0921b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
									v60 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v63 = v60;
									break 'b12;
								} else {
									v63 = splat(v10 as u32);
									break 'b12;
								}
							}
							'b15: {
								v64 = any(&v54);
								if v64 {
									v66 = i1016ad30f1d8c140(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
									v68 = bsl_r(v54, and_r(v66, splat(1)), v63);
									v71 = v68;
									break 'b15;
								} else {
									v71 = v63;
									break 'b15;
								}
							}
							v73 = cne_r(v71, R([vdupq_n_u32(0); 1]));
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v77, v80, v75, v76);
								continue 'l3;
							} else {
								(v32, v33) = (v76, v75);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(if false { u32::MAX } else { 0 }), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v24;
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib49dbec251f4946b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v11 = 0u32;
	v14 = a0.wrapping_add(8u64);
	v15 = (((v14 as u64)) as *const u64).read_unaligned();
	v16 = a0.wrapping_add(40u64);
	v17 = (((v14 as u64)) as *const u64).read_unaligned();
	v18 = i169d9d8373896066(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v15, v16, v17, a1);
	(v20, v21, v22, v23) = (v0, v18, splat(v11 as u32), v4);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = cne_r(v21, splat(4294967295u32 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					v38 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v39 = (((v14 as u64)) as *const u64).read_unaligned();
					v40 = (((v14 as u64)) as *const u64).read_unaligned();
					v41 = i57416f8da1240a30(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v33, v39, v16, v40, v21);
					v43 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v41));
					v46 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v33, v43), 1);
					v51 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v46, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v52 = and_r(v33, v51);
					v53 = bsl_r(v52, v21, v22);
					v54 = orr_r(v23, v52);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v59 = (((v14 as u64)) as *const u64).read_unaligned();
						v60 = (((v14 as u64)) as *const u64).read_unaligned();
						v61 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v59, v16, v60, v21);
						v62 = (((v14 as u64)) as *const u64).read_unaligned();
						v63 = (((v14 as u64)) as *const u64).read_unaligned();
						v64 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v62, v16, v63, a1);
						v66 = clt_r(v61, v64);
						v67 = bic_r(v55, v66);
						v68 = bsl_r(v67, splat(4294967295u32 as u32), v61);
						(v20, v21, v22, v23) = (v55, v68, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v0, v26);
		return bsl_r(v28, splat(4294967295u32 as u32), v27);
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4a47c8dbde396a9(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `probe_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4b4a9fedea8d699(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5b867b888d1bada(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	v1 = k;
	v9 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v11 = (v9.wrapping_shr(32u64 as u32) as u32);
	v13 = i936bf2d52c986620(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, ((v9 as u32)), 0u32, 1u32, a3);
	v15 = clt_r(v13, splat(1u32 as u32));
	v16 = bic_r(v1, v15);
	v19 = cgt_r(bsl_r(v16, v13, splat(1u32 as u32)), splat(1u32 as u32));
	v20 = bic_r(v1, v19);
	return bsl_r(v20, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5e04b749b10795c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: i64;
	let mut v39: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v16 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v15, a4, 2u32);
		v17 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v15, a4, 3u32);
		v18 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v15, a4, 4u32);
		v20 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
		v22 = eq64(v18, splat64(((v20 as i64)) as u64));
		v23 = v22;
		v24 = and_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add_r(a5, splat(1u32 as u32));
			v28 = i7dc88feb7b27530b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v24, a0, a2, a3, v16, v17);
			v30 = bsl_r(v24, ceq_r(v27, v28), v22);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v22;
			break 'b3;
		}
	}
	v34 = v33;
	v35 = bic_r(v1, v34);
	v36 = ((-1i64 as i32) as i64);
	v39 = ia50da6b46aac53eb(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v16, v17, bsl_w(v35, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v36 as u64)));
	return v39;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib65d5e9141a1ce04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v24: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v72: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v73: bool;
	let mut v78: u64;
	let mut v79: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v91: u32;
	let mut v97: u32;
	let mut v98: bool;
	let mut v129: R<1>;
	let mut v100: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u32;
	let mut v113: u32;
	let mut v134: u32;
	let mut v132: u32;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: u64;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: u64;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v303: u64;
	let mut v304: i64;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: i64;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v314: i64;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: i64;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u64;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v340: u64;
	let mut v341: u64;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v291: u64;
	let mut v292: u64;
	let mut v293: R<1>;
	let mut v294: u64;
	let mut v295: u64;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v348: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v260: u64;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v350: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v366: u64;
	let mut v367: u64;
	let mut v368: u64;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v277: u64;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v289: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v395: R<1>;
	let mut v400: i64;
	let mut v401: i64;
	let mut v403: u64;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v409: R<2>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v415: R<1>;
	let mut v417: u64;
	let mut v418: u64;
	let mut v419: R<1>;
	let mut v420: u64;
	let mut v421: u64;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v24 = 0u32;
		v40 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v40 > 0u32)) {
			v43 = v40;
			'l3: loop {
				v44 = a0.wrapping_add(272u64);
				v45 = (((v44 as u64)) as *const u64).read_unaligned();
				v46 = a0.wrapping_add(280u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v50 = 436u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32)));
				v51 = (((v44 as u64)) as *const u64).read_unaligned();
				v52 = (((v46 as u64)) as *const u32).read_unaligned();
				v57 = (((v51.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v52)) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v50.wrapping_add(36u32.wrapping_mul(v57));
				v60 = v43.wrapping_sub(1u32);
				v61 = 2u32.wrapping_mul(v60);
				v67 = (((v45.wrapping_add(((v59.wrapping_add(4u32.wrapping_mul(v61.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v69 = (((a0.wrapping_add(288u64) as u64)) as *const u32).read_unaligned();
				if ((v67 != v69)) {
					v72 = 4294967295u32;
					break 'b4;
				} else {
					v78 = (((v44 as u64)) as *const u64).read_unaligned();
					v79 = (((v46 as u64)) as *const u32).read_unaligned();
					v82 = 436u32.wrapping_add(4u32.wrapping_mul(v79.wrapping_add(1u32)));
					v83 = (((v44 as u64)) as *const u64).read_unaligned();
					v84 = (((v46 as u64)) as *const u32).read_unaligned();
					v89 = (((v83.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v84)) as u64))) as u64)) as *const u32).read_unaligned();
					v91 = v82.wrapping_add(36u32.wrapping_mul(v89));
					v97 = (((v78.wrapping_add(((v91.wrapping_add(4u32.wrapping_mul(v61.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v98 = id429b68e09858c56(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v97);
					if v98 {
						v100 = any(&v3);
						if v100 {
							if v100 {
								if ((v60 > 0u32)) {
									v43 = v60;
									continue 'l3;
								} else {
									v72 = 4294967295u32;
									break 'b4;
								}
							} else {
								v72 = 4294967295u32;
								break 'b4;
							}
						} else {
							v72 = 4294967295u32;
							break 'b4;
						}
					} else {
						v103 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						v104 = a0.wrapping_add(8u64);
						v105 = (((v104 as u64)) as *const u64).read_unaligned();
						v106 = a0.wrapping_add(40u64);
						v107 = (((v104 as u64)) as *const u64).read_unaligned();
						v108 = i87072c3013ae9e4c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v3, v105, v106, v107, v97);
						v113 = (((v103.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v108)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v113 & 65535u32)) == 21u32)) {
							v72 = v97;
							break 'b4;
						} else {
							v72 = 4294967295u32;
							break 'b4;
						}
					}
				}
			}
		} else {
			v72 = 4294967295u32;
			break 'b4;
		}
	}
	'b13: {
		v73 = any(&v3);
		if v73 {
			'b18: {
				if ((v72 == 4294967295u32)) {
					v134 = 4294967295u32;
					break 'b18;
				} else {
					v132 = ie6082fa9e5b95083(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v72, 26u32);
					v134 = v132;
					break 'b18;
				}
			}
			'b25: {
				if ((v134 == 4294967295u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v140, v141, v142) = (v10, 14u32, v3);
					break 'b25;
				} else {
					(v140, v141, v142) = (v3, v24, v10);
					break 'b25;
				}
			}
			v143 = any(&v140);
			if v143 {
				v145 = (cx.fp as u64).wrapping_add(1536);
				v146 = i07ba46e4277a547d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v140, splat64(a0 as u64), splat(v134 as u32), splat64(v145 as u64), splat64(a3 as u64));
				v148 = cne_r(v146, splat(4294967295u32 as u32));
				v149 = and_r(v140, v148);
				v150 = bsl_r(v149, v146, splat(v141 as u32));
				v151 = orr_r(v142, v149);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					v156 = a0.wrapping_add(8u64);
					v157 = (((v156 as u64)) as *const u64).read_unaligned();
					v158 = a0.wrapping_add(40u64);
					v159 = (((v156 as u64)) as *const u64).read_unaligned();
					v160 = i41de265baa496b53(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v152, splat64(v157 as u64), splat64(v158 as u64), splat64(v159 as u64), splat(a2 as u32));
					(v163, v164, v165, v166, v167, v168, v169) = (v152, v160, v151, v150, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l30: loop {
						'b35: {
							v170 = any(&v163);
							if v170 {
								v181 = cne_r(v164, splat(4294967295u32 as u32));
								v182 = and_r(v163, v181);
								v183 = any(&v182);
								if v183 {
									'b40: {
										v186 = ic33c0990f38c0725(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v182, splat64(a0 as u64), v164);
										v187 = ceq_r(v186, R([vdupq_n_u32(0); 1]));
										v188 = v187;
										v189 = bic_r(v182, v188);
										v190 = any(&v189);
										if v190 {
											v194 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
											v195 = (((v156 as u64)) as *const u64).read_unaligned();
											v196 = (((v156 as u64)) as *const u64).read_unaligned();
											v197 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v189, splat64(v195 as u64), splat64(v158 as u64), splat64(v196 as u64), v164);
											v199 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v197));
											v202 = ld_u32((0u64.wrapping_add((v194 as u64))) as *const u8, ix_on(v189, v199), 1);
											v207 = bsl_r(v189, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v202, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v187);
											v210 = v207;
											break 'b40;
										} else {
											v210 = v187;
											break 'b40;
										}
									}
									'b48: {
										v211 = v210;
										v212 = and_r(v182, v211);
										v213 = bic_r(v182, v212);
										v214 = bic_r(v213, v165);
										v215 = any(&v214);
										if v215 {
											'b51: {
												v218 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v219 = (((v156 as u64)) as *const u64).read_unaligned();
												v220 = (((v156 as u64)) as *const u64).read_unaligned();
												v221 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, splat64(v219 as u64), splat64(v158 as u64), splat64(v220 as u64), v164);
												v223 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v221));
												v226 = ld_u32((0u64.wrapping_add((v218 as u64))) as *const u8, ix_on(v214, v223), 1);
												v229 = cne_r(and_r(v226, splat(65535u32 as u32)), splat(41u32 as u32));
												v230 = and_r(v214, v229);
												v231 = any(&v230);
												if v231 {
													(((a3 as u64)) as *mut u32).write_unaligned(a2);
													v243 = bsl_r(v230, splat(15u32 as u32), v166);
													v244 = orr_r(v165, v230);
													(v247, v248) = (v244, v243);
													break 'b51;
												} else {
													(v247, v248) = (v165, v166);
													break 'b51;
												}
											}
											v249 = bic_r(v214, v212);
											v250 = bic_r(v249, v247);
											v251 = any(&v250);
											if v251 {
												'b64: {
													v254 = ceq_r(v167, splat(0u32 as u32));
													v255 = and_r(v250, v254);
													v256 = any(&v255);
													if v256 {
														v260 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
														v262 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v164));
														v265 = ld_u32((0u64.wrapping_add((v260 as u64))) as *const u8, ix_on(v255, v262), 1);
														v267 = bsl_w(v255, cat_w(v265, R([vdupq_n_u32(0); 1])), v168);
														v270 = v267;
														break 'b64;
													} else {
														v270 = v168;
														break 'b64;
													}
												}
												'b70: {
													v272 = ceq_r(v167, splat(1u32 as u32));
													v273 = and_r(v250, v272);
													v274 = any(&v273);
													if v274 {
														v277 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
														v279 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v164));
														v282 = ld_u32((0u64.wrapping_add((v277 as u64))) as *const u8, ix_on(v273, v279), 1);
														v284 = bsl_w(v273, cat_w(v282, R([vdupq_n_u32(0); 1])), v169);
														v287 = v284;
														break 'b70;
													} else {
														v287 = v169;
														break 'b70;
													}
												}
												v289 = bsl_r(v250, add_r(v167, splat(1u32 as u32)), v167);
												(v234, v235, v236, v237, v238) = (v247, v248, v289, v270, v287);
												break 'b48;
											} else {
												(v234, v235, v236, v237, v238) = (v247, v248, v167, v168, v169);
												break 'b48;
											}
										} else {
											(v234, v235, v236, v237, v238) = (v165, v166, v167, v168, v169);
											break 'b48;
										}
									}
									v239 = bic_r(v182, v234);
									v240 = any(&v239);
									if v240 {
										v291 = (((v156 as u64)) as *const u64).read_unaligned();
										v292 = (((v156 as u64)) as *const u64).read_unaligned();
										v293 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v239, splat64(v291 as u64), splat64(v158 as u64), splat64(v292 as u64), v164);
										v294 = (((v156 as u64)) as *const u64).read_unaligned();
										v295 = (((v156 as u64)) as *const u64).read_unaligned();
										v296 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v239, splat64(v294 as u64), splat64(v158 as u64), splat64(v295 as u64), splat(a2 as u32));
										v298 = clt_r(v293, v296);
										v299 = bic_r(v239, v298);
										v300 = bsl_r(v299, splat(4294967295u32 as u32), v293);
										(v163, v164, v165, v166, v167, v168, v169) = (v239, v300, v234, v235, v236, v237, v238);
										continue 'l30;
									} else {
										(v172, v173, v174, v175, v176) = (v234, v238, v236, v235, v237);
										break 'b35;
									}
								} else {
									(v172, v173, v174, v175, v176) = (v165, v169, v167, v166, v168);
									break 'b35;
								}
							} else {
								(v172, v173, v174, v175, v176) = (v165, v169, v167, v166, v168);
								break 'b35;
							}
						}
						v177 = bic_r(v152, v172);
						v178 = any(&v177);
						if v178 {
							'b45: {
								v303 = a0.wrapping_add(232u64);
								v304 = (((v303 as u64)) as *const i64).read_unaligned();
								v305 = eq64(v173, splat64(v304 as u64));
								v306 = v305;
								v307 = and_r(v177, v306);
								v308 = (((base_on(&v307, (v303 as u64)) as u64)) as *const i64).read_unaligned();
								v310 = and_r(v305, splat(if ((v308 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v312 = and_r(v310, ceq_r(v174, splat(3u32 as u32)));
								v313 = a0.wrapping_add(240u64);
								v314 = (((v313 as u64)) as *const i64).read_unaligned();
								v315 = eq64(v173, splat64(v314 as u64));
								v316 = v315;
								v317 = and_r(v177, v316);
								v318 = (((base_on(&v317, (v313 as u64)) as u64)) as *const i64).read_unaligned();
								v320 = and_r(v315, splat(if ((v318 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v321 = clt_r(v174, splat(3u32 as u32));
								v325 = orr_r(v321, ceq_r(orr_r(v312, v320), R([vdupq_n_u32(0); 1])));
								v326 = and_r(v177, v325);
								v327 = any(&v326);
								if v327 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v331 = bsl_r(v326, splat(15u32 as u32), v175);
									v332 = orr_r(v172, v326);
									(v335, v336) = (v332, v331);
									break 'b45;
								} else {
									(v335, v336) = (v172, v175);
									break 'b45;
								}
							}
							v337 = bic_r(v177, v335);
							v338 = any(&v337);
							if v338 {
								v340 = (((v156 as u64)) as *const u64).read_unaligned();
								v341 = (((v156 as u64)) as *const u64).read_unaligned();
								v342 = i41de265baa496b53(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v337, splat64(v340 as u64), splat64(v158 as u64), splat64(v341 as u64), splat(a2 as u32));
								(v345, v346, v347) = (v337, v342, splat(0u32 as u32));
								'l54: loop {
									'b63: {
										v348 = any(&v345);
										if v348 {
											v353 = cne_r(v346, splat(4294967295u32 as u32));
											v354 = and_r(v345, v353);
											v355 = any(&v354);
											if v355 {
												'b69: {
													v358 = ic33c0990f38c0725(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v354, splat64(a0 as u64), v346);
													v359 = ceq_r(v358, R([vdupq_n_u32(0); 1]));
													v360 = v359;
													v361 = bic_r(v354, v360);
													v362 = any(&v361);
													if v362 {
														v366 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
														v367 = (((v156 as u64)) as *const u64).read_unaligned();
														v368 = (((v156 as u64)) as *const u64).read_unaligned();
														v369 = i554e395daa357e00(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v361, splat64(v367 as u64), splat64(v158 as u64), splat64(v368 as u64), v346);
														v371 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v369));
														v374 = ld_u32((0u64.wrapping_add((v366 as u64))) as *const u8, ix_on(v361, v371), 1);
														v379 = bsl_r(v361, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v374, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v359);
														v382 = v379;
														break 'b69;
													} else {
														v382 = v359;
														break 'b69;
													}
												}
												'b75: {
													v383 = v382;
													v384 = and_r(v354, v383);
													v385 = bic_r(v354, v384);
													v386 = bic_r(v385, v335);
													v387 = any(&v386);
													if v387 {
														'b76: {
															v390 = cge_r(v347, splat(2u32 as u32));
															v391 = and_r(v386, v390);
															v392 = any(&v391);
															if v392 {
																v400 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																v401 = (((v145 as u64)) as *const i64).read_unaligned();
																v403 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																v405 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v346));
																v408 = ld_u32((0u64.wrapping_add((v403 as u64))) as *const u8, ix_on(v391, v405), 1);
																v409 = cat_w(v408, R([vdupq_n_u32(0); 1]));
																i8b0a9eb02717ac3f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v391, splat64(a1 as u64), 8u32, splat64(v400 as u64), splat64(v401 as u64), v176, v173, v409, splat64(((a2 as i64)) as u64));
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v415 = bsl_r(v386, add_r(v347, splat(1u32 as u32)), v347);
														v395 = v415;
														break 'b75;
													} else {
														v395 = v347;
														break 'b75;
													}
												}
												v396 = bic_r(v354, v335);
												v397 = any(&v396);
												if v397 {
													v417 = (((v156 as u64)) as *const u64).read_unaligned();
													v418 = (((v156 as u64)) as *const u64).read_unaligned();
													v419 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v396, splat64(v417 as u64), splat64(v158 as u64), splat64(v418 as u64), v346);
													v420 = (((v156 as u64)) as *const u64).read_unaligned();
													v421 = (((v156 as u64)) as *const u64).read_unaligned();
													v422 = ide20462cd7d445ba(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v396, splat64(v420 as u64), splat64(v158 as u64), splat64(v421 as u64), splat(a2 as u32));
													v424 = clt_r(v419, v422);
													v425 = bic_r(v396, v424);
													v426 = bsl_r(v425, splat(4294967295u32 as u32), v419);
													(v345, v346, v347) = (v396, v426, v395);
													continue 'l54;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v350 = bsl_r(v337, splat(4294967295u32 as u32), v336);
									v129 = v350;
									break 'b13;
								}
							} else {
								v129 = v336;
								break 'b13;
							}
						} else {
							v129 = v175;
							break 'b13;
						}
					}
				} else {
					v129 = v150;
					break 'b13;
				}
			} else {
				v129 = splat(v141 as u32);
				break 'b13;
			}
		} else {
			v129 = splat(v24 as u32);
			break 'b13;
		}
	}
	return v129;
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib710c4f73934147c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v29 = add64(a0, splat64(68u64 as u64));
		v30 = lda_u32(v29, v2);
		v32 = clt_r(a1, v30);
		v33 = bic_r(v2, v32);
		v34 = lda_u32(v29, v33);
		v35 = add64(a0, splat64(80u64 as u64));
		v36 = lda_u32(v35, v33);
		v39 = clt_r(a1, add_r(v34, v36));
		v40 = bic_r(v33, v39);
		v42 = bsl_r(v33, bsl_r(v40, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v43 = lda_u32(v29, v2);
		v45 = clt_r(a1, v43);
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			v49 = lda_u32(v29, v46);
			v50 = lda_u32(v35, v46);
			v53 = clt_r(a1, add_r(v49, v50));
			v54 = and_r(v46, v53);
			v55 = bic_r(v46, v53);
			v56 = lda_u32(v29, v54);
			v57 = sub_r(a1, v56);
			v58 = lda_u32(v29, v55);
			v59 = sub_r(a1, v58);
			v60 = lda_u32(v35, v55);
			v63 = bsl_r(v46, bsl_r(v55, sub_r(v59, v60), v57), splat(0u32 as u32));
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = add64(a0, splat64(72u64 as u64));
		v68 = lda_u32(v67, v2);
		v70 = ceq_r(v68, splat(2u32 as u32));
		v71 = bic_r(v2, v70);
		v73 = bsl_r(v71, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
		v74 = lda_u32(v67, v2);
		v76 = ceq_r(v74, splat(2u32 as u32));
		v77 = and_r(v2, v76);
		v78 = bic_r(v2, v76);
		v79 = any(&v77);
		if v79 {
			v82 = lda_u32(add64(a0, splat64(64u64 as u64)), v77);
			v83 = sub_r(v82, v73);
			v85 = clt_r(splat(4096u32 as u32), v83);
			v86 = bic_r(v77, v85);
			v87 = bsl_r(v86, v83, splat(4096u32 as u32));
			v90 = v87;
			break 'b6;
		} else {
			v90 = splat(v9 as u32);
			break 'b6;
		}
	}
	v92 = lda_u32(add64(a0, splat64(64u64 as u64)), v78);
	v93 = bsl_r(v78, v92, v90);
	v94 = R(core::array::from_fn(|r| vshlq_u32(v73.0[r], vdupq_n_s32(-7))));
	v96 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v98 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v104 = add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(a1, v98), v94), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v105 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words1(iota(0)); stj_u32(v2, v42, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v66, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v73, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v93, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, v104, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib72d901280fd4dac(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> i64 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v8: u64;
	let mut v10: i64;
	v0 = k;
	v5 = ic7d0511f8f00e194(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = (cx.fp as u64).wrapping_add(6400);
	i5441522481394be4(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = (cx.fp as u64).wrapping_add(18432);
	core::ptr::copy((v8 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v10 = id67958f6c0eff1ba(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7766ff1b56688d5(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i61f56ccf2b9578df(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7d4c707b7605317(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: bool;
	let mut v23: bool;
	let mut v28: i64;
	let mut v26: i64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: i32;
	let mut v56: i32;
	let mut v61: i32;
	let mut v58: bool;
	let mut v59: i32;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v70: R<1>;
	let mut v71: bool;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = i72f6f69a3b805ec8(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v17)) {
			v23 = false;
			break 'b3;
		} else {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v28 = (0i64 as i64);
					break 'b6;
				} else {
					v26 = id67958f6c0eff1ba(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v16);
					v28 = v26;
					break 'b6;
				}
			}
			'b10: {
				if ((a1 != a2)) {
					(v31, v32, v33) = (a1, v10, v14);
					'l9: loop {
						'b13: {
							v34 = (cx.fp as u64).wrapping_add(9472);
							v35 = (cx.fp as u64).wrapping_add(12032);
							i5441522481394be4(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a0, v31);
							v37 = (cx.fp as u64).wrapping_add(24064);
							core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 80);
							core::ptr::copy((v35 as u64) as *const u8, (v34 as u64) as *mut u8, 80);
							v41 = (((v35.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
							v42 = (cx.fp as u64).wrapping_add(15360);
							core::ptr::copy((v34 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
							v44 = (cx.fp as u64).wrapping_add(15424);
							v45 = ((((v44 as u64)) as *const u8).read_unaligned() != 0);
							if v45 {
								v54 = ifbef13339eddb5cd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v42, a3, a4);
								v56 = (((v54 < (0i64 as i32))) as i32);
								v61 = v56;
								break 'b13;
							} else {
								v58 = ic3ee4e7dc23d6e88(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v42, v28, a4);
								v59 = (v58 as i32);
								v61 = v59;
								break 'b13;
							}
						}
						'b16: {
							if ((v61 != 0)) {
								v64 = orr_r(v32, v3);
								(v67, v68, v69) = (v64, v31, false);
								break 'b16;
							} else {
								(v67, v68, v69) = (v32, v41, v33);
								break 'b16;
							}
						}
						v70 = bic_r(v3, v67);
						v71 = any(&v70);
						if v71 {
							if ((v68 != a2)) {
								(v31, v32, v33) = (v68, v67, v69);
								continue 'l9;
							} else {
								(v47, v48) = (v67, v69);
								break 'b10;
							}
						} else {
							(v47, v48) = (v67, v69);
							break 'b10;
						}
					}
				} else {
					(v47, v48) = (v10, v14);
					break 'b10;
				}
			}
			v49 = bic_r(v3, v47);
			v50 = if any(&v49) { true } else { v48 };
			v23 = v50;
			break 'b3;
		}
	}
	return v23;
}

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7e797c404c0a678(cx: Cx) {
	let mut v1: R<1>;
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
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ibb8becba547b7fca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

