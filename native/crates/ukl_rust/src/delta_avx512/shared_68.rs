//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec9f012149e109f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v159: u32;
	let mut v166: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v196: u32;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v181: R<1>;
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
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v316: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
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
				v131 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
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
										v176 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, v131, v134, v144, v140);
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
								v203 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v202);
								v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v207 = v205;
								break 'b30;
							}
						}
						v208 = v76.wrapping_add(28u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v209);
						v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v213 = 4u32.wrapping_mul(v139);
						v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v149))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
						v219 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v218);
						if ((!v219)) {
							return ;
						} else {
							if v126 {
								v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
								v229 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v228);
								if ((!v229)) {
									return ;
								} else {
									if v126 {
										v236 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v237 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v236);
										i9071680bad0a2fec(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v237, v136, v140, 5u32);
										v240 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v241 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v240);
										v242 = (((v208 as u64)) as *const u32).read_unaligned();
										v243 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v242);
										v245 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v246 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v245);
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
																v282 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v278, v131, v134, v250, v140);
																if v282 {
																	v290 = (((v264 as u64)) as *const u32).read_unaligned();
																	v296 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v296 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v251))[last(&v278)] as u32));
																	v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																	(v285, v286) = (v301, v252);
																	break 'b51;
																} else {
																	v303 = (((v264 as u64)) as *const u32).read_unaligned();
																	v309 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v309 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v252))[last(&v278)] as u32));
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
												(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v255)[last(&v125)] as u32));
												(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v125)] as u32));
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

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied230e9fd7c57e6c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied24194b56e00155(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v33: R<1>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v178: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v180: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v181: R<1>;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v199: R<1>;
	let mut v206: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v208: R<1>;
	let mut v315: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v285: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a5, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = i6681cb856185277a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v60, v65, a2, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 1]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v91, a0, v104, a2, a3, a4, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 1]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((cx.fp as u64).wrapping_add(11776), 368);
						v144 = fla((cx.fp as u64).wrapping_add(23552), 368);
						v145 = (l64(a0)[first(&v28) & 15] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v28, a0, a5);
							v153 = fla((cx.fp as u64).wrapping_add(55296), 368);
							cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						} else {
							ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v28, v145, a5);
							v157 = fla((cx.fp as u64).wrapping_add(55296), 368);
							cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v28, 368);
					v161 = fla((cx.fp as u64).wrapping_add(12080), 368);
					{ let i = words1(iota(0)); stj_u32(v28, v44, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v163 = fla((cx.fp as u64).wrapping_add(12056), 368);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v169 = fla((cx.fp as u64).wrapping_add(12040), 368);
					{ let i = words1(iota(0)); stj_u64(v28, v47, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(12048), 368);
					{ let i = words1(iota(0)); stj_u64(v28, v48, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v173 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 1]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v236, a0, v242, a2, a5, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v236);
																	v252 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v236, a0, v244, a2, a5, v176, and_r(R(core::array::from_fn(|r| vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v264, a0, v274, a2, a5, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 1]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v299, a0, v304, a2, a5, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = i0698ad08995013f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v299, a0, v306, a2, a3, a4, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied2b9f1a22495e04(cx: Cx) {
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
	i03b23e20a7f98076(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cand_id`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied35c4edd66b4087(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	'b5: {
		v0 = k;
		v5 = 0u32;
		v12 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
		v13 = v12;
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a1, splat64(12u64 as u64));
			v19 = lda_u32(v18, v15);
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v15);
			v24 = clt_r(a2, sub_r(v19, v21));
			v25 = and_r(v15, v24);
			v26 = lda_u32(v20, v25);
			v28 = bsl_r(v25, add_r(v26, a2), a2);
			v29 = orr_r(v14, v25);
			v30 = bic_r(v15, v29);
			v31 = any(&v30);
			if v31 {
				v36 = lda_u32(v18, v30);
				v37 = lda_u32(v20, v30);
				v39 = sub_r(a2, sub_r(v36, v37));
				v41 = lda_u32(add64(a1, splat64(4u64 as u64)), v30);
				(v44, v45, v46, v47, v48, v49) = (v30, v41, splat(v5 as u32), v39, v28, v29);
				'l6: loop {
					'b11: {
						v50 = any(&v44);
						if v50 {
							v55 = lda_u32(a1, v44);
							v56 = cne_r(v45, v55);
							v59 = and_r(v56, cne_r(v45, splat(4294967295u32 as u32)));
							v60 = and_r(v44, v59);
							v61 = any(&v60);
							if v61 {
								'b14: {
									v64 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v65 = fla((cx.fp as u64).wrapping_add(9472), 80);
									v66 = (l64(a0)[first(&v60) & 15] as u64);
									v68 = eq64(a0, splat64(v66 as u64));
									v69 = bic_r(v60, v68);
									v70 = any(&v69);
									if v70 {
										i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, a0, v45);
										v74 = fla((cx.fp as u64).wrapping_add(22016), 80);
										cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									} else {
										i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, v66, v45);
										v78 = fla((cx.fp as u64).wrapping_add(22016), 80);
										cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v60, 80);
										break 'b14;
									}
								}
								'b17: {
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v60, 80);
									v83 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v84 = bsl_r(v60, v83, v46);
									v85 = i38850196adb9f787(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, v64);
									v87 = clt_r(v47, v85);
									v88 = and_r(v60, v87);
									v89 = any(&v88);
									if v89 {
										v91 = if7d04d4121aa5658(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v88, a0, v64, v47);
										v92 = lda_u32(v20, v88);
										v94 = clt_r(v91, v92);
										v95 = bic_r(v88, v94);
										v97 = bsl_r(v88, bsl_r(v95, splat(4294967295u32 as u32), v91), v48);
										v98 = orr_r(v49, v88);
										(v101, v102) = (v98, v97);
										break 'b17;
									} else {
										(v101, v102) = (v49, v48);
										break 'b17;
									}
								}
								v103 = bic_r(v60, v101);
								v105 = bsl_r(v103, sub_r(v47, v85), v47);
								v106 = bsl_r(v103, v84, v45);
								(v44, v45, v46, v47, v48, v49) = (v103, v106, v84, v105, v102, v101);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v52 = bic_r(v30, v49);
					v53 = bsl_r(v52, splat(4294967295u32 as u32), v48);
					v34 = v53;
					break 'b5;
				}
			} else {
				v34 = v28;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedc95d9dab33047a(cx: Cx) {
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
	i9def973f5a51cd43(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedf7127a47ffe72b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: i64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v74: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v196: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v199: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	v4 = k;
	v35 = lda_u64(add64(a0, splat64(248u64 as u64)), v4);
	v36 = fla((cx.fp as u64).wrapping_add(13056), 88);
	{ let i = words1(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(13064), 88);
	v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words1(iota(0)); stj_u64(v4, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(13072), 88);
	v42 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
	{ let i = words1(iota(0)); stj_u64(v4, v42, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v44 = add64(v36, splat64(40u64 as u64));
	v45 = (!0u64);
	v46 = (cx.fp as u64).wrapping_add(22016);
	v47 = v46.wrapping_add(0u64);
	(((v47 as u64)) as *mut u64).write_unaligned(v45);
	v49 = v46.wrapping_add(8u64);
	(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v51 = (cx.fp as u64).wrapping_add(15872);
	core::ptr::copy((v46 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 16], &v4, 16);
	v54 = add64(v36, splat64(56u64 as u64));
	(((v47 as u64)) as *mut u64).write_unaligned(0u64);
	(((v49 as u64)) as *mut i64).write_unaligned(v39);
	v57 = (cx.fp as u64).wrapping_add(16384);
	core::ptr::copy((v46 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), [(v57 as u64); 16], &v4, 16);
	v60 = fla((cx.fp as u64).wrapping_add(13128), 88);
	{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(13136), 88);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(13140), 88);
	v65 = add64(a1, splat64(20u64 as u64));
	v66 = lda_u32(v65, v4);
	{ let i = words1(iota(0)); stj_u32(v4, v66, |j| (((cx.fp as u64).wrapping_add(13140)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v69, v70, v71) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v72 = any(&v69);
			if v72 {
				v82 = v70.wrapping_mul(128u32);
				v83 = lda_u32(v65, v69);
				v85 = clt_r(splat(v82 as u32), v83);
				v86 = and_r(v69, v85);
				v87 = any(&v86);
				if v87 {
					v91 = lda_u32(add64(a1, splat64(24u64 as u64)), v86);
					v93 = lda_u32(add64(a1, splat64(28u64 as u64)), v86);
					v95 = add_r(v91, mul_r(splat(v70 as u32), v93));
					v96 = lda_u32(v65, v86);
					v97 = sub_r(v96, splat(v82 as u32));
					v99 = clt_r(splat(128u32 as u32), v97);
					v100 = bic_r(v86, v99);
					v101 = bsl_r(v100, v97, splat(128u32 as u32));
					v104 = lda_u64(add64(v35, cat_w(v95, R([vdupq_n_u32(0); 1]))), v86);
					v108 = lda_u64(add64(v35, cat_w(add_r(v95, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 16);
					v113 = lda_u64(add64(v35, cat_w(add_r(v95, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v113, |j| (((cx.fp as u64).wrapping_add(18432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v115 = fla((cx.fp as u64).wrapping_add(18440), 16);
					v119 = lda_u64(add64(v35, cat_w(add_r(v95, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v119, |j| (((cx.fp as u64).wrapping_add(18440)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v121 = fla((cx.fp as u64).wrapping_add(18944), 16);
					v125 = lda_u64(add64(v35, cat_w(add_r(v95, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v125, |j| (((cx.fp as u64).wrapping_add(18944)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18952), 16);
					v131 = lda_u64(add64(v35, cat_w(add_r(v95, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					{ let i = words1(iota(0)); stj_u64(v86, v131, |j| (((cx.fp as u64).wrapping_add(18952)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v136 = lda_u32(add64(v35, cat_w(add_r(v95, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
					v139 = add64(v35, cat_w(add_r(v95, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
					v140 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					sta_u64(v139, v86, v140);
					v144 = add64(v35, cat_w(add_r(v95, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
					v145 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					sta_u32(v144, v86, v145);
					v147 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					v149 = lt64s(v104, v147);
					v150 = bic_r(v86, v149);
					v151 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, bsl_w(v150, v151, v104), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v154 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					v156 = lt64s(v154, v108);
					v157 = bic_r(v86, v156);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, bsl_w(v157, v158, v108), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v161 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					v163 = lt64s(v161, v104);
					v164 = bic_r(v86, v163);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, bsl_w(v164, v165, v104), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = fla((cx.fp as u64).wrapping_add(19712), 16);
					i725414b8295df772(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v44, v109);
					v170 = fla((cx.fp as u64).wrapping_add(23040), 16);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19712), iota(0), 16), &v86, 16);
					v173 = fla((cx.fp as u64).wrapping_add(20224), 16);
					i48c8586407468ada(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v86, v54, v121);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23040), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(13056).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(20224), iota(0), 16), &v86, 16);
					v177 = and_r(v136, splat(65535u32 as u32));
					v178 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u32(v86, add_r(v178, v177), |j| (((cx.fp as u64).wrapping_add(13136)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v181 = cat_w(v101, R([vdupq_n_u32(0); 1]));
					v182 = v108;
					v184 = sub64(v182, v104);
					v185 = { let w0 = l64(v184); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v189 = mul64(v181, cat_w(sub_r(splat(64u32 as u32), (lo::<1, 2>(v185))), R([vdupq_n_u32(0); 1])));
					v190 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
					{ let i = words1(iota(0)); stj_u64(v86, add64(v190, v189), |j| (((cx.fp as u64).wrapping_add(13128)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v196 = bsl_r(v86, orr_r(v71, cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v71);
					if v87 {
						v199 = v70.wrapping_add(1u32);
						(v69, v70, v71) = (v86, v199, v196);
						continue 'l1;
					} else {
						v74 = v196;
						break 'b6;
					}
				} else {
					v74 = v71;
					break 'b6;
				}
			} else {
				v74 = v71;
				break 'b6;
			}
		}
		'b11: {
			v75 = fla((cx.fp as u64).wrapping_add(13080), 88);
			v76 = lda_u32(v65, v4);
			v78 = ceq_r(v76, splat(0u32 as u32));
			v79 = bic_r(v4, v78);
			v80 = any(&v79);
			if v80 {
				v202 = i4b553d0be20a0ff5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v79, a0, a1, splat(0u32 as u32));
				v203 = bsl_w(v79, v202, splat64((0i64 as i64) as u64));
				v206 = v203;
				break 'b11;
			} else {
				v206 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words1(iota(0)); stj_u64(v4, v206, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v208 = fla((cx.fp as u64).wrapping_add(13088), 88);
			v209 = lda_u32(v65, v4);
			v211 = ceq_r(v209, splat(0u32 as u32));
			v212 = bic_r(v4, v211);
			v213 = any(&v212);
			if v213 {
				v215 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
				v216 = lda_u32(v65, v212);
				v218 = i4b553d0be20a0ff5(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v212, a0, a1, sub_r(v216, splat(1u32 as u32)));
				v219 = lda_u32(v65, v212);
				v220 = ic3c4479db953fef4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v212, v215, v218, v219);
				v221 = bsl_w(v212, v220, splat64((0i64 as i64) as u64));
				v224 = v221;
				break 'b14;
			} else {
				v224 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words1(iota(0)); stj_u64(v4, v224, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v227 = add64(v35, cat_w(a2, R([vdupq_n_u32(0); 1])));
		v228 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 88);
		sta_u64(v227, v4, v228);
		v232 = add64(v35, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v233 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 88);
		sta_u64(v232, v4, v233);
		v237 = add64(v35, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		v238 = fla((cx.fp as u64).wrapping_add(13096), 88);
		v239 = ld_u64(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 88);
		sta_u64(v237, v4, v239);
		v243 = add64(v35, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
		v244 = fla((cx.fp as u64).wrapping_add(13104), 88);
		v245 = ld_u64(((cx.fp as u64).wrapping_add(13104)) as *const u8, iota(0), 88);
		sta_u64(v243, v4, v245);
		v249 = add64(v35, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
		v250 = fla((cx.fp as u64).wrapping_add(13112), 88);
		v251 = ld_u64(((cx.fp as u64).wrapping_add(13112)) as *const u8, iota(0), 88);
		sta_u64(v249, v4, v251);
		v255 = add64(v35, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
		v256 = fla((cx.fp as u64).wrapping_add(13120), 88);
		v257 = ld_u64(((cx.fp as u64).wrapping_add(13120)) as *const u8, iota(0), 88);
		sta_u64(v255, v4, v257);
		v261 = add64(v35, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1])));
		v262 = ld_u64(((cx.fp as u64).wrapping_add(13128)) as *const u8, iota(0), 88);
		sta_u64(v261, v4, v262);
		v266 = add64(v35, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
		v267 = ld_u32(((cx.fp as u64).wrapping_add(13136)) as *const u8, iota(0), 88);
		sta_u32(v266, v4, v267);
		v271 = add64(v35, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1])));
		v272 = ld_u32(((cx.fp as u64).wrapping_add(13140)) as *const u8, iota(0), 88);
		sta_u32(v271, v4, v272);
		v276 = add64(v35, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1])));
		v277 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 88);
		sta_u64(v276, v4, v277);
		v281 = add64(v35, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1])));
		v282 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 88);
		sta_u64(v281, v4, v282);
		v286 = add64(v35, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1])));
		v287 = ld_u64(((cx.fp as u64).wrapping_add(13088)) as *const u8, iota(0), 88);
		sta_u64(v286, v4, v287);
		v291 = add64(v35, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
		v292 = v74;
		v293 = bic_r(v4, v292);
		sta_u32(v291, v4, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee303821c045efb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	v4 = k;
	v20 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v4);
	v22 = and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(15u32 as u32));
	v24 = i4503e469893a4301(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
	v29 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v22), 8u32);
	v31 = cge_r(v22, splat(8u32 as u32));
	v32 = bic_r(v4, v31);
	v33 = (!0u64);
	return and_r(v29, bsl_w(v32, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v22, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v33 as u64)));
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3670c58a7d5a01(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee40da6237bb9f3c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v11: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v1, a1), 1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add_r(a1, splat(4u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v17, v21), 1);
			v25 = i1bede3b8f8bfcbab(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v17, a0, v24);
			v28 = v25;
			break 'b3;
		} else {
			v28 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v29 = any(&v18);
		if v29 {
			v31 = add_r(a1, splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v31), 1);
			v35 = cat_w(v34, R([vdupq_n_u32(0); 1]));
			v36 = add_r(a1, splat(12u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v18, v36), 1);
			v44 = bsl_w(v18, orr_r(v35, shl64(cat_w(v39, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v28);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v28;
			break 'b6;
		}
	}
	return v47;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee9044bbf773ab57(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	'b3: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 16]; let xs = words1(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 16]; let b = bits(&v16); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v6, v7);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee984f438d0ba474(cx: Cx) {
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
	i020db8359078718d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieece7686fba8edf2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v18, v15);
		v21 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieededf85eb5845e8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v41: R<2>;
	let mut v60: u32;
	'b3: {
		v0 = k;
		v10 = fla((cx.fp as u64).wrapping_add(6656), 368);
		v11 = fla((cx.fp as u64).wrapping_add(18432), 368);
		v12 = (l64(a0)[first(&v0) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v19 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v12, a1);
			v23 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(18432).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v29 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v36, v37, v38) = (v0, 0u32, v28);
	'l4: loop {
		'b9: {
			v39 = any(&v36);
			if v39 {
				v45 = clt_r(splat(v37 as u32), a4);
				v46 = and_r(v36, v45);
				v47 = any(&v46);
				if v47 {
					v50 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v51 = (v37 as u64);
					v55 = orr_r(v38, splat64(v51.wrapping_shl(((4u32.wrapping_mul(v37) as u64)) as u32) as u64));
					{ let i = words1(iota(0)); stj_u64(v46, v55, |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v57 = bsl_w(v46, v55, v38);
					if v47 {
						v60 = v37.wrapping_add(1u32);
						(v36, v37, v38) = (v46, v60, v57);
						continue 'l4;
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
		v41 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief19756f9269a120(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v19 = fla((cx.fp as u64).wrapping_add(40704), 368);
			v20 = fla((cx.fp as u64).wrapping_add(52480), 368);
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v2, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(94208), 368);
			cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52480), &v2, 368);
			v25 = fla((cx.fp as u64).wrapping_add(41008), 368);
			{ let i = words1(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(41008)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(40984), 368);
			{ let i = words1(iota(0)); stj_u64(v2, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(40984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(40968), 368);
			{ let i = words1(iota(0)); stj_u64(v2, a1, |j| (((cx.fp as u64).wrapping_add(40968)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(40976), 368);
			{ let i = words1(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(40976)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(64512), 368);
			cpyb((cx.fp as u64).wrapping_add(64512), (cx.fp as u64).wrapping_add(40704), &v2, 368);
			v35 = fla((cx.fp as u64).wrapping_add(20736), 368);
			cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v2, 368);
			v38 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 2u32);
							v56 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, a0, v14, v43, 3u32);
							v57 = (!a3);
							if v57 {
								v60 = lt64s(a4, v55);
								v61 = eq64(a4, v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(a5, v56))), R([vdupq_n_u32(0); 1])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `consolidate_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief657b002a718f72(cx: Cx) {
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
	if9ed5194243b31fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief814ff520c789c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief87ac0a6674f0f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v56: u32;
	let mut v60: u64;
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
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v195: bool;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v250: R<1>;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v278: u32;
	let mut v279: u64;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v295: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: u32;
	let mut v311: u64;
	let mut v312: u64;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v322: R<1>;
	v14 = k;
	v56 = 0u32;
	v60 = 0u64;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v14, v102);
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
		v113 = and_r(v14, v112);
		v114 = bic_r(v14, v113);
		v115 = any(&v114);
		if v115 {
			v127 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v128 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v114, v67, v127);
			v130 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v131 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v114, v67, v130);
			v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v137 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v133 as u32), v95), splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v114, v137), 1);
			v141 = (((v84 as u64)) as *const u32).read_unaligned();
			v144 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v145 = and_r(v114, v144);
			v146 = orr_r(v113, v145);
			v147 = bic_r(v114, v146);
			v148 = any(&v147);
			if v148 {
				v151 = v81.wrapping_add(20u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v153 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v147, v67, v152);
				v154 = i851cf85990411c7e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v147, v128, v153, v131, v95, v141, 2u32);
				v156 = ceq_r(v154, splat(4294967295u32 as u32));
				v157 = and_r(v147, v156);
				v158 = orr_r(v146, v157);
				v159 = bic_r(v147, v158);
				v160 = any(&v159);
				if v160 {
					'b17: {
						v163 = (cx.fp as u64).wrapping_add(21248);
						v164 = v81.wrapping_add(24u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v165);
						v168 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v169 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v168);
						v171 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v173 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v175 = (((v81.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v176 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v175);
						v177 = (cx.fp as u64).wrapping_add(23040);
						idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v81, v166, v169, 8u32, v171, v173, v176);
						v179 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v179 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
						core::ptr::copy((v177 as u64) as *const u8, (v163 as u64) as *mut u8, 56);
						v182 = ie5978937455a7d8a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v128, v131, v95, v141);
						v183 = v182;
						v184 = and_r(v159, v183);
						v185 = bic_r(v159, v183);
						v186 = any(&v184);
						if v186 {
							v190 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v191 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v184, v67, v190);
							v194 = v191;
							break 'b17;
						} else {
							v194 = v60;
							break 'b17;
						}
					}
					'b20: {
						v195 = any(&v185);
						if v195 {
							v198 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v199 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v67, v198);
							v200 = bsl_w(v185, splat64(v199 as u64), splat64(v194 as u64));
							v203 = v200;
							break 'b20;
						} else {
							v203 = splat64(v194 as u64);
							break 'b20;
						}
					}
					v204 = and_r(v140, splat(268435455u32 as u32));
					v205 = v81.wrapping_add(8u64);
					v206 = (((v205 as u64)) as *const u32).read_unaligned();
					v207 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v206);
					v208 = v81.wrapping_add(12u64);
					v209 = (((v208 as u64)) as *const u32).read_unaligned();
					v210 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v209);
					v211 = (((v151 as u64)) as *const u32).read_unaligned();
					v212 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v211);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v213);
					v215 = id237d1a19fd1cc17(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v128, v207, v210, v212, v214, v163, v131, v95, v154, 2u32);
					v216 = (((v205 as u64)) as *const u32).read_unaligned();
					v217 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v216);
					v218 = (((v208 as u64)) as *const u32).read_unaligned();
					v219 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v218);
					v220 = (((v151 as u64)) as *const u32).read_unaligned();
					v221 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v220);
					v222 = (((v164 as u64)) as *const u32).read_unaligned();
					v223 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v222);
					v224 = ia78a97c35b133b86(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, splat64(v67 as u64), splat64(v128 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v221 as u64), splat64(v223 as u64), splat64(v163 as u64), splat64(v131 as u64), v95, v154, 2u32, v203, v204);
					v225 = add_r(v204, v224);
					(v227, v228) = (v159, v225);
					'l21: loop {
						'b26: {
							v229 = any(&v227);
							if v229 {
								v240 = clt_r(v228, add_r(v204, v215));
								v241 = and_r(v227, v240);
								v242 = any(&v241);
								if v242 {
									ie5dbecbf21aba421(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v241, v203, v228);
									v246 = bic_r(v241, v158);
									v247 = any(&v246);
									if v247 {
										v250 = add_r(v228, splat(1u32 as u32));
										(v227, v228) = (v246, v250);
										continue 'l21;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						'b33: {
							v231 = ceq_r(v182, R([vdupq_n_u32(0); 1]));
							v233 = and_r(v231, cne_r(v224, splat(0u32 as u32)));
							v234 = v233;
							v235 = and_r(v159, v234);
							v236 = any(&v235);
							if v236 {
								v253 = (((v164 as u64)) as *const u32).read_unaligned();
								v254 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v235, v67, v253);
								v255 = v254.wrapping_add(328u64);
								v256 = { let a = [(v255 as u64); 16]; let xs = words1(v224); let ys = [0; 16]; let b = bits(&v235); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v259 = clt_r(add_r(v256, v224), v256);
								v260 = and_r(v235, v259);
								v261 = any(&v260);
								if v261 {
									{ let b = bits(&v260); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v255.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v236 {
								v269 = id07be0ff93ff6936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v235, v128, v154);
								v270 = bsl_r(v235, v269, v233);
								v273 = v270;
								break 'b36;
							} else {
								v273 = v233;
								break 'b36;
							}
						}
						'b41: {
							v274 = v273;
							v275 = and_r(v159, v274);
							v276 = any(&v275);
							if v276 {
								v278 = (((v164 as u64)) as *const u32).read_unaligned();
								v279 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v275, v67, v278);
								v280 = v279.wrapping_add(376u64);
								v281 = { let a = [(v280 as u64); 16]; let xs = words1(v224); let ys = [0; 16]; let b = bits(&v275); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v284 = clt_r(add_r(v281, v224), v281);
								v285 = and_r(v275, v284);
								v286 = any(&v285);
								if v286 {
									{ let b = bits(&v285); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b41;
								} else {
									break 'b41;
								}
							} else {
								break 'b41;
							}
						}
						'b44: {
							v289 = v231;
							v290 = and_r(v159, v289);
							v291 = bic_r(v159, v289);
							v292 = any(&v290);
							if v292 {
								v298 = (((v151 as u64)) as *const u32).read_unaligned();
								v299 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v67, v298);
								v300 = i16a5707ca19daf8b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v67, v128, v299, v163, v131, v95, v154);
								v303 = v300;
								break 'b44;
							} else {
								v303 = splat(v56 as u32);
								break 'b44;
							}
						}
						v304 = bsl_r(v291, splat(0u32 as u32), v303);
						v306 = cne_r(v304, splat(0u32 as u32));
						v307 = and_r(v159, v306);
						v308 = any(&v307);
						if v308 {
							v310 = (((v164 as u64)) as *const u32).read_unaligned();
							v311 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v307, v67, v310);
							v312 = v311.wrapping_add(336u64);
							v313 = { let a = [(v312 as u64); 16]; let xs = words1(v304); let ys = [0; 16]; let b = bits(&v307); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v316 = clt_r(add_r(v313, v304), v313);
							v317 = and_r(v307, v316);
							v318 = any(&v317);
							if v318 {
								{ let b = bits(&v317); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v312.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

