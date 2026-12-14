//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i744165482f1b10ff(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v163: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v196: u32;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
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
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v327: u64;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v316: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(41984);
	i9698089b3dd3cd53(cx, fp.wrapping_add(25088), v13, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v13) & 15] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = iaa5f307f01ec3341(cx, fp.wrapping_add(25088), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = id1ba8af78dbc54b1(cx, fp.wrapping_add(25088), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					v125 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v126 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v125);
					v128 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v129 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v128);
					v131 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = (((v126.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v134 = 4u32.wrapping_add(v133);
					v135 = (((v81 as u64)) as *const u32).read_unaligned();
					(v138, v139, v140, v141, v142) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v143 = any(&v138);
							if v143 {
								v150 = splat(if ((v139 < v131)) { u32::MAX } else { 0 });
								v151 = and_r(v138, v150);
								v152 = any(&v151);
								if v152 {
									'b24: {
										v156 = (((v129.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v163 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v156.wrapping_mul(v139).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v166 = splat(if ((v163.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
										v167 = and_r(v151, v166);
										v168 = bic_r(v151, v167);
										v169 = bic_r(v168, v119);
										v170 = any(&v169);
										if v170 {
											v173 = i8a4b5a7b27968ef8(cx, fp.wrapping_add(25088), v169, v126, v129, v139, v135);
											if v173 {
												v184 = bsl_r(v169, add_r(v140, splat(((v163 & 268435455u32)) as u32)), v140);
												(v176, v177, v178) = (v184, v141, v142);
												break 'b24;
											} else {
												v188 = bsl_r(v169, add_r(v141, splat(((v163 & 268435455u32)) as u32)), v141);
												v190 = bsl_r(v169, add_r(v142, splat(1u32 as u32)), v142);
												(v176, v177, v178) = (v140, v188, v190);
												break 'b24;
											}
										} else {
											(v176, v177, v178) = (v140, v141, v142);
											break 'b24;
										}
									}
									v179 = bic_r(v151, v119);
									v180 = any(&v179);
									if v180 {
										v192 = v139.wrapping_add(1u32);
										(v138, v139, v140, v141, v142) = (v179, v192, v176, v177, v178);
										continue 'l12;
									} else {
										(v145, v146, v147) = (v177, v176, v178);
										break 'b17;
									}
								} else {
									(v145, v146, v147) = (v141, v140, v142);
									break 'b17;
								}
							} else {
								(v145, v146, v147) = (v141, v140, v142);
								break 'b17;
							}
						}
						if v121 {
							'b29: {
								v196 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v196 != 0u32)) {
									v207 = 0u32;
									break 'b29;
								} else {
									v202 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v203 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v202);
									v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v207 = v205;
									break 'b29;
								}
							}
							v208 = v78.wrapping_add(28u64);
							v209 = (((v208 as u64)) as *const u32).read_unaligned();
							v210 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v209);
							v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v213 = 4u32.wrapping_mul(v134);
							v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v145))), R([vdupq_n_u32(0); 1])))[first(&v120) & 15] as u64);
							v219 = i5f240ef7425503f3(cx, fp.wrapping_add(25088), v120, v89, 4u32, v218);
							if ((!v219)) {
								return ;
							} else {
								if v121 {
									v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v146))), R([vdupq_n_u32(0); 1])))[first(&v120) & 15] as u64);
									v229 = i5f240ef7425503f3(cx, fp.wrapping_add(25088), v120, v89, 7u32, v228);
									if ((!v229)) {
										return ;
									} else {
										if v121 {
											v236 = (((v78.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v237 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v236);
											i3cbb464944207e4e(cx, fp.wrapping_add(25088), v120, v126, v129, v237, v131, v135, 2u32);
											v240 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v241 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v240);
											v242 = (((v208 as u64)) as *const u32).read_unaligned();
											v243 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v242);
											v245 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v246 = i69bb0c54529c180e(cx, fp.wrapping_add(25088), v120, v63, v245);
											(v249, v250, v251, v252) = (v120, 0u32, splat(v212 as u32), splat(v207 as u32));
											'l38: loop {
												'b43: {
													v253 = any(&v249);
													if v253 {
														v259 = splat(if ((v250 < v131)) { u32::MAX } else { 0 });
														v260 = and_r(v249, v259);
														v261 = any(&v260);
														if v261 {
															'b50: {
																v264 = v129.wrapping_add(324u64);
																v265 = (((v264 as u64)) as *const u32).read_unaligned();
																v272 = (((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 2u32)) { u32::MAX } else { 0 });
																v276 = and_r(v260, v275);
																v277 = bic_r(v260, v276);
																v278 = bic_r(v277, v119);
																v279 = any(&v278);
																if v279 {
																	v282 = i8a4b5a7b27968ef8(cx, fp.wrapping_add(25088), v278, v126, v129, v250, v135);
																	if v282 {
																		v290 = (((v264 as u64)) as *const u32).read_unaligned();
																		v296 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v296 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v251))[last(&v278)] as u32));
																		v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																		(v285, v286) = (v301, v252);
																		break 'b50;
																	} else {
																		v303 = (((v264 as u64)) as *const u32).read_unaligned();
																		v309 = v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																		(((v309 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v252))[last(&v278)] as u32));
																		v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																		(v285, v286) = (v251, v314);
																		break 'b50;
																	}
																} else {
																	(v285, v286) = (v251, v252);
																	break 'b50;
																}
															}
															v287 = bic_r(v260, v119);
															v288 = any(&v287);
															if v288 {
																v316 = v250.wrapping_add(1u32);
																(v249, v250, v251, v252) = (v287, v316, v285, v286);
																continue 'l38;
															} else {
																(v255, v256) = (v286, v285);
																break 'b43;
															}
														} else {
															(v255, v256) = (v252, v251);
															break 'b43;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b43;
													}
												}
												if v121 {
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v255)[last(&v120)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v120)] as u32));
													(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
													v327 = v246.wrapping_add(336u64);
													v328 = cat_w(v147, R([vdupq_n_u32(0); 1]));
													v329 = (((v327 as u64)) as *const u64).read_unaligned();
													(((v327 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v329 as u64), v328))[last(&v120)] as u64));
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
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7442fca12e26f9d7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v52: u32;
	let mut v50: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i1c9e7a3b96f93dcf(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i3f3bdbd4039de31e(cx, fp.wrapping_add(32768), v3, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v3, a0, v25);
		v28 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v29 = i69bb0c54529c180e(cx, fp.wrapping_add(32768), v3, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i20dd00b5b46c757e(cx, fp.wrapping_add(32768), v3, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v52 = 0u32;
			break 'b3;
		} else {
			v50 = v42.wrapping_mul(v40);
			v52 = v50;
			break 'b3;
		}
	}
	return v52;
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i744b53a72250da99(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v25: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: u32;
	let mut v70: bool;
	let mut v86: u32;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v199: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v245: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: bool;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v274: u32;
	let mut v282: u32;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v286: R<2>;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v304: u32;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	v25 = k;
	v51 = (l64(a0)[first(&v25) & 15] as u64);
	v53 = eq64(a0, splat64(v51 as u64));
	v54 = bic_r(v25, v53);
	v55 = (l64(a2)[first(&v25) & 15] as u64);
	v57 = eq64(a2, splat64(v55 as u64));
	v58 = bic_r(v25, v57);
	v59 = orr_r(v54, v58);
	v60 = any(&v59);
	if v60 {
		v65 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v65 as u64)).wrapping_mul(4u64)) as u64)), v25, splat(0u32 as u32));
				v70 = any(&v25);
				if v70 {
					v86 = v65.wrapping_add(1u32);
					if v70 {
						if ((v86 < 35u32)) {
							v65 = v86;
							continue 'l3;
						} else {
							v72 = v86;
							break 'b8;
						}
					} else {
						v72 = v86;
						break 'b8;
					}
				} else {
					v72 = v65;
					break 'b8;
				}
			}
			v73 = add64(a2, splat64(136u64 as u64));
			v75 = lt64(splat64(4294967295u64 as u64), a1);
			v76 = bic_r(v25, v75);
			sta_u32(v73, v25, (lo::<1, 2>(bsl_w(v76, a1, splat64(4294967295u64 as u64)))));
			v81 = lt64(a1, splat64(128u64 as u64));
			v82 = and_r(v25, v81);
			v83 = bic_r(v25, v82);
			v84 = any(&v83);
			if v84 {
				'b15: {
					v94 = add64(a2, splat64(4u64 as u64));
					v96 = lda_u32(add64(a0, splat64(24u64 as u64)), v83);
					sta_u32(v94, v83, v96);
					sta_u32(add64(a2, splat64(76u64 as u64)), v83, splat(255u32 as u32));
					sta_u32(add64(a2, splat64(80u64 as u64)), v83, splat(14641u32 as u32));
					v102 = add64(a2, splat64(92u64 as u64));
					v104 = lda_u32(add64(a0, splat64(16u64 as u64)), v83);
					sta_u32(v102, v83, v104);
					v106 = add64(a2, splat64(100u64 as u64));
					v108 = lda_u32(add64(a0, splat64(12u64 as u64)), v83);
					sta_u32(v106, v83, add_r(v108, splat(1u32 as u32)));
					v112 = lda_u32(add64(a0, splat64(0u64 as u64)), v83);
					v113 = ceq_r(v112, splat(1414548820u32 as u32));
					v114 = v113;
					v115 = and_r(v83, v114);
					v116 = any(&v115);
					if v116 {
						v120 = lda_u32(add64(a0, splat64(4u64 as u64)), v115);
						v122 = bsl_r(v115, ceq_r(v120, splat(927092801u32 as u32)), v113);
						v125 = v122;
						break 'b15;
					} else {
						v125 = v113;
						break 'b15;
					}
				}
				'b20: {
					v126 = v125;
					v127 = and_r(v83, v126);
					v128 = bic_r(v83, v126);
					v129 = any(&v127);
					if v129 {
						v132 = lda_u32(add64(a0, splat64(60u64 as u64)), v127);
						v133 = ceq_r(v132, splat(1u32 as u32));
						v134 = and_r(v133, splat(1));
						sta_u32(add64(a2, splat64(12u64 as u64)), v127, splat(17u32 as u32));
						v137 = add64(a2, splat64(20u64 as u64));
						v139 = lda_u32(add64(a0, splat64(32u64 as u64)), v127);
						sta_u32(v137, v127, v139);
						v141 = add64(a2, splat64(24u64 as u64));
						v143 = lda_u32(add64(a0, splat64(36u64 as u64)), v127);
						sta_u32(v141, v127, v143);
						v145 = add64(a2, splat64(28u64 as u64));
						v147 = lda_u32(add64(a0, splat64(56u64 as u64)), v127);
						sta_u32(v145, v127, v147);
						sta_u32(add64(a2, splat64(32u64 as u64)), v127, v134);
						v151 = add64(a2, splat64(36u64 as u64));
						v153 = lda_u32(add64(a0, splat64(64u64 as u64)), v127);
						sta_u32(v151, v127, v153);
						v155 = add64(a2, splat64(40u64 as u64));
						v156 = v133;
						v157 = bic_r(v127, v156);
						sta_u32(v155, v127, bsl_r(v157, splat(15u32 as u32), splat(12u32 as u32)));
						v160 = add64(a2, splat64(44u64 as u64));
						sta_u32(v160, v127, bsl_r(v157, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
						v163 = add64(a2, splat64(96u64 as u64));
						v165 = lda_u32(add64(a0, splat64(40u64 as u64)), v127);
						sta_u32(v163, v127, v165);
						v168 = lda_u32(add64(a0, splat64(48u64 as u64)), v127);
						v169 = bsl_r(v127, v168, splat(v72 as u32));
						v170 = lda_u32(v137, v127);
						v171 = cgt_r(v170, v169);
						v172 = v171;
						v173 = bic_r(v127, v172);
						v174 = lda_u32(v141, v173);
						v176 = orr_r(v171, cgt_r(v174, v169));
						v177 = v176;
						v178 = bic_r(v127, v177);
						v179 = lda_u32(v145, v178);
						v181 = orr_r(v176, cgt_r(v179, v169));
						v182 = v181;
						v183 = bic_r(v127, v182);
						v184 = lda_u32(v151, v183);
						v186 = orr_r(v181, cgt_r(v184, v169));
						v187 = v186;
						v188 = bic_r(v127, v187);
						v189 = lda_u32(v163, v188);
						v192 = orr_r(v186, cgt_r(v189, v169));
						v193 = and_r(v127, v192);
						v194 = any(&v193);
						if v194 {
							sta_u32(v94, v193, splat(0u32 as u32));
							v202 = orr_r(v82, v193);
							(v197, v198) = (v202, v169);
							break 'b20;
						} else {
							(v197, v198) = (v82, v169);
							break 'b20;
						}
					} else {
						(v197, v198) = (v82, splat(v72 as u32));
						break 'b20;
					}
				}
				'b25: {
					v199 = any(&v128);
					if v199 {
						'b27: {
							v206 = lda_u8(add64(a0, splat64(36u64 as u64)), v128);
							v207 = v206;
							v209 = lda_u8(add64(a0, splat64(37u64 as u64)), v128);
							v210 = v209;
							v212 = lda_u8(add64(a0, splat64(38u64 as u64)), v128);
							v213 = v212;
							v215 = orr_r(v207, R([{ let r = 0usize; vshlq_u32(v210.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]));
							v217 = orr_r(v215, R([{ let r = 0usize; vshlq_u32(v213.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
							v219 = lda_u8(add64(a0, splat64(10u64 as u64)), v128);
							v222 = orr_r(v217, R([{ let r = 0usize; vshlq_u32(v219.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]));
							if v199 {
								(v229, v230, v231) = (v128, 0u32, v222);
								'l26: loop {
									v235 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v230) as u64)) as u64)), v229);
									v236 = v235;
									v238 = 16u32.wrapping_add(4u32.wrapping_mul(v230));
									v241 = bsl_r(v229, orr_r(v231, R([{ let r = 0usize; vshlq_u32(v236.0[r], vdupq_n_s32((((v238 as u32) % 32) as i32))) }])), v231);
									v242 = bic_r(v229, v197);
									v243 = any(&v242);
									if v243 {
										v274 = v230.wrapping_add(1u32);
										if v243 {
											if ((v274 < 4u32)) {
												(v229, v230, v231) = (v242, v274, v241);
												continue 'l26;
											} else {
												v245 = v241;
												break 'b27;
											}
										} else {
											v245 = v241;
											break 'b27;
										}
									} else {
										v245 = v241;
										break 'b27;
									}
								}
							} else {
								v245 = v222;
								break 'b27;
							}
						}
						'b39: {
							v246 = bic_r(v128, v197);
							sta_u32(add64(a2, splat64(12u64 as u64)), v246, splat(16u32 as u32));
							sta_u32(add64(a2, splat64(16u64 as u64)), v246, v245);
							v251 = add64(a2, splat64(20u64 as u64));
							v253 = lda_u32(add64(a0, splat64(44u64 as u64)), v246);
							sta_u32(v251, v246, v253);
							sta_u32(add64(a2, splat64(24u64 as u64)), v246, splat(1u32 as u32));
							v257 = add64(a2, splat64(28u64 as u64));
							v258 = add_r(splat(1u32 as u32), v207);
							sta_u32(v257, v246, v258);
							v260 = add64(a2, splat64(32u64 as u64));
							v261 = add_r(v258, v210);
							sta_u32(v260, v246, v261);
							v263 = add64(a2, splat64(36u64 as u64));
							sta_u32(v263, v246, add_r(v261, v213));
							v266 = add64(a2, splat64(40u64 as u64));
							v268 = lda_u32(add64(a0, splat64(40u64 as u64)), v246);
							sta_u32(v266, v246, v268);
							v270 = any(&v246);
							if v270 {
								v282 = 0u32;
								'l38: loop {
									v286 = add64(a2, splat64((((11u32.wrapping_add(v282) as u64)).wrapping_mul(4u64)) as u64));
									v291 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v282)) as u64)) as u64)), v246);
									sta_u32(v286, v246, v291);
									if v270 {
										v304 = v282.wrapping_add(1u32);
										if v270 {
											if ((v304 < 8u32)) {
												v282 = v304;
												continue 'l38;
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								}
							} else {
								break 'b39;
							}
						}
						v294 = add64(a2, splat64(96u64 as u64));
						v296 = lda_u32(add64(a0, splat64(80u64 as u64)), v246);
						sta_u32(v294, v246, v296);
						v299 = lda_u32(add64(a0, splat64(84u64 as u64)), v246);
						v300 = bsl_r(v246, v299, v198);
						v225 = v300;
						break 'b25;
					} else {
						v225 = v198;
						break 'b25;
					}
				}
				v226 = bic_r(v83, v197);
				v227 = any(&v226);
				if v227 {
					'b40: {
						v312 = cat_w(v225, R([vdupq_n_u32(0); 1]));
						v314 = lt64(a1, v312);
						v315 = and_r(v226, v314);
						v316 = any(&v315);
						if v316 {
							sta_u32(v94, v315, splat(0u32 as u32));
							v320 = orr_r(v197, v315);
							v323 = v320;
							break 'b40;
						} else {
							v323 = v197;
							break 'b40;
						}
					}
					v324 = bic_r(v226, v323);
					v325 = any(&v324);
					if v325 {
						v327 = add64(v312, splat64(7u64 as u64));
						v329 = and_r(v327, splat64(((!7u64)) as u64));
						v330 = add64(a2, splat64(120u64 as u64));
						v331 = lt64(v312, a1);
						v334 = and_r(v331, ge64(splat64(4294967295u64 as u64), v329));
						v335 = bic_r(v324, v334);
						sta_u32(v330, v324, bsl_r(v335, splat(0u32 as u32), (lo::<1, 2>(v329))));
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
	} else {
		i3a84c455caf620ff(cx, fp.wrapping_add(0), v25, v51, a1, v55);
		return ;
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74cc143bd087a332(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
						v71 = orr_r(v66, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))) }]));
					v92 = orr_r(v87, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
					v97 = orr_r(v92, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74e50faf6b9bfec3(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ia29b40796d438a5f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74f3bb3d9c3b3734(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v23 = add_r(splat(v21 as u32), mul_r(splat(8u32 as u32), a1));
	v26 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v23), 1);
	return v26;
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i753cb16e7f4f7f5a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v117: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: u32;
	let mut v139: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: bool;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v166: u32;
	let mut v167: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v363: u32;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: u32;
	let mut v369: u32;
	let mut v371: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v376: u32;
	let mut v377: u64;
	let mut v379: u64;
	let mut v381: u32;
	let mut v382: bool;
	let mut v386: u32;
	let mut v387: bool;
	let mut v390: bool;
	let mut v193: u64;
	let mut v194: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v394: u32;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v208: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v233: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v239: u32;
	let mut v240: u64;
	let mut v242: u32;
	let mut v243: bool;
	let mut v288: u32;
	let mut v247: u32;
	let mut v249: u32;
	let mut v253: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v309: R<1>;
	let mut v258: u32;
	let mut v261: u32;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v314: u64;
	let mut v315: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v319: u64;
	let mut v320: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v333: u64;
	let mut v330: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v331: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: u32;
	let mut v352: R<1>;
	let mut v357: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(40960);
	i9698089b3dd3cd53(cx, fp.wrapping_add(24064), v19, v76.wrapping_sub(v77));
	v80 = fla((fp as u64).wrapping_add(7936), 176);
	v81 = (l64(v80)[first(&v19) & 15] as u64);
	core::ptr::copy((v81 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v83 = iaa5f307f01ec3341(cx, fp.wrapping_add(24064), v19, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = id1ba8af78dbc54b1(cx, fp.wrapping_add(24064), v19, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v74) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v103 = v102.wrapping_add(360u64);
			v104 = (((v103 as u64)) as *const u32).read_unaligned();
			v105 = (v104 != 0u32);
			if v105 {
				v112 = v105;
				break 'b5;
			} else {
				v109 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v110 = (v109 != 0u32);
				v112 = v110;
				break 'b5;
			}
		}
		if v112 {
			return ;
		} else {
			v117 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v122 = (((v101.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v124 = cge_r(v117, splat(v122 as u32));
			v125 = and_r(v19, v124);
			v126 = bic_r(v19, v125);
			v127 = any(&v126);
			if v127 {
				v130 = cne_r(v117, splat(0u32 as u32));
				v131 = and_r(v126, v130);
				v132 = orr_r(v125, v131);
				v133 = bic_r(v126, v132);
				v134 = any(&v133);
				if v134 {
					'b20: {
						'b19: {
							'b14: {
								v138 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v139 = (((v94 as u64)) as *const u32).read_unaligned();
								if ((v139 == 4u32)) {
									break 'b14;
								} else {
									if ((v139 == 3u32)) {
										break 'b14;
									} else {
										break 'b19;
									}
								}
							}
							v147 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v148 = i69bb0c54529c180e(cx, fp.wrapping_add(24064), v133, v76, v147);
							v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v154 = i5f240ef7425503f3(cx, fp.wrapping_add(24064), v133, v102, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v150)) as u64)));
							if ((!v154)) {
								break 'b20;
							} else {
								if v134 {
									v166 = (((v91.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v167 = i69bb0c54529c180e(cx, fp.wrapping_add(24064), v133, v76, v166);
									(((v167.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
									if ((v139 == 3u32)) {
										break 'b20;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						}
						if v134 {
							v176 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v177 = i69bb0c54529c180e(cx, fp.wrapping_add(24064), v133, v76, v176);
							v179 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v180 = i69bb0c54529c180e(cx, fp.wrapping_add(24064), v133, v76, v179);
							v181 = v180.wrapping_add(352u64);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							if ((v182 == 0u32)) {
								break 'b20;
							} else {
								v187 = v180.wrapping_add(356u64);
								v188 = (((v187 as u64)) as *const u32).read_unaligned();
								if ((v188 != 0u32)) {
									break 'b20;
								} else {
									if v134 {
										v193 = v180.wrapping_add(324u64);
										v194 = (((v193 as u64)) as *const u32).read_unaligned();
										if ((v194 != 0u32)) {
											(((v187 as u64)) as *mut u32).write_unaligned(1u32);
											break 'b20;
										} else {
											if v134 {
												'b47: {
													if v134 {
														(v203, v204, v205, v206) = (v133, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														'l46: loop {
															'b52: {
																v208 = v138.wrapping_mul(8u32).wrapping_add(v204);
																v210 = (((base_on(&v203, (v177.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																v216 = (((base_on(&v203, (v177.wrapping_add(((v210.wrapping_add(128u32.wrapping_mul(v208)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((!((v216 != 0u32)))) {
																	(v227, v228) = (v205, v206);
																	break 'b52;
																} else {
																	v233 = any(&v203);
																	if v233 {
																		'b67: {
																			v239 = (((v91.wrapping_add((((2u32.wrapping_add(v204) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v240 = i69bb0c54529c180e(cx, fp.wrapping_add(24064), v203, v76, v239);
																			v242 = (((v240.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																			v243 = (v242 == 810440018u32);
																			if v243 {
																				v247 = (((v240.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																				v249 = (((v240.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																				if ((v247 < v249)) {
																					v253 = v247;
																					break 'b67;
																				} else {
																					v253 = v249;
																					break 'b67;
																				}
																			} else {
																				v253 = 0u32;
																				break 'b67;
																			}
																		}
																		'b75: {
																			if v243 {
																				v258 = (((v240.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																				v261 = v258;
																				break 'b75;
																			} else {
																				v261 = 0u32;
																				break 'b75;
																			}
																		}
																		'b82: {
																			v263 = 384u32.wrapping_add(8u32.wrapping_mul(v204));
																			v266 = v180.wrapping_add(((v263.wrapping_add(4u32) as u64)));
																			v267 = (((v266 as u64)) as *const u32).read_unaligned();
																			if ((v261 > 0u32)) {
																				v270 = bsl_r(v203, splat(if true { u32::MAX } else { 0 }), v205);
																				v273 = v270;
																				break 'b82;
																			} else {
																				v273 = v205;
																				break 'b82;
																			}
																		}
																		'b91: {
																			if ((v253 > v267)) {
																				v276 = bsl_r(v203, splat(if true { u32::MAX } else { 0 }), v206);
																				v279 = v276;
																				break 'b91;
																			} else {
																				v279 = v206;
																				break 'b91;
																			}
																		}
																		if ((v139 == 2u32)) {
																			(((v180.wrapping_add(((v263 as u64))) as u64)) as *mut u32).write_unaligned(v267);
																			(((v266 as u64)) as *mut u32).write_unaligned(v253);
																			(v227, v228) = (v273, v279);
																			break 'b52;
																		} else {
																			(v227, v228) = (v273, v279);
																			break 'b52;
																		}
																	} else {
																		(v227, v228) = (v205, v206);
																		break 'b52;
																	}
																}
															}
															v229 = bic_r(v203, v132);
															v230 = any(&v229);
															if v230 {
																v288 = v204.wrapping_add(1u32);
																if v230 {
																	if ((v288 < 8u32)) {
																		(v203, v204, v205, v206) = (v229, v288, v227, v228);
																		continue 'l46;
																	} else {
																		(v220, v221) = (v227, v228);
																		break 'b47;
																	}
																} else {
																	(v220, v221) = (v227, v228);
																	break 'b47;
																}
															} else {
																(v220, v221) = (v227, v228);
																break 'b47;
															}
														}
													} else {
														(v220, v221) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														break 'b47;
													}
												}
												v222 = bic_r(v133, v132);
												v223 = any(&v222);
												if v223 {
													if ((v139 == 2u32)) {
														break 'b20;
													} else {
														if v223 {
															'b74: {
																v301 = v220;
																v302 = and_r(v222, v301);
																v303 = any(&v302);
																if v303 {
																	(((v187 as u64)) as *mut u32).write_unaligned(2u32);
																	v309 = v302;
																	break 'b74;
																} else {
																	v309 = v50;
																	break 'b74;
																}
															}
															v310 = bic_r(v222, v309);
															v311 = bic_r(v310, v132);
															v312 = any(&v311);
															if v312 {
																'b89: {
																	v314 = v180.wrapping_add(364u64);
																	v315 = (((v314 as u64)) as *const u32).read_unaligned();
																	if ((v315 == 1u32)) {
																		v319 = v180.wrapping_add(372u64);
																		v320 = (((v319 as u64)) as *const u32).read_unaligned();
																		(((v319 as u64)) as *mut u32).write_unaligned(0u32);
																		if ((v320 != 0u32)) {
																			v333 = v180.wrapping_add(368u64);
																			(((v333 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v320));
																			v330 = v311;
																			break 'b89;
																		} else {
																			(((v314 as u64)) as *mut u32).write_unaligned(2u32);
																			v330 = v311;
																			break 'b89;
																		}
																	} else {
																		'b90: {
																			(((v314 as u64)) as *mut u32).write_unaligned(0u32);
																			v326 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
																			v327 = and_r(v311, v326);
																			v328 = any(&v327);
																			if v328 {
																				(((v187 as u64)) as *mut u32).write_unaligned(1u32);
																				v340 = orr_r(v309, v327);
																				v343 = v340;
																				break 'b90;
																			} else {
																				v343 = v309;
																				break 'b90;
																			}
																		}
																		v344 = bic_r(v311, v343);
																		v345 = bic_r(v344, v132);
																		v330 = v345;
																		break 'b89;
																	}
																}
																v331 = any(&v330);
																if v331 {
																	v347 = (((v181 as u64)) as *const u32).read_unaligned();
																	if ((v347 >= 1024u32)) {
																		(((v187 as u64)) as *mut u32).write_unaligned(1u32);
																		{ let mut b = bits(&v330); if b != 0 { let a = [(v193 as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																		(((v103 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																		break 'b20;
																	} else {
																		if v331 {
																			v357 = (((v181 as u64)) as *const u32).read_unaligned();
																			(((v181 as u64)) as *mut u32).write_unaligned(v357.wrapping_add(1u32));
																			break 'b20;
																		} else {
																			break 'b20;
																		}
																	}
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
												} else {
													break 'b20;
												}
											} else {
												break 'b20;
											}
										}
									} else {
										break 'b20;
									}
								}
							}
						} else {
							break 'b20;
						}
					}
					v143 = bic_r(v133, v132);
					v144 = any(&v143);
					if v144 {
						v363 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v364 = i69bb0c54529c180e(cx, fp.wrapping_add(24064), v143, v76, v363);
						v366 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v368 = 320u32.wrapping_add(4u32.wrapping_mul(v366));
						v369 = v368.wrapping_add(4u32);
						v371 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						if ((v369 <= v371)) {
							'b39: {
								v376 = (((v91.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v377 = i69bb0c54529c180e(cx, fp.wrapping_add(24064), v143, v76, v376);
								v379 = v377.wrapping_add(((v368 as u64)));
								v381 = (((v364.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v382 = (v381 != 0u32);
								if v382 {
									v386 = (((v364.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									v387 = (v386 == 0u32);
									v390 = v387;
									break 'b39;
								} else {
									v390 = v382;
									break 'b39;
								}
							}
							v391 = splat(if v390 { u32::MAX } else { 0 });
							v392 = bic_r(v143, v391);
							v394 = (words1(bsl_r(v392, splat(0u32 as u32), splat(1u32 as u32)))[first(&v143) & 15] as u32);
							(((v379 as u64)) as *mut u32).write_unaligned(v394);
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
		}
	}
}

/// `k0_pass_keep_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75e6fd43c0b4b2fb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i571859cd51cc5c5d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75e9ca50dd6c4d39(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v146: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v149: bool;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v151: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v125: R<1>;
	let mut v156: u64;
	let mut v206: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v210: u64;
	let mut v212: u64;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v174: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v242: u32;
	let mut v325: u64;
	let mut v327: R<1>;
	let mut v191: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v248: u8;
	let mut v250: bool;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v331: R<2>;
	let mut v332: u64;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: u64;
	let mut v344: R<1>;
	let mut v261: R<1>;
	let mut v267: R<1>;
	let mut v265: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: u64;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u64;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: R<1>;
	let mut v297: u64;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v304: R<1>;
	let mut v307: u64;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v314: R<1>;
	let mut v317: u32;
	v16 = k;
	v20 = R([vdupq_n_u32(0); 1]);
	v38 = i7bd56b3b7cff4068(cx, fp.wrapping_add(5120), v16, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	v48 = ((v44 as u64)).wrapping_add(1u64);
	(v50, v51, v52, v53, v54, v55) = (v16, splat64(0u64 as u64), v46, splat(if false { u32::MAX } else { 0 }), v20, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v56 = any(&v50);
			if v56 {
				v71 = lt64(v51, splat64(v48 as u64));
				v72 = and_r(v50, v71);
				v73 = any(&v72);
				if v73 {
					'b11: {
						v78 = add64(splat64(v42 as u64), mul64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v79 = { let mut b = bits(&v72); let mut o = [0; 16]; if b != 0 { let _ix = words1(v52); let _ab: u64 = 0u64.wrapping_add((v42 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v81 = ceq_r(v79, splat(0u32 as u32));
						v82 = and_r(v72, v81);
						v83 = any(&v82);
						if v83 {
							v87 = { let mut b = bits(&v82); let mut o = [0; 16]; if b != 0 { let _ix = words1(v52); let _ab: u64 = 0u64.wrapping_add((v42 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							v88 = bsl_r(v82, v87, v79);
							v90 = ceq_r(v88, splat(0u32 as u32));
							v91 = and_r(v82, v90);
							v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v53);
							v93 = orr_r(v54, v91);
							v94 = bic_r(v82, v93);
							v95 = ceq_r(v88, splat(4294967295u32 as u32));
							v98 = and_r(v95, clt_r(v55, splat(64u32 as u32)));
							v99 = and_r(v94, v98);
							v101 = bsl_r(v99, add_r(v55, splat(1u32 as u32)), v55);
							(v104, v105, v106, v107, v108) = (v93, v99, v88, v101, v92);
							break 'b11;
						} else {
							(v104, v105, v106, v107, v108) = (v54, v20, v79, v55, v53);
							break 'b11;
						}
					}
					'b23: {
						v109 = bic_r(v72, v104);
						v110 = bic_r(v109, v105);
						v111 = any(&v110);
						if v111 {
							'b27: {
								v113 = cne_r(v106, splat(0u32 as u32));
								v115 = and_r(v113, cne_r(v106, splat(4294967295u32 as u32)));
								v116 = v115;
								v117 = and_r(v110, v116);
								v118 = any(&v117);
								if v118 {
									v128 = i44d501b610e23bfc(cx, fp.wrapping_add(5120), v117, a0, sub_r(v106, splat(1u32 as u32)), a1);
									v129 = bsl_r(v117, v128, v115);
									v132 = v129;
									break 'b27;
								} else {
									v132 = v115;
									break 'b27;
								}
							}
							v133 = v132;
							v134 = and_r(v110, v133);
							v135 = orr_r(v104, v134);
							v136 = bic_r(v110, v135);
							v137 = bic_r(v136, v105);
							v140 = bsl_r(v137, and_r(add_r(v52, splat(1u32 as u32)), splat(v44 as u32)), v52);
							v142 = bsl_w(v137, add64(v51, splat64(1u64 as u64)), v51);
							v143 = bsl_r(v137, splat(0u32 as u32), v107);
							(v121, v122, v123, v124) = (v135, v142, v140, v143);
							break 'b23;
						} else {
							(v121, v122, v123, v124) = (v104, v51, v52, v107);
							break 'b23;
						}
					}
					v125 = bic_r(v72, v121);
					(v50, v51, v52, v53, v54, v55) = (v125, v122, v123, v108, v121, v124);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b14: {
			v59 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
			v61 = mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
			sta_u32_o(add64(splat64(a0 as u64), add64(splat64(v59 as u64), v61)), v16, v52);
			v66 = v53;
			v67 = and_r(v16, v66);
			v68 = any(&v67);
			if v68 {
				v146 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
				if v68 {
					if ((0u32 < v146)) {
						v151 = 0u32;
						'l24: loop {
							'b33: {
								v156 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v151)) as u64))) as u64)) as *const u64).read_unaligned();
								if ((v156 == 0u64)) {
									break 'b33;
								} else {
									if v68 {
										v168 = a0.wrapping_add(((v156 as u64)));
										v169 = i8826a290274a605c(cx, fp.wrapping_add(5120), v67, a0, a1, v151);
										v174 = and_r((lo::<1, 2>(shr64(mul64(v169, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
										v177 = add64(splat64(v168 as u64), mul64(cat_w(v174, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v179 = { let mut b = bits(&v67); let mut o = [0; 16]; if b != 0 { let _ix = words1(v174); let _ab: u64 = 0u64.wrapping_add((v168 as u64)); let xs = words1(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										sta_u32(add64(splat64(a0 as u64), add64(splat64(v156.wrapping_add(4u64.wrapping_mul(v48)).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v61)), v67, v179);
										break 'b33;
									} else {
										break 'b33;
									}
								}
							}
							if v68 {
								v191 = v151.wrapping_add(1u32);
								if v68 {
									if ((v191 < v146)) {
										v151 = v191;
										continue 'l24;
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
		v149 = any(&v16);
		if v149 {
			'b32: {
				v200 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
				v201 = and_r(v16, v200);
				v202 = any(&v201);
				if v202 {
					v206 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v202 {
						if ((0u32 < v206)) {
							v242 = 0u32;
							'l42: loop {
								'b50: {
									v243 = ia3d6463adae6f619(cx, fp.wrapping_add(5120), v201, splat64(a0 as u64), a1, splat(v242 as u32));
									v244 = v243;
									v248 = (((a0.wrapping_add(((376u32.wrapping_add(v242) as u64))) as u64)) as *const u8).read_unaligned();
									v250 = (((v248 as u32)) == 1u32);
									v251 = v244;
									v253 = eor_r(v251, splat64(9223372036854775808u64 as u64));
									if v250 {
										v261 = lo::<1, 2>(v253);
										v267 = v261;
										break 'b50;
									} else {
										v265 = eor_r(((lo::<1, 2>(v251))), splat(2147483648u32 as u32));
										v267 = v265;
										break 'b50;
									}
								}
								'b53: {
									if v250 {
										v270 = lo::<1, 2>(shr64(v253, (32u64 as u32) % 64));
										v273 = v270;
										break 'b53;
									} else {
										v273 = splat(0u32 as u32);
										break 'b53;
									}
								}
								'b56: {
									v274 = a0.wrapping_add(776u64);
									v277 = v274.wrapping_add(((16u32.wrapping_mul(v242) as u64)));
									v278 = { let mut b = bits(&v201); let mut o = [0; 16]; if b != 0 { let a = [(v277 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v280 = clt_r(v267, v278);
									v281 = and_r(v201, v280);
									v282 = any(&v281);
									if v282 {
										{ let b = bits(&v281); let xs = words1(v267); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
										break 'b56;
									} else {
										break 'b56;
									}
								}
								'b59: {
									v287 = v277.wrapping_add(4u64);
									v288 = { let mut b = bits(&v201); let mut o = [0; 16]; if b != 0 { let a = [(v287 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v290 = cgt_r(v267, v288);
									v291 = and_r(v201, v290);
									v292 = any(&v291);
									if v292 {
										{ let b = bits(&v291); let xs = words1(v267); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v287 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b62: {
									v297 = v277.wrapping_add(8u64);
									v298 = { let mut b = bits(&v201); let mut o = [0; 16]; if b != 0 { let a = [(v297 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v300 = clt_r(v273, v298);
									v301 = and_r(v201, v300);
									v302 = any(&v301);
									if v302 {
										{ let b = bits(&v301); let xs = words1(v273); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v297 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
										break 'b62;
									} else {
										break 'b62;
									}
								}
								'b65: {
									v307 = v277.wrapping_add(12u64);
									v308 = { let mut b = bits(&v201); let mut o = [0; 16]; if b != 0 { let a = [(v307 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v310 = cgt_r(v273, v308);
									v311 = and_r(v201, v310);
									v312 = any(&v311);
									if v312 {
										{ let b = bits(&v311); let xs = words1(v273); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v307 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								if v202 {
									v317 = v242.wrapping_add(1u32);
									if v202 {
										if ((v317 < v206)) {
											v242 = v317;
											continue 'l42;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
						} else {
							break 'b32;
						}
					} else {
						break 'b32;
					}
				} else {
					break 'b32;
				}
			}
			'b43: {
				v210 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v212 = a0.wrapping_add(((v210 as u64)));
				v215 = add64(splat64(v212 as u64), mul64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v217 = { let mut b = bits(&v16); let mut o = [0; 16]; if b != 0 { let _ix = words1(v52); let _ab: u64 = 0u64.wrapping_add((v212 as u64)); let xs = words1(a2);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v220 = v217;
				v221 = ceq_r(v220, splat((0i64 as i32) as u32));
				v224 = and_r(v221, cne_r(a2, splat((0i64 as i32) as u32)));
				v225 = bic_r(v16, v224);
				v226 = bsl_r(v225, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v227 = cne_r(v220, splat((0i64 as i32) as u32));
				v231 = and_r(v227, ceq_r(add_r(v220, a2), splat((0i64 as i32) as u32)));
				v232 = bic_r(v16, v231);
				v236 = sub_r(v226, bsl_r(v232, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v238 = cne_r(v236, splat((0i64 as i32) as u32));
				v239 = and_r(v16, v238);
				v240 = any(&v239);
				if v240 {
					v325 = a0.wrapping_add(644u64);
					{ let mut b = bits(&v239); if b != 0 { let a = [(v325 as u64); 16]; let xs = words1(v236);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b43;
				} else {
					break 'b43;
				}
			}
			v331 = mul64(v38, sx64(a2));
			v332 = a0.wrapping_add(636u64);
			v333 = lo::<1, 2>(v331);
			v334 = { let mut b = bits(&v16); let mut o = [0; 16]; if b != 0 { let a = [(v332 as u64); 16]; let xs = words1(v333);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v337 = clt_r(add_r(v334, v333), v334);
			v338 = bic_r(v16, v337);
			v339 = bsl_r(v338, splat(0u32 as u32), splat(1u32 as u32));
			v340 = a0.wrapping_add(640u64);
			{ let mut b = bits(&v16); if b != 0 { let a = [(v340 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v331, (32u64 as u32) % 64))), v339));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75facd77699aae80(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = icbbe5ec146f32e2b(cx, fp.wrapping_add(2048), v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76307157036b9d71(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		v10 = (fp as u64).wrapping_add(31744);
		if7f5bd54a1e9b500(cx, fp.wrapping_add(17408), v0, a0, a1, a2, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i69bb0c54529c180e(cx, fp.wrapping_add(17408), v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i763a5385e144f797(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i97867e956c5e62ab(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `packed_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76603762b184759b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i90e901a71bd1c606(cx, fp.wrapping_add(0), v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7683643042b57a1b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32_o(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = ie614fee6df7f2c37(cx, fp.wrapping_add(3072), v1, a0, add_r(v28, splat(a3.wrapping_mul(776u32) as u32)), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = i6bcf359e840c8ab5(cx, fp.wrapping_add(0), v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76b425bde08aa800(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v142: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v150: R<1>;
	let mut v193: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v152: u32;
	let mut v157: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v96: R<1>;
	let mut v153: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v102: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v171: u32;
	let mut v215: R<1>;
	let mut v104: R<1>;
	let mut v139: R<1>;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v226: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u64;
	let mut v235: bool;
	let mut v309: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v307: u32;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v229: R<1>;
	let mut v131: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v252: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v378: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v260: R<1>;
	let mut v295: R<1>;
	let mut v380: u32;
	let mut v385: R<1>;
	let mut v387: u64;
	let mut v326: R<1>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: u64;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v330: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v401: u32;
	let mut v332: R<1>;
	let mut v367: u32;
	let mut v287: u32;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: u64;
	let mut v336: R<1>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v359: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = mul64(splat64(4u64 as u64), cat_w(a3, R([vdupq_n_u32(0); 1])));
		v26 = lda_u32_o(add64(splat64(a2 as u64), add64(splat64(v20 as u64), v22)), v2);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = lda_u32_o(add64(splat64(a2 as u64), add64(splat64(v33 as u64), v22)), v30);
				v39 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((fp as u64).wrapping_add(7680), 384);
									v62 = fla((fp as u64).wrapping_add(19968), 384);
									v63 = (fp as u64).wrapping_add(19968);
									v64 = (fp as u64).wrapping_add(65024);
									ic09fed16cebcb80f(cx, fp.wrapping_add(45568), v40, a0, a1, a2, a3, a5, v63.wrapping_sub(v64));
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19968), &v40, 384);
									v68 = id8de6f534f9a2dfd(cx, fp.wrapping_add(45568), v40, v61);
									(v71, v72, v73) = (v40, v68, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v74 = any(&v71);
											if v74 {
												v82 = cne_r(v72, splat(4294967295u32 as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i269f6db338b44704(cx, fp.wrapping_add(45568), v83, a0, a1, v72, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v106, v107) = (v89, 0u32);
																				'l69: loop {
																					v108 = add_r(splat(a7 as u32), v73);
																					v109 = i5784cd38968006d9(cx, fp.wrapping_add(45568), v106, a0, splat(a1 as u32), v72, splat(v107 as u32));
																					i7db6c7ec90f618bf(cx, fp.wrapping_add(45568), v106, a6, v108, splat(v107 as u32), v109);
																					v111 = bic_r(v106, v29);
																					v112 = any(&v111);
																					if v112 {
																						v131 = v107.wrapping_add(1u32);
																						if v112 {
																							if ((v131 < a4)) {
																								(v106, v107) = (v111, v131);
																								continue 'l69;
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
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v114 = bic_r(v89, v29);
																	v115 = add_r(splat(a7 as u32), v73);
																	v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v117 as u64), mul64(splat64(4u64 as u64), cat_w(v115, R([vdupq_n_u32(0); 1]))))), v114, splat((-1i64 as i32) as u32));
																	i75e9ca50dd6c4d39(cx, fp.wrapping_add(47104), v114, a6, v115, splat((-1i64 as i32) as u32));
																	v102 = v114;
																	break 'b54;
																} else {
																	v102 = v89;
																	break 'b54;
																}
															}
															v104 = bsl_r(v102, add_r(v73, splat(1u32 as u32)), v73);
															v96 = v104;
															break 'b45;
														} else {
															v96 = v73;
															break 'b45;
														}
													}
													v97 = bic_r(v83, v29);
													v98 = any(&v97);
													if v98 {
														v139 = id8de6f534f9a2dfd(cx, fp.wrapping_add(45568), v97, v61);
														(v71, v72, v73) = (v97, v139, v96);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v73;
													break 'b31;
												}
											} else {
												v76 = v73;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v142 = (a1 == 4294967295u32);
				if v142 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v152 = 0u32;
										'l39: loop {
											v153 = i8826a290274a605c(cx, fp.wrapping_add(45568), v51, a2, a3, v152);
											i76fd32ebd62b92a9(cx, fp.wrapping_add(45568), v51, a6, a7, v152, v153);
											if v52 {
												v171 = v152.wrapping_add(1u32);
												if v52 {
													if ((v171 < a4)) {
														v152 = v171;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v157 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v157.wrapping_add(4u64.wrapping_mul(((a7 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i710c4105a591c876(cx, fp.wrapping_add(47104), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v150 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v150;
					break 'b5;
				} else {
					if v52 {
						v179 = fla((fp as u64).wrapping_add(7424), 384);
						v180 = fla((fp as u64).wrapping_add(19712), 384);
						v181 = (fp as u64).wrapping_add(19712);
						v182 = (fp as u64).wrapping_add(65024);
						ic09fed16cebcb80f(cx, fp.wrapping_add(45568), v51, a0, a1, a2, a3, a5, v181.wrapping_sub(v182));
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19712), &v51, 384);
						v186 = id8de6f534f9a2dfd(cx, fp.wrapping_add(45568), v51, v179);
						(v189, v190, v191, v192) = (v51, v186, v50, v49);
						'l28: loop {
							'b42: {
								v193 = any(&v189);
								if v193 {
									v201 = cne_r(v190, splat(4294967295u32 as u32));
									v202 = and_r(v189, v201);
									v203 = any(&v202);
									if v203 {
										v206 = i269f6db338b44704(cx, fp.wrapping_add(45568), v202, a0, a1, v190, a2, a3, a4);
										v207 = v206;
										v208 = and_r(v202, v207);
										v209 = bsl_r(v208, splat(0u32 as u32), v191);
										v210 = orr_r(v192, v208);
										v211 = bic_r(v202, v210);
										v212 = any(&v211);
										if v212 {
											v215 = id8de6f534f9a2dfd(cx, fp.wrapping_add(45568), v211, v179);
											(v189, v190, v191, v192) = (v211, v215, v209, v210);
											continue 'l28;
										} else {
											(v195, v196) = (v210, v209);
											break 'b42;
										}
									} else {
										(v195, v196) = (v192, v191);
										break 'b42;
									}
								} else {
									(v195, v196) = (v192, v191);
									break 'b42;
								}
							}
							v197 = bic_r(v51, v195);
							v198 = any(&v197);
							if v198 {
								'b77: {
									if ((a5 > 0u32)) {
										v221 = fla((fp as u64).wrapping_add(32256), 384);
										v222 = (fp as u64).wrapping_add(32256);
										ic09fed16cebcb80f(cx, fp.wrapping_add(45568), v197, a0, a1, a2, a3, a5, v222.wrapping_sub(v182));
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(32256), &v197, 384);
										v226 = id8de6f534f9a2dfd(cx, fp.wrapping_add(45568), v197, v179);
										(v232, v233, v234) = (v197, v226, splat(0u32 as u32));
										'l66: loop {
											v235 = any(&v232);
											if v235 {
												v238 = cne_r(v233, splat(4294967295u32 as u32));
												v239 = and_r(v232, v238);
												v240 = any(&v239);
												if v240 {
													'b92: {
														v243 = i269f6db338b44704(cx, fp.wrapping_add(45568), v239, a0, a1, v233, a2, a3, a5);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = any(&v245);
														if v246 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v246 {
																			if ((0u32 < a4)) {
																				(v262, v263) = (v245, 0u32);
																				'l114: loop {
																					v264 = add_r(splat(a7 as u32), v234);
																					v265 = ib1c45eee33ebe147(cx, fp.wrapping_add(45568), v262, a0, a1, v233, v263);
																					if9f94ab9b0d51fee(cx, fp.wrapping_add(45568), v262, a6, v264, v263, v265);
																					v267 = bic_r(v262, v195);
																					v268 = any(&v267);
																					if v268 {
																						v287 = v263.wrapping_add(1u32);
																						if v268 {
																							if ((v287 < a4)) {
																								(v262, v263) = (v267, v287);
																								continue 'l114;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v270 = bic_r(v245, v195);
																	v271 = add_r(splat(a7 as u32), v234);
																	v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v273 as u64), mul64(splat64(4u64 as u64), cat_w(v271, R([vdupq_n_u32(0); 1]))))), v270, splat((-1i64 as i32) as u32));
																	i75e9ca50dd6c4d39(cx, fp.wrapping_add(47104), v270, a6, v271, splat((-1i64 as i32) as u32));
																	v258 = v270;
																	break 'b99;
																} else {
																	v258 = v245;
																	break 'b99;
																}
															}
															v260 = bsl_r(v258, add_r(v234, splat(1u32 as u32)), v234);
															v252 = v260;
															break 'b92;
														} else {
															v252 = v234;
															break 'b92;
														}
													}
													v253 = bic_r(v239, v195);
													v254 = any(&v253);
													if v254 {
														v295 = id8de6f534f9a2dfd(cx, fp.wrapping_add(45568), v253, v179);
														(v232, v233, v234) = (v253, v295, v252);
														continue 'l66;
													} else {
														v229 = v252;
														break 'b77;
													}
												} else {
													v229 = v234;
													break 'b77;
												}
											} else {
												v229 = v234;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v142 {
												v309 = 0u32;
												break 'b72;
											} else {
												v299 = (fp as u64).wrapping_add(51456);
												v300 = (fp as u64).wrapping_add(63488);
												ia4a1aba8766a849a(cx, fp.wrapping_add(54784), v197, a0, a1, v299.wrapping_sub(v300));
												v303 = fla((fp as u64).wrapping_add(51456), 80);
												v304 = (l64(v303)[first(&v197) & 15] as u64);
												core::ptr::copy((v304 as u64) as *const u8, (v299 as u64) as *mut u8, 80);
												v307 = (((v299.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v309 = v307;
												break 'b72;
											}
										}
										if v198 {
											if ((0u32 < v309)) {
												(v311, v312) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v313 = i802c26e3360b0289(cx, fp.wrapping_add(45568), v197, a0, a1, v311);
														v314 = v313;
														v315 = and_r(v197, v314);
														v316 = any(&v315);
														if v316 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v316 {
																			if ((0u32 < a4)) {
																				(v334, v335) = (v315, 0u32);
																				'l135: loop {
																					v336 = add_r(splat(a7 as u32), v312);
																					v337 = i50f9b62a55cfc998(cx, fp.wrapping_add(45568), v334, a0, a1, v311, v335);
																					if9f94ab9b0d51fee(cx, fp.wrapping_add(45568), v334, a6, v336, v335, v337);
																					v339 = bic_r(v334, v195);
																					v340 = any(&v339);
																					if v340 {
																						v359 = v335.wrapping_add(1u32);
																						if v340 {
																							if ((v359 < a4)) {
																								(v334, v335) = (v339, v359);
																								continue 'l135;
																							} else {
																								break 'b128;
																							}
																						} else {
																							break 'b128;
																						}
																					} else {
																						break 'b128;
																					}
																				}
																			} else {
																				break 'b128;
																			}
																		} else {
																			break 'b128;
																		}
																	}
																	v342 = bic_r(v315, v195);
																	v343 = add_r(splat(a7 as u32), v312);
																	v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v345 as u64), mul64(splat64(4u64 as u64), cat_w(v343, R([vdupq_n_u32(0); 1]))))), v342, splat((-1i64 as i32) as u32));
																	i75e9ca50dd6c4d39(cx, fp.wrapping_add(47104), v342, a6, v343, splat((-1i64 as i32) as u32));
																	v330 = v342;
																	break 'b119;
																} else {
																	v330 = v315;
																	break 'b119;
																}
															}
															v332 = bsl_r(v330, add_r(v312, splat(1u32 as u32)), v312);
															v326 = v332;
															break 'b113;
														} else {
															v326 = v312;
															break 'b113;
														}
													}
													if v198 {
														v367 = v311.wrapping_add(1u32);
														if v198 {
															if ((v367 < v309)) {
																(v311, v312) = (v367, v326);
																continue 'l96;
															} else {
																v229 = v326;
																break 'b77;
															}
														} else {
															v229 = v326;
															break 'b77;
														}
													} else {
														v229 = v326;
														break 'b77;
													}
												}
											} else {
												v229 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v229 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v198 {
												if ((0u32 < a4)) {
													v380 = 0u32;
													'l110: loop {
														v381 = add_r(splat(a7 as u32), v229);
														v382 = i8826a290274a605c(cx, fp.wrapping_add(45568), v197, a2, a3, v380);
														if9f94ab9b0d51fee(cx, fp.wrapping_add(45568), v197, a6, v381, v380, v382);
														if v198 {
															v401 = v380.wrapping_add(1u32);
															if v198 {
																if ((v401 < a4)) {
																	v380 = v401;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v385 = add_r(splat(a7 as u32), v229);
										v387 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v387 as u64), mul64(splat64(4u64 as u64), cat_w(v385, R([vdupq_n_u32(0); 1]))))), v197, splat((1i64 as i32) as u32));
										i75e9ca50dd6c4d39(cx, fp.wrapping_add(47104), v197, a6, v385, splat((1i64 as i32) as u32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v378 = bsl_r(v197, add_r(v229, splat(1u32 as u32)), v196);
								v44 = v378;
								break 'b5;
							} else {
								v44 = v196;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `wv_xknown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76beb78cfc721b5e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v12: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a3))));
		v26 = add64(splat64(v18 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
		v27 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v1, v24), 1);
		v29 = ceq_r(v27, splat(1u32 as u32));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i6abc62850c9484ef(cx, fp.wrapping_add(11264), v30, a0, a1, a3);
			v34 = cne_r(v33, splat(4294967295u32 as u32));
			(v37, v38) = (v30, v34);
			break 'b3;
		} else {
			(v37, v38) = (v6, splat(if v12 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	'b8: {
		v39 = bic_r(v1, v37);
		v40 = any(&v39);
		if v40 {
			v42 = ceq_r(v27, splat(2u32 as u32));
			v43 = v42;
			v44 = and_r(v39, v43);
			v45 = add_r(v24, splat(4u32 as u32));
			v48 = ldg_u32_o(base_on(&v44, 0u64.wrapping_add((v18 as u64))), ix_on(v44, v45), 1);
			v52 = and_r(v42, ceq_r(and_r(v48, splat(255u32 as u32)), splat(v20 as u32)));
			v53 = and_r(v39, v52);
			v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v38);
			v55 = orr_r(v37, v53);
			v56 = bic_r(v39, v55);
			v57 = any(&v56);
			if v57 {
				v62 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v56, v24), 1);
				v63 = ceq_r(v62, splat(2u32 as u32));
				v65 = orr_r(v63, ceq_r(v62, splat(4u32 as u32)));
				v68 = bsl_r(v56, orr_r(v65, ceq_r(v62, splat(5u32 as u32))), v54);
				v60 = v68;
				break 'b8;
			} else {
				v60 = v54;
				break 'b8;
			}
		} else {
			v60 = v38;
			break 'b8;
		}
	}
	return v60;
}

/// `wv_grow`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76ef80cba76f4c9a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v23: u32;
	v4 = k;
	v9 = a0.wrapping_add(320u64);
	v10 = (((v9 as u64)) as *const u32).read_unaligned();
	v11 = (((v9 as u64)) as *const u32).read_unaligned();
	v13 = 384u32.wrapping_add(16u32.wrapping_mul(v11));
	v14 = a0.wrapping_add(324u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v18 = v13.wrapping_add(8u32.wrapping_mul(v15).wrapping_mul(v10));
	v20 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v22 = v18.wrapping_add(16u32.wrapping_mul(v20));
	v23 = (((v14 as u64)) as *const u32).read_unaligned();
	return add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v23) as u32), a1));
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i76fd32ebd62b92a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v19: u8;
	let mut v34: u64;
	v0 = k;
	v15 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v19 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v15.wrapping_add(8u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v34 = a0.wrapping_add(((v15.wrapping_add(4u64.wrapping_mul(((a1 as u64)))) as u64)));
		(((v34 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `ch_pv_empty`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77070c7098a715ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 15] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = iabdb0f76460105df(cx, fp.wrapping_add(10240), v0, a0, a1, a2, a3);
			v26 = cne_r(v25, splat(4294967295u32 as u32));
			v27 = v26;
			v28 = and_r(v0, v27);
			v29 = any(&v28);
			if v29 {
				'b8: {
					v37 = add64(a1, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
					v38 = lda_u32(v37, v28);
					v39 = ceq_r(v38, splat(1u32 as u32));
					v40 = v39;
					v41 = bic_r(v28, v40);
					v42 = any(&v41);
					if v42 {
						v45 = lda_u32(v37, v41);
						v47 = bsl_r(v41, ceq_r(v45, splat(2u32 as u32)), v39);
						v50 = v47;
						break 'b8;
					} else {
						v50 = v39;
						break 'b8;
					}
				}
				v51 = bsl_r(v28, v50, v26);
				v33 = v51;
				break 'b5;
			} else {
				v33 = v26;
				break 'b5;
			}
		} else {
			v31 = i70b3753340a7c039(cx, fp.wrapping_add(0), v0, v9, v13, v18, a3);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

