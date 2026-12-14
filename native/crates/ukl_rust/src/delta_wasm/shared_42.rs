//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `sort_items`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i70e55bc50d85ca02(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i9c66adf554cb0d40(cx, fp.wrapping_add(9728), v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `ch_mark_groups`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i711801cc307c2c86(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v56: bool;
	let mut v67: u32;
	let mut v209: u32;
	let mut v79: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v83: u32;
	let mut v86: u32;
	let mut v203: u32;
	let mut v87: bool;
	let mut v107: u32;
	let mut v89: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v120: u32;
	let mut v121: u32;
	let mut v124: u32;
	let mut v128: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v167: bool;
	let mut v174: u32;
	let mut v181: u32;
	v1 = k;
	v23 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v24 = a1.wrapping_add(48u32);
	if ((0u32 < v23)) {
		(v27, v28) = (v24, 0u32);
		'l3: loop {
			'b8: {
				v31 = a0.wrapping_add(((v27.wrapping_add(8u32) as u64)));
				v32 = (((v31 as u64)) as *const u32).read_unaligned();
				v36 = v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))));
				v39 = (((a0.wrapping_add(((v27 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 == 2u32)) {
					'b10: {
						v44 = (((v31 as u64)) as *const u32).read_unaligned();
						v47 = a0.wrapping_add(((v27.wrapping_add(12u32) as u64)));
						v48 = (((v47 as u64)) as *const u32).read_unaligned();
						v52 = (((a0.wrapping_add(((v27.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((0u32 < v44)) {
							(v58, v59, v60) = (0u32, 0u32, 0u32);
							'l9: loop {
								'b19: {
									v67 = (((a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v58)))) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v67 == 6u32)) {
										v79 = 1u32;
										break 'b19;
									} else {
										v79 = v60;
										break 'b19;
									}
								}
								'b31: {
									if ((v67 == 1u32)) {
										v83 = (v59 | 1u32.wrapping_shl(v58 as u32));
										v86 = v83;
										break 'b31;
									} else {
										v86 = v59;
										break 'b31;
									}
								}
								v87 = any(&v1);
								if v87 {
									v89 = v58.wrapping_add(1u32);
									if v87 {
										if ((v89 < v44)) {
											(v58, v59, v60) = (v89, v86, v79);
											continue 'l9;
										} else {
											(v70, v71) = (v79, v86);
											break 'b10;
										}
									} else {
										(v70, v71) = (v79, v86);
										break 'b10;
									}
								} else {
									(v70, v71) = (v79, v86);
									break 'b10;
								}
							}
						} else {
							(v70, v71) = (0u32, 0u32);
							break 'b10;
						}
					}
					'b22: {
						if ((((v48 & 255u32)) == 255u32)) {
							if ((v70 == 0u32)) {
								if ((v71 != 0u32)) {
									if ((v52 != 4294967295u32)) {
										'b40: {
											v107 = v23.wrapping_sub(1u32).wrapping_sub(v28);
											if ((v107 < 8u32)) {
												v116 = v107;
												break 'b40;
											} else {
												v116 = 8u32;
												break 'b40;
											}
										}
										v117 = any(&v1);
										if v117 {
											if ((1u32 <= v116)) {
												(v119, v120, v121) = (v36, 1u32, 0u32);
												'l47: loop {
													'b52: {
														v124 = (((a0.wrapping_add(((v119 as u64))) as u64)) as *const u32).read_unaligned();
														v128 = (((a0.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v124 != 3u32)) {
															if ((v124 != 4u32)) {
																if ((v124 != 5u32)) {
																	v111 = v121;
																	break 'b22;
																} else {
																	break 'b52;
																}
															} else {
																break 'b52;
															}
														} else {
															break 'b52;
														}
													}
													'b59: {
														if v117 {
															'b62: {
																v148 = (((a0.wrapping_add(((v119.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																v149 = i332924cd6a50a470(cx, fp.wrapping_add(5120), v1, a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i094be47a616c0d3d(cx, fp.wrapping_add(5120), v1, a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i332924cd6a50a470(cx, fp.wrapping_add(5120), v1, a0, v119, v52, 0u32);
																					if ((((v174 & v71)) == v71)) {
																						v181 = (v121 | 1u32.wrapping_shl(v120.wrapping_sub(1u32) as u32));
																						v184 = v181;
																						break 'b62;
																					} else {
																						v184 = v121;
																						break 'b62;
																					}
																				} else {
																					v184 = v121;
																					break 'b62;
																				}
																			} else {
																				v184 = v121;
																				break 'b62;
																			}
																		} else {
																			v184 = v121;
																			break 'b62;
																		}
																	} else {
																		v184 = v121;
																		break 'b62;
																	}
																} else {
																	v184 = v121;
																	break 'b62;
																}
															}
															v188 = (((a0.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v192 = v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v188))));
															(v155, v156) = (v192, v184);
															break 'b59;
														} else {
															(v155, v156) = (v119, v121);
															break 'b59;
														}
													}
													if v117 {
														v194 = v120.wrapping_add(1u32);
														if v117 {
															if ((v194 <= v116)) {
																(v119, v120, v121) = (v155, v194, v156);
																continue 'l47;
															} else {
																v111 = v156;
																break 'b22;
															}
														} else {
															v111 = v156;
															break 'b22;
														}
													} else {
														v111 = v156;
														break 'b22;
													}
												}
											} else {
												v111 = 0u32;
												break 'b22;
											}
										} else {
											v111 = 0u32;
											break 'b22;
										}
									} else {
										v111 = 0u32;
										break 'b22;
									}
								} else {
									v111 = 0u32;
									break 'b22;
								}
							} else {
								v111 = 0u32;
								break 'b22;
							}
						} else {
							v111 = 0u32;
							break 'b22;
						}
					}
					v112 = any(&v1);
					if v112 {
						v203 = (v48 & ((!33423360u32)));
						(((v47 as u64)) as *mut u32).write_unaligned(((v203 | v111.wrapping_shl(17u32 as u32))));
						break 'b8;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v56 = any(&v1);
			if v56 {
				v209 = v28.wrapping_add(1u32);
				if v56 {
					if ((v209 < v23)) {
						(v27, v28) = (v36, v209);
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
		return ;
	}
}

/// `sk_group_emit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i711db12afb40a830(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v121: u64;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v107: R<2>;
	let mut v135: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v149: bool;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v167: R<2>;
	let mut v158: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v162: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v184: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v330: u64;
	let mut v331: u32;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v333: bool;
	let mut v202: u32;
	let mut v205: bool;
	let mut v338: bool;
	let mut v519: u64;
	let mut v523: u64;
	let mut v521: u64;
	let mut v209: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v232: u32;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v340: R<2>;
	let mut v219: u64;
	let mut v222: u64;
	let mut v224: i64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v349: u64;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v341: u32;
	let mut v527: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v238: u32;
	let mut v242: i64;
	let mut v243: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v532: bool;
	let mut v248: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v291: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v534: R<2>;
	let mut v258: u32;
	let mut v262: u32;
	let mut v294: R<2>;
	let mut v327: R<2>;
	let mut v385: u64;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v535: u32;
	let mut v266: u64;
	let mut v274: u32;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: u32;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v298: u64;
	let mut v301: u64;
	let mut v303: i64;
	let mut v305: u64;
	let mut v309: R<2>;
	let mut v311: i64;
	let mut v313: R<2>;
	let mut v390: u32;
	let mut v393: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v319: u32;
	let mut v398: u64;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: u64;
	let mut v415: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v575: i64;
	let mut v577: u64;
	let mut v581: R<2>;
	let mut v571: u64;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v437: R<2>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: u32;
	let mut v446: bool;
	let mut v438: R<2>;
	let mut v439: u64;
	let mut v586: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v448: R<2>;
	let mut v490: R<2>;
	let mut v592: u64;
	let mut v601: i64;
	let mut v603: u64;
	let mut v606: u64;
	let mut v610: u32;
	let mut v459: R<2>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v616: u32;
	let mut v617: u64;
	let mut v613: u32;
	let mut v614: R<2>;
	let mut v463: R<4>;
	let mut v469: bool;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v618: u32;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v471: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v622: u64;
	let mut v481: R<2>;
	let mut v472: R<2>;
	let mut v511: u32;
	let mut v485: R<4>;
	'b4: {
		v9 = k;
		v24 = 0u64;
		v25 = 0u32;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i96cc1f1ca3cd4be5(cx, fp.wrapping_add(5120), v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 2])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words2(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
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
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v112 = add_r(splat(v110 as u32), a3);
			v113 = clt_r(v112, splat(256u32 as u32));
			v114 = v113;
			v115 = and_r(v9, v114);
			v116 = bic_r(v9, v114);
			v117 = any(&v115);
			if v117 {
				v121 = a0.wrapping_add(336u64);
				v125 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v115, v112), 4);
				v126 = sx64(v125);
				v128 = shl64(sx64(v125), (1u64 as u32) % 64);
				v131 = eor_r(v128, sar64(v126, ((63i64 as i64) as u32) % 64));
				v134 = v131;
				break 'b30;
			} else {
				v134 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v135 = bsl_w(v116, splat64(0u64 as u64), v134);
			if v117 {
				(v146, v147, v148) = (v115, v135, splat(1u32 as u32));
				'l33: loop {
					v149 = any(&v146);
					if v149 {
						v152 = ge64(v147, splat64(128u64 as u64));
						v153 = and_r(v146, v152);
						v154 = any(&v153);
						if v154 {
							v158 = bsl_r(v153, add_r(v148, splat(1u32 as u32)), v148);
							if v154 {
								v162 = bsl_w(v153, shr64(v147, (7u64 as u32) % 64), v147);
								(v146, v147, v148) = (v153, v162, v158);
								continue 'l33;
							} else {
								v139 = v158;
								break 'b34;
							}
						} else {
							v139 = v148;
							break 'b34;
						}
					} else {
						v139 = v148;
						break 'b34;
					}
				}
			} else {
				v139 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v140 = bsl_r(v116, splat(0u32 as u32), v139);
			v141 = (fp as u64).wrapping_add(2816);
			v142 = (fp as u64).wrapping_add(8192);
			ibbc9a0705ec8ed6d(cx, fp.wrapping_add(5120), v9, v140, a3, a4, a5, v141.wrapping_sub(v142));
			if v48 {
				v167 = v113;
				break 'b41;
			} else {
				v167 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v168 = v167;
			v169 = and_r(v9, v168);
			v170 = any(&v169);
			if v170 {
				v172 = add_r(splat(a2 as u32), v111);
				v173 = fla((fp as u64).wrapping_add(2816), 8);
				v174 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v176 = idaca70592dabdca0(cx, fp.wrapping_add(5120), v169, a1, add_r(v172, v174), v135);
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v179 = fla((fp as u64).wrapping_add(2820), 8);
			v180 = ld_u32(((fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v181 = add_r(v111, v180);
			v182 = any(&v9);
			if v182 {
				v184 = v110.wrapping_add(a4);
				if v182 {
					if ((v184 < 256u32)) {
						(v110, v111) = (v184, v181);
						continue 'l23;
					} else {
						break 'b51;
					}
				} else {
					break 'b51;
				}
			} else {
				break 'b51;
			}
		}
		'b126: {
			if ((v37 == 0u32)) {
				'b61: {
					v193 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v194 = (v193 as u32);
					v195 = (v194 as u64);
					if ((v195 >= 128u64)) {
						(v200, v201) = (1u32, v195);
						'l60: loop {
							v202 = v200.wrapping_add(1u32);
							if v182 {
								v209 = v201.wrapping_shr(7u64 as u32);
								if v182 {
									if ((v209 >= 128u64)) {
										(v200, v201) = (v202, v209);
										continue 'l60;
									} else {
										v204 = v202;
										break 'b61;
									}
								} else {
									v204 = v202;
									break 'b61;
								}
							} else {
								v204 = v202;
								break 'b61;
							}
						}
					} else {
						v204 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v205 = (0u32 < v194);
					if v205 {
						(v217, v218) = (0u32, v204);
						'l74: loop {
							'b93: {
								v219 = a0.wrapping_add(1360u64);
								v222 = v219.wrapping_add((((v217 as u64)).wrapping_mul(16u64)));
								v224 = (((v222.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v226 = ((v224 as u64)).wrapping_shl(1u64 as u32);
								v229 = (v226 ^ ((v224.wrapping_shr((63i64 as i64) as u32) as u64)));
								if ((v229 >= 128u64)) {
									(v236, v237) = (1u32, v229);
									'l92: loop {
										v238 = v236.wrapping_add(1u32);
										if v182 {
											v248 = v237.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v248 >= 128u64)) {
													(v236, v237) = (v238, v248);
													continue 'l92;
												} else {
													v240 = v238;
													break 'b93;
												}
											} else {
												v240 = v238;
												break 'b93;
											}
										} else {
											v240 = v238;
											break 'b93;
										}
									}
								} else {
									v240 = 1u32;
									break 'b93;
								}
							}
							'b110: {
								v242 = (((v222.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v243 = (v242 as u64);
								if ((v243 >= 128u64)) {
									(v256, v257) = (1u32, v243);
									'l109: loop {
										v258 = v256.wrapping_add(1u32);
										if v182 {
											v266 = v257.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v266 >= 128u64)) {
													(v256, v257) = (v258, v266);
													continue 'l109;
												} else {
													v260 = v258;
													break 'b110;
												}
											} else {
												v260 = v258;
												break 'b110;
											}
										} else {
											v260 = v258;
											break 'b110;
										}
									}
								} else {
									v260 = 1u32;
									break 'b110;
								}
							}
							v262 = v218.wrapping_add(v240.wrapping_add(v260));
							if v182 {
								v274 = v217.wrapping_add(1u32);
								if v182 {
									if ((v274 < v194)) {
										(v217, v218) = (v274, v262);
										continue 'l74;
									} else {
										v232 = v262;
										break 'b75;
									}
								} else {
									v232 = v262;
									break 'b75;
								}
							} else {
								v232 = v262;
								break 'b75;
							}
						}
					} else {
						v232 = v204;
						break 'b75;
					}
				}
				'b94: {
					if v48 {
						v282 = ceq_r(a3, splat(0u32 as u32));
						v285 = v282;
						break 'b94;
					} else {
						v285 = splat(if v48 { u32::MAX } else { 0 });
						break 'b94;
					}
				}
				'b113: {
					v286 = v285;
					v287 = and_r(v9, v286);
					v288 = any(&v287);
					if v288 {
						v291 = i5122acf9e5a56634(cx, fp.wrapping_add(5120), v287, a1, add_r(splat(a2 as u32), v181), v195);
						if v288 {
							if v205 {
								(v296, v297) = (v291, 0u32);
								'l137: loop {
									v298 = a0.wrapping_add(1360u64);
									v301 = v298.wrapping_add((((v297 as u64)).wrapping_mul(16u64)));
									v303 = (((v301.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v305 = ((v303 as u64)).wrapping_shl(1u64 as u32);
									v309 = idaca70592dabdca0(cx, fp.wrapping_add(5120), v287, a1, v296, splat64(((v305 ^ ((v303.wrapping_shr((63i64 as i64) as u32) as u64)))) as u64));
									v311 = (((v301.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v313 = idaca70592dabdca0(cx, fp.wrapping_add(5120), v287, a1, v309, splat64(((v311 as u64)) as u64));
									if v288 {
										v319 = v297.wrapping_add(1u32);
										if v288 {
											if ((v319 < v194)) {
												(v296, v297) = (v313, v319);
												continue 'l137;
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									} else {
										break 'b113;
									}
								}
							} else {
								break 'b113;
							}
						} else {
							break 'b113;
						}
					} else {
						break 'b113;
					}
				}
				v294 = add_r(v181, splat(v232 as u32));
				v327 = v294;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v330 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v331 = (v330 as u32);
					(v335, v336, v337) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v338 = any(&v335);
							if v338 {
								v344 = clt_r(v336, splat(v331 as u32));
								v345 = and_r(v335, v344);
								v346 = any(&v345);
								if v346 {
									v349 = a0.wrapping_add(18768u64);
									v352 = add64(splat64(v349 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v354 = ld_u64((0u64.wrapping_add((v349 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v345, v336), 16);
									v355 = ne64(v354, splat64((-1i64 as i64) as u64));
									v356 = v355;
									v357 = and_r(v345, v356);
									v359 = ld_u64(base_on(&v357, 0u64.wrapping_add((v349 as u64)).wrapping_add(8u64)), ix_on(v357, v336), 16);
									v362 = and_r(v355, lt64s(splat64((0i64 as i64) as u64), v359));
									v363 = bic_r(v345, v362);
									v366 = bsl_r(v345, add_r(v337, bsl_r(v363, splat(0u32 as u32), splat(1u32 as u32))), v337);
									if v346 {
										v369 = add_r(v336, splat(a4 as u32));
										(v335, v336, v337) = (v345, v369, v366);
										continue 'l62;
									} else {
										v340 = v366;
										break 'b78;
									}
								} else {
									v340 = v337;
									break 'b78;
								}
							} else {
								v340 = v337;
								break 'b78;
							}
						}
						'b95: {
							v341 = i61bcfa55701745d2(cx, fp.wrapping_add(5120), v9, v340, a3, a4, a5);
							if v48 {
								v372 = ceq_r(a3, splat(0u32 as u32));
								v375 = v372;
								break 'b95;
							} else {
								v375 = splat(if v48 { u32::MAX } else { 0 });
								break 'b95;
							}
						}
						'b114: {
							v376 = v375;
							v377 = and_r(v9, v376);
							v378 = any(&v377);
							if v378 {
								v380 = add_r(splat(a2 as u32), v181);
								v382 = i5122acf9e5a56634(cx, fp.wrapping_add(5120), v377, a1, v380, ((v341 as u64)));
								break 'b114;
							} else {
								break 'b114;
							}
						}
						'b139: {
							v385 = (v341 as u64);
							if ((v385 >= 128u64)) {
								(v388, v389) = (1u32, v385);
								'l138: loop {
									v390 = v388.wrapping_add(1u32);
									if v182 {
										v398 = v389.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v398 >= 128u64)) {
												(v388, v389) = (v390, v398);
												continue 'l138;
											} else {
												v392 = v390;
												break 'b139;
											}
										} else {
											v392 = v390;
											break 'b139;
										}
									} else {
										v392 = v390;
										break 'b139;
									}
								}
							} else {
								v392 = 1u32;
								break 'b139;
							}
						}
						v393 = add_r(v181, splat(v392 as u32));
						if ((0u32 < v331)) {
							(v406, v407) = (0u32, v393);
							'l157: loop {
								'b170: {
									v408 = add_r(splat(v406 as u32), a3);
									v409 = clt_r(v408, splat(v331 as u32));
									v410 = v409;
									v411 = and_r(v9, v410);
									v412 = a0.wrapping_add(18768u64);
									v415 = add64(splat64(v412 as u64), mul64(cat_w(v408, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v416 = add64(v415, splat64(0u64 as u64));
									v417 = ld_u64(base_on(&v411, 0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)), ix_on(v411, v408), 16);
									v419 = and_r(v409, ne64(v417, splat64((-1i64 as i64) as u64)));
									v420 = v419;
									v421 = and_r(v9, v420);
									v422 = add64(v415, splat64(8u64 as u64));
									v423 = ld_u64(base_on(&v421, 0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)), ix_on(v421, v408), 16);
									v425 = and_r(v419, lt64s(splat64((0i64 as i64) as u64), v423));
									v426 = v425;
									v427 = and_r(v9, v426);
									v428 = bic_r(v9, v426);
									v429 = any(&v427);
									if v429 {
										v433 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v427, v408), 16);
										v434 = v433;
										(v443, v444, v445) = (v427, v434, splat(1u32 as u32));
										'l169: loop {
											'b183: {
												v446 = any(&v443);
												if v446 {
													v453 = ge64(v444, splat64(128u64 as u64));
													v454 = and_r(v443, v453);
													v455 = any(&v454);
													if v455 {
														v459 = bsl_r(v454, add_r(v445, splat(1u32 as u32)), v445);
														if v455 {
															v463 = bsl_w(v454, shr64(v444, (7u64 as u32) % 64), v444);
															(v443, v444, v445) = (v454, v463, v459);
															continue 'l169;
														} else {
															v448 = v459;
															break 'b183;
														}
													} else {
														v448 = v445;
														break 'b183;
													}
												} else {
													v448 = v445;
													break 'b183;
												}
											}
											v449 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v427, v408), 16);
											v450 = v449;
											(v466, v467, v468) = (v427, v450, splat(1u32 as u32));
											'l192: loop {
												'b205: {
													v469 = any(&v466);
													if v469 {
														v475 = ge64(v467, splat64(128u64 as u64));
														v476 = and_r(v466, v475);
														v477 = any(&v476);
														if v477 {
															v481 = bsl_r(v476, add_r(v468, splat(1u32 as u32)), v468);
															if v477 {
																v485 = bsl_w(v476, shr64(v467, (7u64 as u32) % 64), v467);
																(v466, v467, v468) = (v476, v485, v481);
																continue 'l192;
															} else {
																v471 = v481;
																break 'b205;
															}
														} else {
															v471 = v468;
															break 'b205;
														}
													} else {
														v471 = v468;
														break 'b205;
													}
												}
												v472 = add_r(v448, v471);
												v437 = v472;
												break 'b170;
											}
										}
									} else {
										v437 = splat(v25 as u32);
										break 'b170;
									}
								}
								'b184: {
									v438 = bsl_r(v428, splat(0u32 as u32), v437);
									v439 = (fp as u64).wrapping_add(3840);
									ibbc9a0705ec8ed6d(cx, fp.wrapping_add(5120), v9, v438, a3, a4, a5, v439.wrapping_sub(v142));
									if v48 {
										v490 = v425;
										break 'b184;
									} else {
										v490 = splat(if v48 { u32::MAX } else { 0 });
										break 'b184;
									}
								}
								'b200: {
									v491 = v490;
									v492 = and_r(v9, v491);
									v493 = any(&v492);
									if v493 {
										v495 = add_r(splat(a2 as u32), v407);
										v496 = fla((fp as u64).wrapping_add(3840), 8);
										v497 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
										v498 = add_r(v495, v497);
										v499 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v492, v408), 16);
										v501 = idaca70592dabdca0(cx, fp.wrapping_add(5120), v492, a1, v498, v499);
										v502 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v492, v408), 16);
										v504 = idaca70592dabdca0(cx, fp.wrapping_add(5120), v492, a1, v501, v502);
										break 'b200;
									} else {
										break 'b200;
									}
								}
								v507 = fla((fp as u64).wrapping_add(3844), 8);
								v508 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
								v509 = add_r(v407, v508);
								if v182 {
									v511 = v406.wrapping_add(a4);
									if v182 {
										if ((v511 < v331)) {
											(v406, v407) = (v511, v509);
											continue 'l157;
										} else {
											v327 = v509;
											break 'b126;
										}
									} else {
										v327 = v509;
										break 'b126;
									}
								} else {
									v327 = v509;
									break 'b126;
								}
							}
						} else {
							v327 = v393;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v333 = (v37 == 1u32);
						if v333 {
							v519 = a0.wrapping_add(2384u64);
							v523 = v519;
							break 'b71;
						} else {
							v521 = a0.wrapping_add(51536u64);
							v523 = v521;
							break 'b71;
						}
					}
					'b91: {
						if v333 {
							v527 = 4096u32;
							break 'b91;
						} else {
							v527 = 8192u32;
							break 'b91;
						}
					}
					(v529, v530, v531) = (v9, a3, splat(0u32 as u32));
					'l96: loop {
						'b117: {
							v532 = any(&v529);
							if v532 {
								v538 = clt_r(v530, splat(v527 as u32));
								v539 = and_r(v529, v538);
								v540 = any(&v539);
								if v540 {
									v546 = ld_u32((0u64.wrapping_add((v523 as u64))) as *const u8, ix_on(v539, v530), 4);
									v548 = cne_r(v546, splat(0u32 as u32));
									v549 = bic_r(v539, v548);
									v552 = bsl_r(v539, add_r(v531, bsl_r(v549, splat(0u32 as u32), splat(1u32 as u32))), v531);
									if v540 {
										v555 = add_r(v530, splat(a4 as u32));
										(v529, v530, v531) = (v539, v555, v552);
										continue 'l96;
									} else {
										v534 = v552;
										break 'b117;
									}
								} else {
									v534 = v531;
									break 'b117;
								}
							} else {
								v534 = v531;
								break 'b117;
							}
						}
						'b140: {
							v535 = i61bcfa55701745d2(cx, fp.wrapping_add(5120), v9, v534, a3, a4, a5);
							if v48 {
								v558 = ceq_r(a3, splat(0u32 as u32));
								v561 = v558;
								break 'b140;
							} else {
								v561 = splat(if v48 { u32::MAX } else { 0 });
								break 'b140;
							}
						}
						'b160: {
							v562 = v561;
							v563 = and_r(v9, v562);
							v564 = any(&v563);
							if v564 {
								v566 = add_r(splat(a2 as u32), v181);
								v568 = i5122acf9e5a56634(cx, fp.wrapping_add(5120), v563, a1, v566, ((v535 as u64)));
								if v333 {
									v575 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v577 = ((v575 as u64)).wrapping_shl(1u64 as u32);
									v581 = i5122acf9e5a56634(cx, fp.wrapping_add(5120), v563, a1, v568, ((v577 ^ ((v575.wrapping_shr((63i64 as i64) as u32) as u64)))));
									break 'b160;
								} else {
									break 'b160;
								}
							} else {
								break 'b160;
							}
						}
						'b172: {
							v571 = (v535 as u64);
							if ((v571 >= 128u64)) {
								(v584, v585) = (1u32, v571);
								'l171: loop {
									v586 = v584.wrapping_add(1u32);
									if v182 {
										v592 = v585.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v592 >= 128u64)) {
												(v584, v585) = (v586, v592);
												continue 'l171;
											} else {
												v588 = v586;
												break 'b172;
											}
										} else {
											v588 = v586;
											break 'b172;
										}
									} else {
										v588 = v586;
										break 'b172;
									}
								}
							} else {
								v588 = 1u32;
								break 'b172;
							}
						}
						'b189: {
							if v333 {
								v601 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v603 = ((v601 as u64)).wrapping_shl(1u64 as u32);
								v606 = (v603 ^ ((v601.wrapping_shr((63i64 as i64) as u32) as u64)));
								if ((v606 >= 128u64)) {
									(v616, v617) = (1u32, v606);
									'l197: loop {
										v618 = v616.wrapping_add(1u32);
										if v182 {
											v622 = v617.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v622 >= 128u64)) {
													(v616, v617) = (v618, v622);
													continue 'l197;
												} else {
													v610 = v618;
													break 'b189;
												}
											} else {
												v610 = v618;
												break 'b189;
											}
										} else {
											v610 = v618;
											break 'b189;
										}
									}
								} else {
									v610 = 1u32;
									break 'b189;
								}
							} else {
								v610 = 0u32;
								break 'b189;
							}
						}
						v613 = (words2(add_r(v181, splat(v588.wrapping_add(v610) as u32)))[first(&v9) & 7] as u32);
						v614 = id7880cf3c0ce1379(cx, fp.wrapping_add(5120), v9, v523, v527, a1, a2, v613, a3, a4, a5);
						v327 = v614;
						break 'b126;
					}
				}
			}
		}
		return v327;
	}
}

/// `wv_wsettle`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i713210531aac78a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<4>, a9: R<2>, a10: R<2>, a11: R<2>, a12: R<4>, a13: u32, a14: u32, a15: u32) -> R<2> {
	let mut v9: R<2>;
	let mut v28: R<2>;
	let mut v37: bool;
	let mut v41: i64;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<4>;
	let mut v119: R<2>;
	let mut v127: R<2>;
	let mut v132: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v204: bool;
	let mut v202: bool;
	let mut v209: bool;
	let mut v207: bool;
	let mut v213: bool;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v274: R<4>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v307: R<4>;
	let mut v310: R<2>;
	let mut v312: R<4>;
	let mut v317: R<2>;
	let mut v320: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v329: R<2>;
	'b3: {
		v9 = k;
		v28 = R([vdupq_n_u32(0); 2]);
		v37 = false;
		v41 = 0i64;
		v42 = ibffcd7d91d235dc5(cx, fp.wrapping_add(14848), v9, a0, a1, a2, a3, a4, a5, a6, a7, a9, a10, a11, a14, a15);
		v43 = add64(a12, splat64(4u64 as u64));
		v44 = lda_u32(v43, v9);
		v46 = lda_u32(add64(a12, splat64(16u64 as u64)), v9);
		v47 = iee6ef0ae0f286d11(cx, fp.wrapping_add(14848), v9, a0, a1, a2, a3, a4, a5, a6, a7, a9, a10, v44, v46, a14, a15);
		v48 = lda_u32(v43, v9);
		v49 = fla((fp as u64).wrapping_add(24320), 296);
		v50 = (l64(a0)[first(&v9) & 7] as u64);
		v52 = eq64(a0, splat64(v50 as u64));
		v53 = bic_r(v9, v52);
		v54 = (l64(a1)[first(&v9) & 7] as u64);
		v56 = eq64(a1, splat64(v54 as u64));
		v57 = bic_r(v9, v56);
		v58 = orr_r(v53, v57);
		v59 = (l64(a2)[first(&v9) & 7] as u64);
		v61 = eq64(a2, splat64(v59 as u64));
		v62 = bic_r(v9, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a3)[first(&v9) & 7] as u64);
		v66 = eq64(a3, splat64(v64 as u64));
		v67 = bic_r(v9, v66);
		v68 = orr_r(v63, v67);
		v69 = (l64(a4)[first(&v9) & 7] as u64);
		v71 = eq64(a4, splat64(v69 as u64));
		v72 = bic_r(v9, v71);
		v73 = orr_r(v68, v72);
		v74 = (l64(a5)[first(&v9) & 7] as u64);
		v76 = eq64(a5, splat64(v74 as u64));
		v77 = bic_r(v9, v76);
		v78 = orr_r(v73, v77);
		v79 = (l64(a6)[first(&v9) & 7] as u64);
		v81 = eq64(a6, splat64(v79 as u64));
		v82 = bic_r(v9, v81);
		v83 = orr_r(v78, v82);
		v84 = any(&v83);
		if v84 {
			v86 = (fp as u64).wrapping_add(24320);
			v87 = (fp as u64).wrapping_add(61952);
			ibbf70c3a3e62f040(cx, fp.wrapping_add(34304), v9, a0, a1, a2, a3, a4, a5, a6, v86.wrapping_sub(v87));
			break 'b3;
		} else {
			v91 = (fp as u64).wrapping_add(24320);
			v92 = (fp as u64).wrapping_add(61952);
			i622fa9e6e32ee41e(cx, fp.wrapping_add(34304), v9, v50, v54, v59, v64, v69, v74, v79, v91.wrapping_sub(v92));
			break 'b3;
		}
	}
	'b6: {
		v100 = i470d1f8bf1e0ff91(cx, fp.wrapping_add(34304), v9, v49, a9, add_r(a10, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v48)))));
		v101 = add64(a7, splat64(320u64 as u64));
		v102 = lda_u32(v101, v9);
		v104 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v102));
		v105 = add64(a7, splat64(324u64 as u64));
		v106 = lda_u32(v105, v9);
		v109 = add_r(v104, mul_r(mul_r(splat(8u32 as u32), v106), v42));
		v110 = add_r(v48, splat(1u32 as u32));
		v115 = add64(a7, cat_w(add_r(v109, mul_r(splat(8u32 as u32), add_r(v110, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
		sta_u64_o(v115, v9, cat_w(v47, R([vdupq_n_u32(0); 2])));
		v119 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v9);
		sta_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v119, a9), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v9, splat(1879048190u32 as u32));
		v127 = i76755c68db15d97a(cx, fp.wrapping_add(14848), v9, a7, v47);
		v132 = lda_u64_o(add64(a7, cat_w(add_r(v127, mul_r(splat(8u32 as u32), v110)), R([vdupq_n_u32(0); 2]))), v9);
		v135 = lo::<2, 4>(shr64(v132, (32u64 as u32) % 64));
		v136 = mul_r(splat(4u32 as u32), v42);
		v141 = add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v136, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
		v142 = lda_u32(v141, v9);
		v143 = (a13 != 5u32);
		if v143 {
			v145 = cgt_r(v135, splat(0u32 as u32));
			v148 = v145;
			break 'b6;
		} else {
			v148 = splat(if v143 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b9: {
		v149 = v148;
		v150 = and_r(v9, v149);
		v151 = any(&v150);
		if v151 {
			v153 = lda_u32(a12, v150);
			v154 = i76755c68db15d97a(cx, fp.wrapping_add(14848), v150, a7, v47);
			v160 = lda_u64_o(add64(a7, cat_w(add_r(v154, mul_r(splat(8u32 as u32), add_r(v48, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v150);
			v162 = ceq_r(v153, splat(3u32 as u32));
			v163 = bic_r(v150, v162);
			v165 = and_r(lt64s(v160, v100), splat(1));
			v170 = bsl_r(v150, cne_r(bsl_r(v163, and_r(lt64s(v100, v160), splat(1)), v165), R([vdupq_n_u32(0); 2])), v148);
			v173 = v170;
			break 'b9;
		} else {
			v173 = v148;
			break 'b9;
		}
	}
	'b12: {
		v174 = v173;
		v175 = and_r(v9, v174);
		v176 = any(&v175);
		if v176 {
			v178 = i29f4a62821a5c6b2(cx, fp.wrapping_add(14848), v175, a7, v47, 2u32);
			{ let mut b = bits(&v175); if b != 0 { let a = l64(add64(a7, cat_w(v178, R([vdupq_n_u32(0); 2])))); let xs = words2(v142);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			sta_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v136, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v175, splat(0u32 as u32));
			sta_u32(v141, v175, splat(0u32 as u32));
			(v191, v192) = (v175, true);
			break 'b12;
		} else {
			(v191, v192) = (v28, v37);
			break 'b12;
		}
	}
	'b17: {
		v193 = bic_r(v9, v191);
		v194 = any(&v193);
		if v194 {
			'b18: {
				v196 = (a13 == 2u32);
				if v196 {
					v204 = v196;
					break 'b18;
				} else {
					v202 = (a13 == 5u32);
					v204 = v202;
					break 'b18;
				}
			}
			'b21: {
				if v204 {
					v209 = v204;
					break 'b21;
				} else {
					v207 = (a13 == 6u32);
					v209 = v207;
					break 'b21;
				}
			}
			'b24: {
				if v209 {
					v213 = v143;
					break 'b24;
				} else {
					v213 = v209;
					break 'b24;
				}
			}
			'b27: {
				if v213 {
					v215 = i76755c68db15d97a(cx, fp.wrapping_add(14848), v193, a7, v47);
					v217 = lda_u32(add64(a12, splat64(8u64 as u64)), v193);
					v218 = i59b42e35f4bed637(cx, fp.wrapping_add(14848), v193, a8, a7, v215, v217, v48, v100);
					v221 = v218;
					break 'b27;
				} else {
					v221 = splat(4294967295u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				v222 = cne_r(v221, splat(4294967295u32 as u32));
				v223 = v222;
				v224 = and_r(v193, v223);
				v225 = bic_r(v193, v223);
				v226 = any(&v224);
				if v226 {
					v228 = add_r(v221, splat(8u32 as u32));
					v230 = lda_u32(add64(a8, splat64(384u64 as u64)), v224);
					v236 = lda_u32_o(add64(a8, cat_w(add_r(v228, mul_r(splat(8u32 as u32), add_r(v230, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v224);
					v237 = cat_w(v236, R([vdupq_n_u32(0); 2]));
					v240 = v237;
					break 'b30;
				} else {
					v240 = splat64(v41 as u64);
					break 'b30;
				}
			}
			v241 = bsl_w(v225, splat64((0i64 as i64) as u64), v240);
			v244 = add64(v241, sx64(v142));
			v246 = lt64s(v244, splat64((0i64 as i64) as u64));
			v247 = and_r(v193, v246);
			v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), splat(if v192 { u32::MAX } else { 0 }));
			v249 = orr_r(v191, v247);
			v250 = bic_r(v193, v249);
			v251 = any(&v250);
			if v251 {
				'b35: {
					v257 = add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v136, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
					sta_u32_o(v257, v250, (lo::<2, 4>(v241)));
					v260 = lt64s(splat64((0i64 as i64) as u64), v241);
					v262 = and_r(v222, v260);
					v263 = and_r(v250, v262);
					v264 = any(&v263);
					if v264 {
						v267 = add_r(v221, splat(8u32 as u32));
						v269 = lda_u32(add64(a8, splat64(384u64 as u64)), v263);
						v274 = add64(a8, cat_w(add_r(v267, mul_r(splat(8u32 as u32), add_r(v269, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v274, v263, (lo::<2, 4>(v244)));
						break 'b35;
					} else {
						break 'b35;
					}
				}
				'b38: {
					v279 = eq64(v241, splat64((0i64 as i64) as u64));
					v282 = and_r(v279, lt64s(splat64((0i64 as i64) as u64), v244));
					v283 = and_r(v250, v282);
					v284 = bic_r(v250, v282);
					v285 = any(&v283);
					if v285 {
						v287 = i29f4a62821a5c6b2(cx, fp.wrapping_add(14848), v283, a7, v47, 1u32);
						{ let mut b = bits(&v283); if b != 0 { let a = l64(add64(a7, cat_w(v287, R([vdupq_n_u32(0); 2])))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						v291 = i29f4a62821a5c6b2(cx, fp.wrapping_add(14848), v283, a7, v47, 3u32);
						v293 = add64(a7, cat_w(v291, R([vdupq_n_u32(0); 2])));
						v295 = { let mut b = bits(&v283); let mut o = [0; 8]; if b != 0 { let a = l64(v293); let xs = words2(add_r(v42, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v296 = lda_u32(v101, v283);
						v298 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v296));
						v299 = lda_u32(v105, v283);
						v302 = add_r(v298, mul_r(mul_r(splat(8u32 as u32), v299), v42));
						v307 = add64(a7, cat_w(add_r(v302, mul_r(splat(8u32 as u32), add_r(v110, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2])));
						sta_u64_o(v307, v283, cat_w(v295, R([vdupq_n_u32(0); 2])));
						v310 = i76755c68db15d97a(cx, fp.wrapping_add(14848), v283, a7, v47);
						v312 = add64(a7, cat_w(v310, R([vdupq_n_u32(0); 2])));
						{ let mut b = bits(&v283); if b != 0 { let a = l64(add64(v312, cat_w(mul_r(splat(8u32 as u32), add_r(v48, splat(5u32 as u32))), R([vdupq_n_u32(0); 2])))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b38;
					} else {
						break 'b38;
					}
				}
				'b43: {
					v320 = any(&v284);
					if v320 {
						v324 = and_r(v260, eq64(v244, splat64((0i64 as i64) as u64)));
						v325 = and_r(v284, v324);
						v326 = any(&v325);
						if v326 {
							v331 = i29f4a62821a5c6b2(cx, fp.wrapping_add(14848), v325, a7, v47, 1u32);
							{ let mut b = bits(&v325); if b != 0 { let a = l64(add64(a7, cat_w(v331, R([vdupq_n_u32(0); 2])))); let xs = words2(splat(4294967295u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
							break 'b43;
						} else {
							break 'b43;
						}
					} else {
						break 'b43;
					}
				}
				v329 = bsl_r(v250, splat(if true { u32::MAX } else { 0 }), v248);
				v199 = v329;
				break 'b17;
			} else {
				v199 = v248;
				break 'b17;
			}
		} else {
			v199 = splat(if v192 { u32::MAX } else { 0 });
			break 'b17;
		}
	}
	return v199;
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7137c03d971eaa02(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ifda0216f638d56dc(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i0e2e9fe770bd96dc(cx, fp.wrapping_add(56832), v99, v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				i7c01ab7a53887ba9(cx, fp.wrapping_add(56832), v99, v111, v108, v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				id078272466add6b3(cx, fp.wrapping_add(56832), v99, splat64(v120 as u64), v102, v126, v127.wrapping_sub(v128));
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				i1735f9ef814ed48c(cx, fp.wrapping_add(56832), v99, v102, v121, splat64(v117 as u64), v131, v133.wrapping_sub(v134));
				i2871634cf2b30818(cx, fp.wrapping_add(56832), v99, v132, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i71962497b825bffc(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i5e0e087e59173ff2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_rule_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i71da70be176f3599(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v29: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v27: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v9 = (v8 == 4294967295u32);
		if v9 {
			v13 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b8: {
				if v9 {
					v29 = 0u32;
					break 'b8;
				} else {
					v19 = (fp as u64).wrapping_add(13568);
					v20 = (fp as u64).wrapping_add(25600);
					i9fb269cff1ab29a1(cx, fp.wrapping_add(16896), v0, a0, v8, v19.wrapping_sub(v20));
					v23 = fla((fp as u64).wrapping_add(13568), 80);
					v24 = (l64(v23)[first(&v0) & 7] as u64);
					core::ptr::copy((v24 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
					v27 = (((v19.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v29 = v27;
					break 'b8;
				}
			}
			v30 = cge_r(a1, splat(v29 as u32));
			v13 = v30;
			break 'b3;
		}
	}
	'b9: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v32 = ibb9ec9bac089ce05(cx, fp.wrapping_add(7680), v15, a0, v8, a1);
			v34 = bsl_r(v15, ceq_r(v32, R([vdupq_n_u32(0); 2])), v13);
			v37 = v34;
			break 'b9;
		} else {
			v37 = v13;
			break 'b9;
		}
	}
	v38 = v37;
	v39 = and_r(v0, v38);
	v40 = bic_r(v0, v39);
	return bsl_r(v40, a1, splat(4294967295u32 as u32));
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7206713b24d9e912(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = i058cded1815f5b9a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = i058cded1815f5b9a(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `i128_max`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i723feb5461a690f3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	v0 = k;
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a1, splat64(8u64 as u64));
	v9 = lda_u64(v8, v0);
	v10 = lt64s(v7, v9);
	v11 = v10;
	v12 = bic_r(v0, v11);
	v13 = lda_u64(v6, v12);
	v14 = lda_u64(v8, v12);
	v15 = eq64(v13, v14);
	v16 = v15;
	v17 = and_r(v12, v16);
	v18 = lda_u64(a0, v17);
	v19 = lda_u64(a1, v17);
	v23 = orr_r(v10, and_r(v15, lt64(v18, v19)));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v23);
	v26 = lda_u64(a1, v24);
	v27 = lda_u64(a0, v25);
	v28 = bsl_w(v25, v27, v26);
	v29 = lda_u64(v8, v24);
	v30 = lda_u64(v6, v25);
	v31 = bsl_w(v25, v30, v29);
	v32 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v28, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v31, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v37 = fla((fp as u64).wrapping_add(1024), 4);
	v39 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(4096), &v0, 16);
	return ;
}

/// `doc_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i725ca86c121a0045(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: R<4>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = if4efe24dd03617c6(cx, fp.wrapping_add(19456), v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = if4efe24dd03617c6(cx, fp.wrapping_add(19456), v3, a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = if4efe24dd03617c6(cx, fp.wrapping_add(19456), v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = if4efe24dd03617c6(cx, fp.wrapping_add(19456), v3, a0, v26);
	v28 = fla((fp as u64).wrapping_add(7168), 184);
	v29 = (fp as u64).wrapping_add(7168);
	v30 = (fp as u64).wrapping_add(27136);
	i3cbaf80f488f5746(cx, fp.wrapping_add(19456), v3, v13, v14, v17, v19, v21, v24, v27, v29.wrapping_sub(v30));
	v33 = fla((fp as u64).wrapping_add(13312), 184);
	cpyb((fp as u64).wrapping_add(13312).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(7168), &v3, 184);
	return ;
}

/// `ch_pv_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7288ac8290fcf54c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v18: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v31: i64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v41: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v63: R<2>;
	let mut v58: u32;
	let mut v65: u32;
	let mut v71: u32;
	let mut v74: i64;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	'b5: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v26 = (((a2.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2 as u64)) as *const i64).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v26 == 2u32)) {
			v41 = (((a1.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v41 != 0u32)) {
				if ((v30 != 1u32)) {
					if ((a3 == 0u32)) {
						(v51, v52, v53, v54) = (v12, 4294967294u32, v3, a3);
						break 'b5;
					} else {
						v58 = a3.wrapping_sub(1u32);
						(v51, v52, v53, v54) = (v3, v18, v12, v58);
						break 'b5;
					}
				} else {
					(v51, v52, v53, v54) = (v3, v18, v12, a3);
					break 'b5;
				}
			} else {
				(v51, v52, v53, v54) = (v3, v18, v12, a3);
				break 'b5;
			}
		} else {
			(v51, v52, v53, v54) = (v3, v18, v12, a3);
			break 'b5;
		}
	}
	'b14: {
		v55 = any(&v51);
		if v55 {
			if ((v30 == 2u32)) {
				v65 = if any(&v51) { 4294967295u32 } else { v52 };
				v63 = splat(v65 as u32);
				break 'b14;
			} else {
				if v55 {
					v71 = (((a1.wrapping_add(((v28.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
					v74 = ((((v71 & 1008u32)).wrapping_shr(4u32 as u32)) as i64);
					v75 = i649bb6a043170dc2(cx, fp.wrapping_add(10752), v51, a0, v31, v33, true, (0i64 as i64), (0i64 as i64));
					(v78, v79, v80, v81, v82) = (v51, v75, v53, splat(v54 as u32), splat(v52 as u32));
					'l17: loop {
						'b22: {
							v83 = any(&v78);
							if v83 {
								v91 = cne_r(v79, splat(4294967295u32 as u32));
								v92 = and_r(v78, v91);
								v93 = any(&v92);
								if v93 {
									'b27: {
										v96 = iffb22864493bab36(cx, fp.wrapping_add(10752), v92, a0, a1, v26, v28, v79);
										v97 = ceq_r(v96, R([vdupq_n_u32(0); 2]));
										v98 = v97;
										v99 = bic_r(v92, v98);
										v100 = any(&v99);
										if v100 {
											'b28: {
												v103 = (v30 == 1u32);
												if v103 {
													v123 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(18432), v99, a0, v35, v79, 3u32);
													v125 = bsl_r(v99, eq64(v123, splat64(v74 as u64)), splat(if v103 { u32::MAX } else { 0 }));
													v128 = v125;
													break 'b28;
												} else {
													v128 = splat(if v103 { u32::MAX } else { 0 });
													break 'b28;
												}
											}
											v129 = bsl_r(v99, v128, v97);
											v106 = v129;
											break 'b27;
										} else {
											v106 = v97;
											break 'b27;
										}
									}
									v107 = v106;
									v108 = and_r(v92, v107);
									v109 = bic_r(v92, v108);
									v110 = bic_r(v109, v80);
									v112 = ceq_r(v81, splat(0u32 as u32));
									v113 = and_r(v110, v112);
									v114 = bsl_r(v113, v79, v82);
									v115 = orr_r(v80, v113);
									v116 = bic_r(v110, v108);
									v117 = bic_r(v116, v115);
									v119 = bsl_r(v117, sub_r(v81, splat(1u32 as u32)), v81);
									v120 = bic_r(v92, v115);
									v121 = any(&v120);
									if v121 {
										v131 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(18432), v120, a0, v35, v79, 2u32);
										v132 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(18432), v120, a0, v35, v79, 3u32);
										v133 = i78cbf48cb9688446(cx, fp.wrapping_add(10752), v120, a0, v31, v33, false, v131, v132);
										(v78, v79, v80, v81, v82) = (v120, v133, v115, v119, v114);
										continue 'l17;
									} else {
										(v85, v86) = (v115, v114);
										break 'b22;
									}
								} else {
									(v85, v86) = (v80, v82);
									break 'b22;
								}
							} else {
								(v85, v86) = (v80, v82);
								break 'b22;
							}
						}
						v87 = bic_r(v51, v85);
						v88 = bsl_r(v87, splat(4294967295u32 as u32), v86);
						v63 = v88;
						break 'b14;
					}
				} else {
					v63 = splat(v52 as u32);
					break 'b14;
				}
			}
		} else {
			v63 = splat(v52 as u32);
			break 'b14;
		}
	}
	return v63;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i72aa3ab776aae9a9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v46: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<2, 4>(v17);
			v20 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
			v21 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v23 = orr_r(v21, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v24 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v26 = orr_r(v24, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v36 = eor_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v38 = eor_r(v34, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v40 = eor_r(v36, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 2]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i2cbefc6f0da446a4(cx, fp.wrapping_add(0), v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `wave_gate_lowest_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i72b47d4ec2c729c1(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i6d505aefe9f6eca2(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i72d013424501da2e(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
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
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `sk_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7384f871f0ef5b8b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v8: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v84: u32;
	let mut v92: R<4>;
	let mut v93: u32;
	let mut v116: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v158: R<2>;
	let mut v159: u64;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v210: R<4>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<4>;
	let mut v185: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v193: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v443: R<4>;
	let mut v448: R<2>;
	let mut v244: R<4>;
	let mut v245: bool;
	let mut v230: R<2>;
	let mut v232: R<4>;
	let mut v292: R<2>;
	let mut v293: u64;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v298: bool;
	let mut v290: bool;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v303: R<4>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v268: R<4>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v335: R<4>;
	let mut v338: R<4>;
	let mut v339: bool;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v361: R<2>;
	let mut v362: u64;
	let mut v363: R<4>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v342: u64;
	let mut v366: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v274: u64;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v383: R<4>;
	let mut v384: bool;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v412: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v424: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v407: R<4>;
	let mut v409: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 7] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(1024), 24);
			stj_u64(v8, a0, |j| (((fp as u64).wrapping_add(1024)).wrapping_add(j as u64 * 24)) as *mut u8);
			v37 = fla((fp as u64).wrapping_add(1032), 24);
			stj_u32(v8, a1, |j| (((fp as u64).wrapping_add(1032)).wrapping_add(j as u64 * 24)) as *mut u8);
			v39 = fla((fp as u64).wrapping_add(1036), 24);
			stj_u32(v8, a2, |j| (((fp as u64).wrapping_add(1036)).wrapping_add(j as u64 * 24)) as *mut u8);
			v41 = fla((fp as u64).wrapping_add(1040), 24);
			stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1040)).wrapping_add(j as u64 * 24)) as *mut u8);
			v43 = i026cdd93d259765b(cx, fp.wrapping_add(5632), v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = i026cdd93d259765b(cx, fp.wrapping_add(5632), v48, v35);
					v56 = v55;
					v57 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = i026cdd93d259765b(cx, fp.wrapping_add(5632), v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<2, 4>(eor_r(v96, sub64(R([vdupq_n_u32(0); 4]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 4]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v48, v35);
				v118 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(splat64(v159 as u64), v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v170, v35);
											v175 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v193 = v159.wrapping_add(1u64);
												(v158, v159, v160, v161) = (v189, v193, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v197 = ceq_r(v56, splat(1u32 as u32));
								v198 = and_r(v139, v197);
								v199 = bic_r(v139, v197);
								v200 = any(&v198);
								if v200 {
									v210 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v198, v35);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v240, v35);
														v245 = (v220 > 0u64);
														if v245 {
															v249 = bsl_r(v240, eq64(v244, splat64(0u64 as u64)), splat(if v245 { u32::MAX } else { 0 }));
															v252 = v249;
															break 'b64;
														} else {
															v252 = splat(if v245 { u32::MAX } else { 0 });
															break 'b64;
														}
													}
													'b76: {
														v256 = orr_r(v252, ge64(v244, sub64(splat64(4096u64 as u64), v221)));
														v257 = and_r(v240, v256);
														v258 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v222);
														v259 = orr_r(v223, v257);
														v260 = bic_r(v240, v259);
														v261 = any(&v260);
														if v261 {
															v264 = bsl_w(v260, add64(v221, v244), v221);
															v265 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v260, v35);
															v268 = bsl_w(v260, add64(v224, mul64(v265, v265)), v224);
															(v271, v272) = (v264, v268);
															break 'b76;
														} else {
															(v271, v272) = (v221, v224);
															break 'b76;
														}
													}
													if v261 {
														v274 = v220.wrapping_add(1u64);
														(v219, v220, v221, v222, v223, v224) = (v260, v274, v271, v258, v259, v272);
														continue 'l43;
													} else {
														(v227, v228, v229) = (v259, v258, v272);
														break 'b57;
													}
												} else {
													(v227, v228, v229) = (v223, v222, v224);
													break 'b57;
												}
											} else {
												(v227, v228, v229) = (v223, v222, v224);
												break 'b57;
											}
										}
										v230 = bic_r(v198, v227);
										v232 = bsl_w(v230, v117, v153);
										(v213, v214, v215, v216) = (v228, v227, v232, v229);
										break 'b44;
									}
								} else {
									(v213, v214, v215, v216) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v217 = any(&v199);
							if v217 {
								'b63: {
									v278 = ceq_r(v56, splat(2u32 as u32));
									v279 = and_r(v199, v278);
									v280 = bic_r(v199, v278);
									v281 = any(&v279);
									if v281 {
										(v292, v293, v294, v295, v296, v297) = (v279, 0u64, v213, v214, v215, v216);
										'l62: loop {
											'b73: {
												v298 = any(&v292);
												if v298 {
													v311 = lt64(splat64(v293 as u64), v117);
													v312 = v311;
													v313 = and_r(v292, v312);
													v314 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
													v316 = and_r(v311, v314);
													v317 = and_r(v292, v316);
													v318 = any(&v317);
													if v318 {
														v321 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v317, v35);
														v322 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v317, v35);
														v324 = ge64(v321, splat64(4294967296u64 as u64));
														v325 = and_r(v317, v324);
														v326 = bsl_r(v325, splat(if false { u32::MAX } else { 0 }), v294);
														v327 = orr_r(v295, v325);
														v328 = bic_r(v317, v327);
														v330 = lt64(splat64(0u64 as u64), v322);
														v331 = and_r(v328, v330);
														v335 = bsl_w(v331, add64(v296, splat64(1u64 as u64)), v296);
														v338 = bsl_w(v331, add64(v297, mul64(v322, v322)), v297);
														v339 = any(&v328);
														if v339 {
															v342 = v293.wrapping_add(1u64);
															(v292, v293, v294, v295, v296, v297) = (v328, v342, v326, v327, v335, v338);
															continue 'l62;
														} else {
															(v300, v301, v302, v303) = (v327, v326, v335, v338);
															break 'b73;
														}
													} else {
														(v300, v301, v302, v303) = (v295, v294, v296, v297);
														break 'b73;
													}
												} else {
													(v300, v301, v302, v303) = (v295, v294, v296, v297);
													break 'b73;
												}
											}
											v304 = bic_r(v279, v300);
											v306 = lt64(splat64(1024u64 as u64), v117);
											v307 = and_r(v304, v306);
											v308 = bsl_r(v307, splat(if false { u32::MAX } else { 0 }), v301);
											v309 = orr_r(v300, v307);
											(v286, v287, v288, v289) = (v308, v309, v302, v303);
											break 'b63;
										}
									} else {
										(v286, v287, v288, v289) = (v213, v214, v215, v216);
										break 'b63;
									}
								}
								v290 = any(&v280);
								if v290 {
									'b80: {
										v346 = ceq_r(v56, splat(3u32 as u32));
										v347 = and_r(v280, v346);
										v348 = bic_r(v280, v346);
										v349 = any(&v347);
										if v349 {
											(v361, v362, v363, v364, v365) = (v347, 0u64, splat64(0u64 as u64), v286, v287);
											'l79: loop {
												'b87: {
													v366 = any(&v361);
													if v366 {
														v373 = lt64(splat64(v362 as u64), v117);
														v374 = v373;
														v375 = and_r(v361, v374);
														v376 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
														v378 = and_r(v373, v376);
														v379 = and_r(v361, v378);
														v380 = any(&v379);
														if v380 {
															'b92: {
																v383 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v379, v35);
																v384 = (v362 > 0u64);
																if v384 {
																	v388 = bsl_r(v379, eq64(v383, splat64(0u64 as u64)), splat(if v384 { u32::MAX } else { 0 }));
																	v391 = v388;
																	break 'b92;
																} else {
																	v391 = splat(if v384 { u32::MAX } else { 0 });
																	break 'b92;
																}
															}
															'b95: {
																v395 = orr_r(v391, ge64(v383, sub64(splat64(8192u64 as u64), v363)));
																v396 = and_r(v379, v395);
																v397 = bsl_r(v396, splat(if false { u32::MAX } else { 0 }), v364);
																v398 = orr_r(v365, v396);
																v399 = bic_r(v379, v398);
																v400 = any(&v399);
																if v400 {
																	v403 = bsl_w(v399, add64(v363, v383), v363);
																	v404 = ibc35766ef2689546(cx, fp.wrapping_add(5632), v399, v35);
																	v407 = v403;
																	break 'b95;
																} else {
																	v407 = v363;
																	break 'b95;
																}
															}
															if v400 {
																v409 = v362.wrapping_add(1u64);
																(v361, v362, v363, v364, v365) = (v399, v409, v407, v397, v398);
																continue 'l79;
															} else {
																(v368, v369) = (v398, v397);
																break 'b87;
															}
														} else {
															(v368, v369) = (v365, v364);
															break 'b87;
														}
													} else {
														(v368, v369) = (v365, v364);
														break 'b87;
													}
												}
												v370 = bic_r(v347, v368);
												v371 = any(&v370);
												if v371 {
													v412 = if7dfc10672176853(cx, fp.wrapping_add(5632), v370, v79, v80, v57);
													v414 = bsl_w(v370, v412, v288);
													v415 = icbb9f74aa9893f90(cx, fp.wrapping_add(5632), v370, v57, v57);
													v417 = lt64(v116, v57);
													v418 = bic_r(v370, v417);
													v420 = lt64(v415, v116);
													v421 = bic_r(v418, v420);
													v424 = bsl_w(v370, bsl_w(v418, bsl_w(v421, v116, v415), v57), v289);
													(v354, v355, v356, v357) = (v369, v368, v414, v424);
													break 'b80;
												} else {
													(v354, v355, v356, v357) = (v369, v368, v288, v289);
													break 'b80;
												}
											}
										} else {
											(v354, v355, v356, v357) = (v286, v287, v288, v289);
											break 'b80;
										}
									}
									v358 = bsl_r(v348, splat(if false { u32::MAX } else { 0 }), v354);
									v359 = orr_r(v355, v348);
									(v203, v204, v205, v206) = (v359, v358, v356, v357);
									break 'b40;
								} else {
									(v203, v204, v205, v206) = (v287, v286, v288, v289);
									break 'b40;
								}
							} else {
								(v203, v204, v205, v206) = (v214, v213, v215, v216);
								break 'b40;
							}
						} else {
							(v203, v204, v205, v206) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v207 = bic_r(v123, v203);
					v208 = any(&v207);
					if v208 {
						v427 = cne_r(ld_u8(((fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
						v428 = ceq_r(v427, R([vdupq_n_u32(0); 2]));
						v429 = v428;
						v430 = bic_r(v207, v429);
						v431 = ld_u32(((fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
						v434 = orr_r(v428, cne_r(v431, a2));
						v435 = and_r(v207, v434);
						v436 = bsl_r(v435, splat(if false { u32::MAX } else { 0 }), v204);
						v437 = orr_r(v203, v435);
						v438 = bic_r(v207, v437);
						v439 = any(&v438);
						if v439 {
							sta_u64(a3, v438, v57);
							v443 = add64(a3, splat64(8u64 as u64));
							sta_u64(v443, v438, v205);
							sta_u64(add64(a3, splat64(16u64 as u64)), v438, v206);
							v448 = bsl_r(v438, splat(if true { u32::MAX } else { 0 }), v436);
							v53 = v448;
							break 'b5;
						} else {
							v53 = v436;
							break 'b5;
						}
					} else {
						v53 = v204;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = i8ae72e3a7233513b(cx, fp.wrapping_add(0), v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7396acb48c086101(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v44: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i05a0a2b81072f040(cx, fp.wrapping_add(27648), v2, a0, a1, a2, true, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i19f34fa7df511e7d(cx, fp.wrapping_add(27648), v2, v19, v16, v20.wrapping_sub(v21));
		v25 = (((v20.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v26 = (((v17 as u64)) as *const u32).read_unaligned();
		v27 = if4efe24dd03617c6(cx, fp.wrapping_add(27648), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v25.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
				v39 = (((v28 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v37 > v41)) {
					v48 = v37;
					break 'b6;
				} else {
					v48 = v41;
					break 'b6;
				}
			}
			v49 = (fp as u64).wrapping_add(25600);
			v50 = (fp as u64).wrapping_add(37376);
			i2fcce086e193c7fe(cx, fp.wrapping_add(27648), v2, v11, v49.wrapping_sub(v50));
			v53 = (((v49 as u64)) as *const u32).read_unaligned();
			v54 = (fp as u64).wrapping_add(26368);
			i2fcce086e193c7fe(cx, fp.wrapping_add(27648), v2, v11, v54.wrapping_sub(v50));
			v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v59 = v53.wrapping_add(v58);
			core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v61 = (((v28 as u64)) as *const u64).read_unaligned();
			v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v64 = v59.wrapping_mul(v63);
			if ((v48 > v64)) {
				v44 = v48;
				break 'b3;
			} else {
				v44 = v64;
				break 'b3;
			}
		}
	}
	return v44;
}

/// `rr_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i73c532448bdcaa96(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ie6c334f13be08b43(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i84889dff9703e1c8(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ic7d4d71f547c2a8c(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

