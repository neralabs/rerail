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
pub(super) unsafe fn i548061a81850f967(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v160: u32;
	let mut v164: u32;
	let mut v166: R<1>;
	let mut v169: u32;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v198: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v193: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v215: u64;
	let mut v216: bool;
	let mut v235: R<1>;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v255: u32;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v298: bool;
	let mut v263: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v277: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v333: u32;
	let mut v290: u32;
	let mut v293: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = i409ae13297ac7cd4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = splat(if ((v137 < v133)) { u32::MAX } else { 0 });
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								'b22: {
									v156 = 1200u32.wrapping_add(16u32.wrapping_mul(v137));
									v160 = (((v132.wrapping_add(((v156.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = (((v132.wrapping_add(((v156.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v151, add_r(v138, splat(v160 as u32)), v138);
									v169 = (((v132.wrapping_add(((v156 as u64))) as u64)) as *const u32).read_unaligned();
									v172 = bsl_r(v151, add_r(v139, splat(v160.wrapping_mul(v169) as u32)), v139);
									v173 = (v160 > 0u32);
									if v173 {
										v178 = bsl_r(v151, cgt_r(splat(((v164 & 65535u32)) as u32), v140), splat(if v173 { u32::MAX } else { 0 }));
										v181 = v178;
										break 'b22;
									} else {
										v181 = splat(if v173 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								v182 = v181;
								v183 = and_r(v151, v182);
								v185 = bsl_r(v183, splat(((v164 & 65535u32)) as u32), v140);
								v189 = bsl_r(v151, add_r(v141, splat(v160.wrapping_mul(v164.wrapping_shr(16u32 as u32)) as u32)), v141);
								v190 = bic_r(v151, v125);
								v191 = any(&v190);
								if v191 {
									v193 = v137.wrapping_add(1u32);
									(v136, v137, v138, v139, v140, v141) = (v190, v193, v166, v172, v185, v189);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v189, v166, v172, v185);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v196, v197) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v198 = any(&v196);
							if v198 {
								v221 = clt_r(v197, mul_r(splat(2u32 as u32), v144));
								v222 = and_r(v196, v221);
								v223 = any(&v222);
								if v223 {
									v227 = bsl_r(v222, mul_r(v197, splat(2u32 as u32)), v197);
									v228 = bic_r(v222, v125);
									(v196, v197) = (v228, v227);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v202 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v203 = (!7u32);
						v204 = (v202 & v203);
						v206 = add_r(splat(v204 as u32), mul_r(splat(8u32 as u32), v197));
						v207 = mul_r(splat(4u32 as u32), v145);
						v208 = add_r(v206, v207);
						v211 = and_r(add_r(add_r(v208, v207), splat(7u32 as u32)), splat(v203 as u32));
						v213 = add_r(v211, mul_r(splat(4u32 as u32), v146));
						v215 = (l64(cat_w(v213, R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
						v216 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v215);
						if ((!v216)) {
							return ;
						} else {
							if v127 {
								(v235, v236, v237, v238) = (v126, 0u32, splat(0u32 as u32), v211);
								'l34: loop {
									'b39: {
										v239 = any(&v235);
										if v239 {
											v242 = splat(if ((v236 < v133)) { u32::MAX } else { 0 });
											v243 = and_r(v235, v242);
											v244 = any(&v243);
											if v244 {
												v248 = 1200u32.wrapping_add(16u32.wrapping_mul(v236));
												v250 = v132.wrapping_add(((v248 as u64)));
												v251 = (((v250 as u64)) as *const u32).read_unaligned();
												v255 = (((v132.wrapping_add(((v248.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												(((v250 as u64)) as *mut u32).write_unaligned((words1(v237)[last(&v243)] as u32));
												(v259, v260, v261, v262) = (v243, 0u32, v237, v238);
												'l40: loop {
													'b50: {
														v263 = any(&v259);
														if v263 {
															v271 = splat(if ((v260 < v255)) { u32::MAX } else { 0 });
															v272 = and_r(v259, v271);
															v273 = any(&v272);
															if v273 {
																v277 = add_r(v206, mul_r(splat(4u32 as u32), v261));
																{ let i = words1(v277); stj_u32(v272, v262, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v282 = bsl_r(v272, add_r(v261, splat(1u32 as u32)), v261);
																v285 = bsl_r(v272, add_r(v262, splat(4u32.wrapping_mul(v251) as u32)), v262);
																v286 = bic_r(v272, v125);
																v287 = any(&v286);
																if v287 {
																	v290 = v260.wrapping_add(1u32);
																	(v259, v260, v261, v262) = (v286, v290, v282, v285);
																	continue 'l40;
																} else {
																	(v265, v266) = (v282, v285);
																	break 'b50;
																}
															} else {
																(v265, v266) = (v261, v262);
																break 'b50;
															}
														} else {
															(v265, v266) = (v261, v262);
															break 'b50;
														}
													}
													v267 = bic_r(v243, v125);
													v268 = any(&v267);
													if v268 {
														v293 = v236.wrapping_add(1u32);
														(v235, v236, v237, v238) = (v267, v293, v265, v266);
														continue 'l34;
													} else {
														(v296, v297) = (v126, 0u32);
														break 'b39;
													}
												}
											} else {
												(v296, v297) = (v126, 0u32);
												break 'b39;
											}
										} else {
											(v296, v297) = (v126, 0u32);
											break 'b39;
										}
									}
									'l39: loop {
										'b47: {
											v298 = any(&v296);
											if v298 {
												v319 = clt_r(splat(v297 as u32), mul_r(splat(2u32 as u32), v197));
												v320 = and_r(v296, v319);
												v321 = any(&v320);
												if v321 {
													(((v132.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v297)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v329 = bic_r(v320, v125);
													v330 = any(&v329);
													if v330 {
														v333 = v297.wrapping_add(1u32);
														(v296, v297) = (v329, v333);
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
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v197)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v204);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v206)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v208)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v213)[last(&v126)] as u32));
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

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5498df1a9349ac41(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i325ebcd550c424d7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54afd32fcea5a12d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i16518c53672f6c45(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = i389e0250aa7e1628(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = iee3b11439a19f5e4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u64(v44, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i5ac5ada1e3c7014d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words1(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words1(iota(0)); stj_u64(v107, v39, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54e9e328b6ada337(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 1]);
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v6);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v19, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v19, v35, v18);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v19, v17, v18);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v49, v47);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v6, a1, v5);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55016a757edd750b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = ib2477d7841edcd83(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32(a3, v13, a1);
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
			v24 = i839041b885f018de(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			sta_u64(a2, v21, v24);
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

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i550bd95ef1fea039(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v24 = (a4 as u32);
				v28 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v32 = cne_r(and_r(ne64(v28, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v33 = and_r(v3, v32);
				v34 = bic_r(v3, v32);
				v35 = any(&v33);
				if v35 {
					'b10: {
						v41 = bsl_r(v33, splat(a1 as u32), splat(0u32 as u32));
						if v35 {
							(v47, v48, v49, v50, v51, v52, v53, v54) = (v33, v41, splat64(0u64 as u64), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v58 = lda_u32(add64(a0, cat_w(add_r(v48, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
									v62 = lda_u64(add64(a0, cat_w(add_r(v48, splat(144u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
									v63 = bsl_w(v47, v62, v49);
									v65 = and_r(clt_r(a2, v58), splat(1));
									v72 = cne_r(and_r(and_r(v65, and_r(ne64(v63, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v73 = and_r(v47, v72);
									v74 = bic_r(v47, v72);
									v75 = any(&v73);
									if v75 {
										v85 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v88 = cne_r(and_r(v85, splat(64u32 as u32)), splat(0u32 as u32));
										v89 = and_r(v73, v88);
										v90 = bic_r(v73, v88);
										v92 = bsl_r(v90, v48, bsl_r(v89, splat(v24 as u32), v50));
										v94 = add_r(v92, (lo::<1, 2>(v63)));
										v98 = lda_u64(add64(a0, cat_w(add_r(v48, splat(152u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(160u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v104 = and_r(ne64(v98, splat64(0u64 as u64)), splat(1));
										v108 = and_r(and_r(v104, and_r(clt_r(a2, v102), splat(1))), splat(0xff));
										v110 = add_r(v48, (lo::<1, 2>(v98)));
										v113 = cne_r(v108, splat((0i64 as i32) as u32));
										v114 = and_r(v73, v113);
										v115 = bic_r(v73, v113);
										v117 = bsl_r(v115, v94, bsl_r(v114, v110, v51));
										v118 = bsl_r(v73, v117, v48);
										(v121, v122, v123) = (v118, v92, v117);
										break 'b17;
									} else {
										(v121, v122, v123) = (v48, v50, v51);
										break 'b17;
									}
								}
								v124 = bsl_r(v74, v121, v52);
								v125 = bsl_r(v74, v58, v53);
								v126 = orr_r(v54, v74);
								v127 = bic_r(v47, v126);
								v128 = any(&v127);
								if v128 {
									(v47, v48, v49, v50, v51, v52, v53, v54) = (v127, v121, v63, v122, v123, v124, v125, v126);
									continue 'l9;
								} else {
									(v77, v78) = (v125, v124);
									break 'b10;
								}
							}
						} else {
							(v77, v78) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v35 {
						v132 = sub_r(a2, v77);
						v134 = i3b831aa72e2293f0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, add_r(v78, splat(40u32 as u32)), v132, a3);
						v135 = bsl_w(v33, v134, splat64(0u64 as u64));
						v44 = v135;
						break 'b8;
					} else {
						v44 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v44 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v45 = any(&v34);
			if v45 {
				v141 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v34);
				v142 = sub_r(a2, v141);
				v144 = i3b831aa72e2293f0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, splat(a1.wrapping_add(40u32) as u32), v142, a3);
				v145 = bsl_w(v34, v144, v44);
				v39 = v145;
				break 'b5;
			} else {
				v39 = v44;
				break 'b5;
			}
		} else {
			v37 = i62fdce03765a643c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5540caae06b28a33(cx: Cx) {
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
	i5ec6f8c6bd911ce8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d14f44ebbc9e35(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = ld_u8(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, a1), 1);
		v26 = and_r(v17, ceq_r(v22, splat((43i64 as i32) as u32)));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, add_r(a1, splat(1u32 as u32)), a1);
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d269377f98b990(cx: Cx) {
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
	i8a3515eb8d18a7ab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d3dd2c5b335952(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v42: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = id24a4a32f74b122a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v26 = lda_u64(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lo::<1, 2>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v33 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v2);
			v37 = lo::<1, 2>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = i711105f0e60307fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i564b3c9c7ae72940(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 472);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v1, 472);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 472);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
		v19 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(v18); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 472);
			v35 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v19);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(v50); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = i33d77b187a938a4a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64(v26, v1, v64);
	return ;
}

/// `clif_f17_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i564e56d3998e95f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = id864c69c1d3da8f2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5677407ee40aeb11(cx: Cx) {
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
	i2595cb7e67f4b219(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i568421e80d430aa1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v11: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v69: u32;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u64;
		v14 = (l64(a0)[first(&v5) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, 0u32, splat64(v11 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, splat64(((v39.wrapping_mul(200u32) as u64)) as u64));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v65, v69, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i8042c01ac90228ad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56d05de597c030b2(cx: Cx) {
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
	i9ccb19d58fc9647b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `phase_ixplace`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56ec31132690c7d0(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v7: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v138: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v210: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v162: R<1>;
	v7 = k;
	v28 = fla((cx.fp as u64).wrapping_add(3584), 472);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v7, 472);
	v30 = fla((cx.fp as u64).wrapping_add(3804), 472);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v32 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v33 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v34 = bsl_r(v7, { let w0 = words1(a4); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
	v37 = cge_r(v32, v35);
	v38 = and_r(v7, v37);
	v39 = bic_r(v7, v38);
	v40 = any(&v39);
	if v40 {
		'b7: {
			v42 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v39, a0, v28, v32);
			v43 = lda_u64(a1, v39);
			v48 = lda_u32(add64(v43, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v39);
			v49 = fla((cx.fp as u64).wrapping_add(3588), 472);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 472);
			v52 = cge_r(v32, v50);
			v53 = and_r(v39, v52);
			v54 = any(&v53);
			if v54 {
				'b8: {
					v57 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
					v58 = bsl_r(v53, { let w0 = words1(v48); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v59 = add_r(v42, splat(40u32 as u32));
					v62 = cat_w(and_r(v59, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v65 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v59), 1);
					v69 = lo::<1, 2>(add64(v62, mul64(sx64(v65), splat64((4i64 as i64) as u64))));
					v71 = add_r(v69, mul_r(splat(4u32 as u32), v34));
					v73 = add64(splat64(a0 as u64), cat_w(v71, R([vdupq_n_u32(0); 1])));
					v74 = fla((cx.fp as u64).wrapping_add(3808), 472);
					v75 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 472);
					{ let i = words1(v71); stj_u32(v53, add_r(v75, v58), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v78 = add_r(v42, splat(72u32 as u32));
					v79 = add_r(v78, splat(4u32 as u32));
					v82 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v79), 1);
					v84 = cne_r(v82, splat(0u32 as u32));
					v85 = and_r(v53, v84);
					v86 = any(&v85);
					if v86 {
						v95 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v98 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v85, v78), 1);
						v104 = add64(splat64(a0 as u64), cat_w((lo::<1, 2>(add64(v95, mul64(sx64(v98), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v106 = add64(v104, cat_w(v34, R([vdupq_n_u32(0); 1])));
						v107 = add64(v28, splat64(232u64 as u64));
						v108 = add64(v28, splat64(56u64 as u64));
						v109 = cat_w(v32, R([vdupq_n_u32(0); 1]));
						v111 = add64(v108, mul64(v109, splat64(32u64 as u64)));
						v112 = add64(v28, splat64(16u64 as u64));
						v115 = lda_u32(add64(v112, mul64(v109, splat64(4u64 as u64))), v85);
						v116 = i6ff67ad35140e690(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v85, v107, v58, v111, v115);
						sta_u8(v106, v85, and_r(v116, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v121 = add_r(v42, splat(56u32 as u32));
					v122 = add_r(v121, splat(4u32 as u32));
					v125 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v53, v122), 1);
					v126 = cne_r(v125, splat(0u32 as u32));
					v127 = v126;
					v128 = and_r(v53, v127);
					v132 = and_r(v126, ceq_r(and_r(v34, splat(63)), splat(0u32 as u32)));
					v133 = and_r(v53, v132);
					v134 = any(&v133);
					if v134 {
						v138 = cat_w(and_r(v121, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
						v141 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v133, v121), 1);
						v145 = lo::<1, 2>(add64(v138, mul64(sx64(v141), splat64((8i64 as i64) as u64))));
						v148 = add_r(v145, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-6))))));
						v150 = add64(splat64(a0 as u64), cat_w(v148, R([vdupq_n_u32(0); 1])));
						v151 = add64(v28, splat64(232u64 as u64));
						v152 = add64(v28, splat64(56u64 as u64));
						v157 = lda_u32(add64(add64(v152, mul64(cat_w(v32, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), splat64(0u64 as u64)), v133);
						v158 = i668b8d372ddba4d6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v133, v151, v58, v157);
						{ let i = words1(v148); stj_u64(v133, v158, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v162 = orr_r(v38, v53);
				v89 = v162;
				break 'b7;
			} else {
				v89 = v38;
				break 'b7;
			}
		}
		v90 = bic_r(v39, v89);
		v91 = any(&v90);
		if v91 {
			v164 = fla((cx.fp as u64).wrapping_add(21248), 472);
			cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(3584), &v90, 472);
			v166 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v164, v32);
			v167 = add_r(v166, splat(4u32 as u32));
			v170 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v167), 1);
			v172 = cne_r(v170, splat(0u32 as u32));
			v173 = and_r(v90, v172);
			v174 = orr_r(v89, v173);
			v175 = bic_r(v90, v174);
			v176 = any(&v175);
			if v176 {
				v179 = add_r(v42, splat(40u32 as u32));
				v180 = (!3u32);
				v182 = cat_w(and_r(v179, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v185 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v179), 1);
				v189 = lo::<1, 2>(add64(v182, mul64(sx64(v185), splat64((4i64 as i64) as u64))));
				v190 = mul_r(splat(4u32 as u32), v34);
				v191 = add_r(v189, v190);
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 1])));
				v194 = fla((cx.fp as u64).wrapping_add(3808), 472);
				v195 = ld_u32(((cx.fp as u64).wrapping_add(3808)) as *const u8, iota(0), 472);
				v196 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
				{ let i = words1(v191); stj_u32(v175, add_r(v195, bsl_r(v175, { let w0 = words1(v48); let w1 = words1(v196); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v200 = add_r(v42, splat(48u32 as u32));
				v202 = cat_w(and_r(v200, splat(v180 as u32)), R([vdupq_n_u32(0); 1]));
				v205 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v200), 1);
				v210 = add_r((lo::<1, 2>(add64(v202, mul64(sx64(v205), splat64((4i64 as i64) as u64))))), v190);
				v212 = add64(splat64(a0 as u64), cat_w(v210, R([vdupq_n_u32(0); 1])));
				v213 = lda_u64(a1, v175);
				v215 = lda_u32(add64(a1, splat64(20u64 as u64)), v175);
				v220 = lda_u64(add64(v213, cat_w(add_r(v215, mul_r(splat(8u32 as u32), v48)), R([vdupq_n_u32(0); 1]))), v175);
				v222 = lo::<1, 2>(shr64(v220, (32u64 as u32) % 64));
				{ let i = words1(v210); stj_u32(v175, and_r(v222, splat(((!1u32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57636af594f8f1bf(cx: Cx) {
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
	if10aabd6a2f22ab2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `intern_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i579f34afdc9e7edf(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i7e7b7de815b010fd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `wv_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57cdcbc158ee5cce(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = idec82640ec29677c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `order_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i589294d0d15b7be6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v110: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v165: R<2>;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v195: R<1>;
	let mut v202: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v5, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v5, v99);
		v101 = bic_r(v5, v100);
		v102 = any(&v101);
		if v102 {
			v113 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v114 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i65fb317110f90a19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v68, v71);
			v116 = fla((cx.fp as u64).wrapping_add(49152), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(49152), &v101, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v101, 144);
			v120 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v54, v120);
			v122 = fla((cx.fp as u64).wrapping_add(20100), 144);
			v123 = ld_u32(((cx.fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
			v124 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v127 = add_r(v123, mul_r(splat(4u32 as u32), v125));
			v128 = i9cf63458c37a4e4f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v121);
			v131 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v101, v79, 1u32, cat_w(add_r(v127, splat(v128 as u32)), R([vdupq_n_u32(0); 1])));
			v133 = ceq_r(v131, R([vdupq_n_u32(0); 1]));
			v134 = and_r(v101, v133);
			v135 = orr_r(v100, v134);
			v136 = bic_r(v101, v135);
			v137 = any(&v136);
			if v137 {
				'b16: {
					i982950b989a6362f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v121);
					v141 = fla((cx.fp as u64).wrapping_add(29440), 144);
					i65fb317110f90a19(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v136, v54, v68, v71);
					cpyb((cx.fp as u64).wrapping_add(29440), (cx.fp as u64).wrapping_add(49152), &v136, 144);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(29440), &v136, 144);
					v145 = fla((cx.fp as u64).wrapping_add(20084), 144);
					v146 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
					v149 = fla((cx.fp as u64).wrapping_add(20072), 144);
					v150 = ld_u32(((cx.fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
					{ let i = words1(v146); stj_u32(v136, v150, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v152 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v153 = add_r(v152, splat(4u32 as u32));
					v155 = add64(splat64(v121 as u64), cat_w(v153, R([vdupq_n_u32(0); 1])));
					v156 = fla((cx.fp as u64).wrapping_add(20064), 144);
					v157 = ld_u32(((cx.fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
					{ let i = words1(v153); stj_u32(v136, v157, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v137 {
						v161 = 0u32;
						'l15: loop {
							v162 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
							v165 = add64(add64(splat64(v121 as u64), cat_w(v162, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
							v167 = (2u32.wrapping_mul(v161) as u64);
							v168 = add64(v165, splat64(v167 as u64));
							v169 = add64(v113, splat64(80u64 as u64));
							v171 = ((v161 as u64)).wrapping_mul(4u64);
							v173 = ld_u32(((cx.fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v171 as u64))) as *const u8, iota(0), 144);
							{ let i = words1(v162); stj_u16(v136, and_r(v173, splat(0xffff)), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add(8u64).wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v137 {
								v202 = v161.wrapping_add(1u32);
								if v137 {
									if ((v202 < 4u32)) {
										v161 = v202;
										continue 'l15;
									} else {
										break 'b16;
									}
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						}
					} else {
						break 'b16;
					}
				}
				v177 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v178 = add_r(v177, splat(24u32 as u32));
				v180 = add64(splat64(v121 as u64), cat_w(v178, R([vdupq_n_u32(0); 1])));
				v181 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				{ let i = words1(v178); stj_u32(v136, v181, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v183 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
				v184 = add_r(v183, splat(28u32 as u32));
				v186 = add64(splat64(v121 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
				v187 = fla((cx.fp as u64).wrapping_add(20080), 144);
				v188 = ld_u32(((cx.fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
				{ let i = words1(v184); stj_u32(v136, v188, |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v190 = fla((cx.fp as u64).wrapping_add(20096), 144);
				v191 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
				{ let i = words1(v191); stj_u32(v136, splat(64u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v195 = add_r(v191, splat(4u32 as u32));
				{ let i = words1(v195); stj_u32(v136, splat(0u32 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58f06c859c953100(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58f226bca12a07a8(cx: Cx) {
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
	i26ec82502e41e2a3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58f706898198d896(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i006644c263cfd1db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

