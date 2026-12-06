//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_encsum_items_n`, called.
pub(super) unsafe extern "C" fn ie5cbac18663aeb49(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		ia0a211cf326833a8(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v2[0], v2[1], v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v2[0], v2[1], a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v2[0], v2[1], v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = v46.wrapping_mul(v44).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `ch_mark_groups`, called.
pub(super) unsafe extern "C" fn ie5ddcd91281e4523(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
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
																v149 = i0c6f143c30c4dfdc(cx, fp.wrapping_add(5120), v1[0], v1[1], a0, v119, v52, 1u32);
																v151 = (v148 & ((!v149)));
																if ((v124 == 3u32)) {
																	if ((((v128.wrapping_shr(16u32 as u32) & 1u32)) == 0u32)) {
																		if ((((v128 & 255u32)) == 255u32)) {
																			v167 = i3dc2518ac90d20f7(cx, fp.wrapping_add(5120), v1[0], v1[1], a0, v119);
																			if ((!v167)) {
																				if ((v151 != 0u32)) {
																					v174 = i0c6f143c30c4dfdc(cx, fp.wrapping_add(5120), v1[0], v1[1], a0, v119, v52, 0u32);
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

/// `ch_lower`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ie5ee55cbe6752a8e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let mut v25: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v55: u64;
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
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v206: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v241: R<4>;
	let mut v259: R<4>;
	let mut v1525: u64;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v194: u32;
	let mut v271: R<2>;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v315: bool;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v437: R<2>;
	let mut v438: u32;
	let mut v439: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: u32;
	let mut v336: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v446: bool;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v380: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v460: bool;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v418: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v1300: R<2>;
	let mut v1301: bool;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v1351: R<2>;
	let mut v1353: R<2>;
	let mut v1354: R<2>;
	let mut v1357: R<2>;
	let mut v1358: R<2>;
	let mut v420: u32;
	let mut v474: bool;
	let mut v477: R<2>;
	let mut v1359: R<2>;
	let mut v1360: bool;
	let mut v498: R<2>;
	let mut v496: R<2>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v1523: u64;
	let mut v484: R<4>;
	let mut v1524: u64;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v1383: R<4>;
	let mut v1406: R<2>;
	let mut v1407: u32;
	let mut v1408: R<2>;
	let mut v1409: R<2>;
	let mut v1410: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: u32;
	let mut v503: R<2>;
	let mut v691: R<4>;
	let mut v1526: u64;
	let mut v693: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v1411: bool;
	let mut v504: bool;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v1422: bool;
	let mut v1413: R<2>;
	let mut v1414: R<2>;
	let mut v1415: R<2>;
	let mut v513: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: bool;
	let mut v506: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v1425: R<4>;
	let mut v1426: R<2>;
	let mut v1427: R<2>;
	let mut v1429: R<2>;
	let mut v1431: R<2>;
	let mut v1432: R<2>;
	let mut v1433: R<2>;
	let mut v1434: bool;
	let mut v1416: R<2>;
	let mut v1417: bool;
	let mut v522: u64;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v724: R<2>;
	let mut v727: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v1437: R<4>;
	let mut v1438: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v1445: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1455: R<2>;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1518: R<2>;
	let mut v1520: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v547: R<2>;
	let mut v548: u32;
	let mut v549: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v740: R<2>;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v1297: u32;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1466: R<2>;
	let mut v1467: R<2>;
	let mut v1468: R<2>;
	let mut v1469: R<2>;
	let mut v1470: R<2>;
	let mut v1471: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v550: bool;
	let mut v749: bool;
	let mut v1475: R<2>;
	let mut v1491: R<4>;
	let mut v1492: R<4>;
	let mut v1499: R<4>;
	let mut v1500: R<4>;
	let mut v1507: R<2>;
	let mut v542: u32;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v552: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: bool;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v563: u64;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v553: R<2>;
	let mut v587: R<2>;
	let mut v588: u32;
	let mut v589: R<2>;
	let mut v765: R<4>;
	let mut v766: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v1509: u32;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v590: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: bool;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v592: R<2>;
	let mut v785: R<4>;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v791: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v812: R<2>;
	let mut v584: u32;
	let mut v602: u64;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v800: u32;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v613: u32;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v620: R<2>;
	let mut v823: R<2>;
	let mut v824: u32;
	let mut v825: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v826: bool;
	let mut v627: R<2>;
	let mut v628: u32;
	let mut v629: R<2>;
	let mut v847: bool;
	let mut v828: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v902: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v630: bool;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v829: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: bool;
	let mut v639: bool;
	let mut v632: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: bool;
	let mut v935: R<2>;
	let mut v965: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v863: R<4>;
	let mut v864: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: bool;
	let mut v955: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v947: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v976: bool;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v878: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v956: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v999: R<2>;
	let mut v1002: R<2>;
	let mut v981: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: bool;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v963: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: bool;
	let mut v1090: R<2>;
	let mut v1091: R<2>;
	let mut v1094: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v671: R<2>;
	let mut v885: u32;
	let mut v1008: R<4>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: bool;
	let mut v1016: R<2>;
	let mut v1095: R<2>;
	let mut v1105: R<4>;
	let mut v1118: R<4>;
	let mut v1119: R<4>;
	let mut v1126: R<4>;
	let mut v1127: R<4>;
	let mut v1137: R<2>;
	let mut v1138: u32;
	let mut v1139: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v1023: R<4>;
	let mut v1024: R<2>;
	let mut v1026: R<2>;
	let mut v1027: R<2>;
	let mut v1028: bool;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v1140: bool;
	let mut v676: R<2>;
	let mut v678: R<2>;
	let mut v681: R<2>;
	let mut v1036: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: bool;
	let mut v1069: R<2>;
	let mut v1072: R<2>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: bool;
	let mut v1142: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1051: R<2>;
	let mut v1052: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1060: R<2>;
	let mut v1063: R<2>;
	let mut v1077: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1183: R<4>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1187: R<2>;
	let mut v1191: R<4>;
	let mut v1194: R<2>;
	let mut v1195: R<2>;
	let mut v1196: bool;
	let mut v1144: R<2>;
	let mut v1149: R<4>;
	let mut v1151: R<2>;
	let mut v1153: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1171: R<2>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v688: u32;
	let mut v1064: R<2>;
	let mut v1065: R<2>;
	let mut v1066: R<2>;
	let mut v1199: R<4>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1212: R<4>;
	let mut v1213: R<2>;
	let mut v1214: R<2>;
	let mut v1215: bool;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1261: R<2>;
	let mut v1262: R<2>;
	let mut v1263: R<2>;
	let mut v1264: bool;
	let mut v1220: R<2>;
	let mut v1222: R<2>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1229: R<2>;
	let mut v1241: R<4>;
	let mut v1242: R<4>;
	let mut v1249: R<4>;
	let mut v1250: R<4>;
	let mut v1255: R<2>;
	let mut v1256: bool;
	let mut v1268: R<2>;
	let mut v1271: R<2>;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v1274: bool;
	let mut v1294: u32;
	let mut v1277: R<2>;
	let mut v1280: R<2>;
	let mut v1281: bool;
	let mut v1284: R<2>;
	let mut v1285: R<2>;
	let mut v1288: R<2>;
	let mut v1291: R<2>;
	'b5: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v55 = (l64(a0)[first(&v25) & 7] as u64);
		v57 = eq64(a0, splat64(v55 as u64));
		v58 = bic_r(v25, v57);
		v59 = (l64(a1)[first(&v25) & 7] as u64);
		v61 = eq64(a1, splat64(v59 as u64));
		v62 = bic_r(v25, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v25) & 7] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v25, v66);
		v68 = orr_r(v63, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(8704), 56);
			v72 = i280ecbe7c48b66a6(cx, fp.wrapping_add(22528), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], v71[0], v71[1], v71[2], v71[3]);
			v74 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
			v75 = and_r(v25, v74);
			v76 = bic_r(v25, v75);
			v77 = any(&v76);
			if v77 {
				'b8: {
					v83 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
					v84 = fla((fp as u64).wrapping_add(8712), 56);
					v85 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
					v86 = fla((fp as u64).wrapping_add(8752), 56);
					v87 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
					v88 = fla((fp as u64).wrapping_add(8732), 56);
					v89 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
					v90 = ceq_r(v89, splat(0u32 as u32));
					v91 = v90;
					v92 = and_r(v76, v91);
					v93 = any(&v92);
					if v93 {
						v96 = iffe7cc77d9b3e431(cx, fp.wrapping_add(22528), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v83[0], v83[1], v83[2], v83[3], v85[0], v85[1], v85[2], v85[3]);
						v97 = bsl_r(v92, v96, v90);
						v100 = v97;
						break 'b8;
					} else {
						v100 = v90;
						break 'b8;
					}
				}
				v101 = icac7d9c8dd1a4768(cx, fp.wrapping_add(22528), v76[0], v76[1], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3]);
				v102 = i989c36a4c0028833(cx, fp.wrapping_add(22528), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3]);
				v103 = i0fa5df389109fe44(cx, fp.wrapping_add(22528), v76[0], v76[1], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3]);
				v105 = lda_u32(add64(a1, splat64(424u64 as u64)), v76);
				v106 = cat_w(v105, R([vdupq_n_u32(0); 2]));
				v108 = lda_u32(add64(a1, splat64(420u64 as u64)), v76);
				v109 = cat_w(v108, R([vdupq_n_u32(0); 2]));
				v111 = lda_u32(add64(a1, splat64(428u64 as u64)), v76);
				v112 = cat_w(v111, R([vdupq_n_u32(0); 2]));
				(v114, v115, v116, v117) = (v76, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v118 = any(&v114);
						if v118 {
							v160 = clt_r(splat(v115 as u32), v87);
							v161 = and_r(v114, v160);
							v162 = any(&v161);
							if v162 {
								'b19: {
									v165 = { let c0: R<2> = splat(v115 as u32); i769440e3db6c9d76(cx, fp.wrapping_add(22528), v161[0], v161[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], c0[0], c0[1]) };
									v166 = ief6228c4397394d5(cx, fp.wrapping_add(22528), v161[0], v161[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v165[0], v165[1]);
									v167 = id2785084b1d40e74(cx, fp.wrapping_add(22528), v161[0], v161[1], a1[0], a1[1], a1[2], a1[3], v166[0], v166[1], v166[2], v166[3]);
									v169 = ceq_r(v167, R([vdupq_n_u32(0); 2]));
									v170 = and_r(v161, v169);
									v171 = any(&v170);
									if v171 {
										v175 = bsl_r(v170, add_r(v116, splat(1u32 as u32)), v116);
										v176 = fla((fp as u64).wrapping_add(8748), 56);
										v177 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v178 = cgt_r(v177, splat(0u32 as u32));
										v179 = v178;
										v180 = and_r(v170, v179);
										v181 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v184 = and_r(v178, ceq_r(v175, v181));
										v185 = and_r(v170, v184);
										v186 = bsl_r(v185, splat(v115 as u32), v117);
										(v189, v190) = (v175, v186);
										break 'b19;
									} else {
										(v189, v190) = (v116, v117);
										break 'b19;
									}
								}
								v191 = bic_r(v161, v75);
								v192 = any(&v191);
								if v192 {
									v194 = v115.wrapping_add(1u32);
									(v114, v115, v116, v117) = (v191, v194, v189, v190);
									continue 'l9;
								} else {
									(v120, v121) = (v189, v190);
									break 'b14;
								}
							} else {
								(v120, v121) = (v116, v117);
								break 'b14;
							}
						} else {
							(v120, v121) = (v116, v117);
							break 'b14;
						}
					}
					'b22: {
						v122 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v123 = ceq_r(v122, splat(0u32 as u32));
						v124 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
						v125 = and_r(v123, v124);
						v126 = v125;
						v127 = and_r(v76, v126);
						v128 = fla((fp as u64).wrapping_add(8748), 56);
						v129 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
						v132 = and_r(v125, ceq_r(v129, add_r(v120, splat(1u32 as u32))));
						v135 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v135, v76, (lo::<2, 4>(v83)));
						v140 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v140, v76, (lo::<2, 4>(v85)));
						v145 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v146 = lo::<2, 4>(v101);
						sta_u32_o(v145, v76, v146);
						v150 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v151 = add64(a0, splat64(204u64 as u64));
						v152 = lda_u32(v151, v76);
						v154 = ceq_r(v152, splat(4294967295u32 as u32));
						v155 = and_r(v76, v154);
						v156 = bic_r(v76, v155);
						v157 = any(&v156);
						if v157 {
							'b25: {
								v197 = lda_u32(v151, v156);
								v198 = (words2(v197)[first(&v156) & 7] as u32);
								v199 = i6ed8ed309a6fcf98(cx, fp.wrapping_add(30720), v156[0], v156[1], a0[0], a0[1], a0[2], a0[3], v198, 0u32, v83[0], v83[1], v83[2], v83[3]);
								v201 = ceq_r(v199, splat(4294967295u32 as u32));
								v202 = bic_r(v156, v201);
								v203 = any(&v202);
								if v203 {
									v264 = lda_u32(v151, v202);
									v265 = { let c0: R<2> = splat(1u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(30720), v202[0], v202[1], a0[0], a0[1], a0[2], a0[3], v264[0], v264[1], v199[0], v199[1], c0[0], c0[1]) };
									v267 = bsl_r(v202, (lo::<2, 4>(v265)), splat(4294967295u32 as u32));
									v270 = v267;
									break 'b25;
								} else {
									v270 = splat(4294967295u32 as u32);
									break 'b25;
								}
							}
							v271 = bsl_r(v156, v270, splat(4294967295u32 as u32));
							v206 = v271;
							break 'b22;
						} else {
							v206 = splat(4294967295u32 as u32);
							break 'b22;
						}
					}
					'b29: {
						sta_u32_o(v150, v76, v206);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v121);
						v214 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v215 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v217 = ceq_r(v215, splat(1u32 as u32));
						v218 = bic_r(v76, v217);
						v219 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v221 = ceq_r(v219, splat(2u32 as u32));
						v222 = bic_r(v218, v221);
						v223 = v100;
						v224 = bic_r(v222, v223);
						v225 = v132;
						v226 = bic_r(v224, v225);
						sta_u32_o(v214, v76, bsl_r(v218, bsl_r(v222, bsl_r(v224, bsl_r(v226, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), splat(4u32 as u32)), splat(3u32 as u32)));
						v234 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v235 = bic_r(v76, v225);
						sta_u32_o(v234, v76, add_r(v87, bsl_r(v235, splat(0u32 as u32), splat(1u32 as u32))));
						v241 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v241, v76, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v102);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, splat(0u32 as u32));
						v259 = fla((fp as u64).wrapping_add(14080), 4);
						v1525 = (fp as u64).wrapping_add(14080);
						{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v76, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v261 = and_r(v76, v225);
						v262 = any(&v261);
						if v262 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v261, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v261, v146);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v261, v102);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v261, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v261, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v261, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v261, splat(0u32 as u32));
							(v310, v311, v312, v313, v314) = (v261, 0u32, splat(0u32 as u32), v75, splat(0u32 as u32));
							'l28: loop {
								'b36: {
									v315 = any(&v310);
									if v315 {
										v324 = clt_r(splat(v311 as u32), v102);
										v325 = and_r(v310, v324);
										v326 = any(&v325);
										if v326 {
											'b46: {
												v329 = fla((fp as u64).wrapping_add(15360), 8);
												v330 = i4c900562a284a260(cx, fp.wrapping_add(22528), v325[0], v325[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v311, v329[0], v329[1], v329[2], v329[3]);
												v332 = 20u32.wrapping_add(4u32.wrapping_mul(v311));
												v336 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332) as u32)), R([vdupq_n_u32(0); 2])));
												sta_u32(v336, v325, splat(0u32 as u32));
												v339 = ceq_r(v330, splat(1u32 as u32));
												v340 = and_r(v325, v339);
												v341 = bic_r(v325, v339);
												v342 = any(&v340);
												if v342 {
													v345 = ld64n((fp as u64).wrapping_add(15360) as u64);
													v346 = { let c0: R<2> = splat(v332 as u32); ib0f11a9e51c19e3c(cx, fp.wrapping_add(22528), v340[0], v340[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], c0[0], c0[1], v345[0], v345[1], v345[2], v345[3]) };
													v348 = cne_r(v346, splat(4294967295u32 as u32));
													v349 = and_r(v340, v348);
													v350 = bic_r(v340, v348);
													v351 = bsl_r(v349, splat(3u32 as u32), v330);
													v357 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v346, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v349);
													v358 = bsl_r(v349, v357, splat(0u32 as u32));
													v359 = any(&v350);
													if v359 {
														v380 = bsl_r(v350, splat(((65024u32 | v311.wrapping_shl(16u32 as u32))) as u32), v358);
														(v362, v363) = (v351, v380);
														break 'b46;
													} else {
														(v362, v363) = (v351, v358);
														break 'b46;
													}
												} else {
													(v362, v363) = (v330, splat(0u32 as u32));
													break 'b46;
												}
											}
											'b56: {
												v365 = ceq_r(v362, splat(6u32 as u32));
												v366 = and_r(v341, v365);
												v367 = bic_r(v341, v365);
												v368 = bsl_r(v366, splat(6u32 as u32), v312);
												v369 = orr_r(v313, v366);
												v371 = ceq_r(v362, splat(0u32 as u32));
												v372 = and_r(v367, v371);
												v373 = bsl_r(v372, splat(8u32 as u32), v368);
												v374 = orr_r(v369, v372);
												v375 = bic_r(v325, v374);
												v376 = any(&v375);
												if v376 {
													v383 = ceq_r(v362, splat(4u32 as u32));
													v386 = orr_r(v383, ceq_r(v362, splat(5u32 as u32)));
													v387 = and_r(v375, v386);
													v390 = bsl_r(v387, orr_r(v314, splat(1u32.wrapping_shl(v311 as u32) as u32)), v314);
													sta_u32(v336, v375, v362);
													sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v375, v363);
													v402 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v403 = ld64n((fp as u64).wrapping_add(15360) as u64);
													sta_u32(v402, v375, (lo::<2, 4>(v403)));
													v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v332.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v411 = ld64n((fp as u64).wrapping_add(15360) as u64);
													sta_u32(v410, v375, (lo::<2, 4>(shr64(v411, (32u64 as u32) % 64))));
													v418 = v390;
													break 'b56;
												} else {
													v418 = v314;
													break 'b56;
												}
											}
											if v376 {
												v420 = v311.wrapping_add(1u32);
												(v310, v311, v312, v313, v314) = (v375, v420, v373, v374, v418);
												continue 'l28;
											} else {
												(v317, v318, v319) = (v374, v418, v373);
												break 'b36;
											}
										} else {
											(v317, v318, v319) = (v313, v314, v312);
											break 'b36;
										}
									} else {
										(v317, v318, v319) = (v313, v314, v312);
										break 'b36;
									}
								}
								v320 = bic_r(v261, v317);
								v321 = any(&v320);
								if v321 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v320, v318);
									v430 = bsl_r(v320, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v102))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v320, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v432 = bsl_r(v320, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v303, v304, v305, v306) = (v317, v430, v319, v432);
									break 'b29;
								} else {
									(v303, v304, v305, v306) = (v317, splat(12u32 as u32), v319, splat(if true { u32::MAX } else { 0 }));
									break 'b29;
								}
							}
						} else {
							(v303, v304, v305, v306) = (v75, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b29;
						}
					}
					v307 = bic_r(v76, v303);
					v308 = any(&v307);
					if v308 {
						(v437, v438, v439, v440, v441, v442, v443, v444, v445) = (v307, 0u32, splat64(0u64 as u64), v304, v303, v305, splat(v36 as u32), splat(v36 as u32), v306);
						'l37: loop {
							'b49: {
								v446 = any(&v437);
								if v446 {
									v455 = clt_r(splat(v438 as u32), v87);
									v456 = and_r(v437, v455);
									v457 = any(&v456);
									if v457 {
										'b57: {
											v460 = (v438 == 0u32);
											if v460 {
												v464 = bsl_r(v456, cne_r(v121, splat(4294967295u32 as u32)), splat(if v460 { u32::MAX } else { 0 }));
												v467 = v464;
												break 'b57;
											} else {
												v467 = splat(if v460 { u32::MAX } else { 0 });
												break 'b57;
											}
										}
										'b67: {
											v468 = v467;
											v469 = and_r(v456, v468);
											v470 = bic_r(v456, v468);
											v471 = bsl_r(v469, v121, splat(4294967295u32 as u32));
											v472 = any(&v470);
											if v472 {
												'b70: {
													v474 = (v438 > 0u32);
													if v474 {
														v498 = splat(if v474 { u32::MAX } else { 0 });
														break 'b70;
													} else {
														v496 = bsl_r(v470, cne_r(v121, splat(4294967295u32 as u32)), splat(if v474 { u32::MAX } else { 0 }));
														v498 = v496;
														break 'b70;
													}
												}
												v499 = orr_r(v498, v132);
												(v501, v502, v503) = (v470, 0u32, v471);
												'l74: loop {
													'b87: {
														v504 = any(&v501);
														if v504 {
															v513 = clt_r(splat(v502 as u32), v87);
															v517 = and_r(and_r(v513, ceq_r(v503, splat(4294967295u32 as u32))), v499);
															v518 = and_r(v501, v517);
															v519 = any(&v518);
															if v519 {
																'b103: {
																	v522 = (v502 as u64);
																	v525 = eq64(and_r(shr64(v439, (v522 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v526 = v525;
																	v527 = and_r(v518, v526);
																	v528 = any(&v527);
																	if v528 {
																		v531 = i51c88304a5b03f40(cx, fp.wrapping_add(22528), v527[0], v527[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], a4[0], a4[1], v440[0], v440[1], v502, v100[0], v100[1], v132[0], v132[1], v101[0], v101[1], v101[2], v101[3]);
																		v532 = bsl_r(v527, v531, v525);
																		v535 = v532;
																		break 'b103;
																	} else {
																		v535 = v525;
																		break 'b103;
																	}
																}
																v536 = v535;
																v537 = and_r(v518, v536);
																v538 = bsl_r(v537, splat(v502 as u32), v503);
																v539 = bic_r(v518, v441);
																v540 = any(&v539);
																if v540 {
																	v542 = v502.wrapping_add(1u32);
																	(v501, v502, v503) = (v539, v542, v538);
																	continue 'l74;
																} else {
																	v506 = v538;
																	break 'b87;
																}
															} else {
																v506 = v503;
																break 'b87;
															}
														} else {
															v506 = v503;
															break 'b87;
														}
													}
													v507 = bic_r(v470, v441);
													v509 = ceq_r(v506, splat(4294967295u32 as u32));
													v510 = and_r(v507, v509);
													v511 = any(&v510);
													if v511 {
														(v547, v548, v549) = (v510, 0u32, v506);
														'l104: loop {
															'b117: {
																v550 = any(&v547);
																if v550 {
																	v555 = clt_r(splat(v548 as u32), v87);
																	v558 = and_r(v555, ceq_r(v549, splat(4294967295u32 as u32)));
																	v559 = and_r(v547, v558);
																	v560 = any(&v559);
																	if v560 {
																		'b130: {
																			v563 = (v548 as u64);
																			v566 = eq64(and_r(shr64(v439, (v563 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v567 = v566;
																			v568 = and_r(v559, v567);
																			v569 = any(&v568);
																			if v569 {
																				v572 = { let c0: R<2> = splat(v548 as u32); i4c194019df4bceb4(cx, fp.wrapping_add(22528), v568[0], v568[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], c0[0], c0[1], v439[0], v439[1], v439[2], v439[3], a4[0], a4[1], v440[0], v440[1]) };
																				v574 = bsl_r(v568, ceq_r(v572, R([vdupq_n_u32(0); 2])), v566);
																				v577 = v574;
																				break 'b130;
																			} else {
																				v577 = v566;
																				break 'b130;
																			}
																		}
																		v578 = v577;
																		v579 = and_r(v559, v578);
																		v580 = bsl_r(v579, splat(v548 as u32), v549);
																		v581 = bic_r(v559, v441);
																		v582 = any(&v581);
																		if v582 {
																			v584 = v548.wrapping_add(1u32);
																			(v547, v548, v549) = (v581, v584, v580);
																			continue 'l104;
																		} else {
																			v552 = v580;
																			break 'b117;
																		}
																	} else {
																		v552 = v549;
																		break 'b117;
																	}
																} else {
																	v552 = v549;
																	break 'b117;
																}
															}
															v553 = bic_r(v510, v441);
															(v587, v588, v589) = (v553, 0u32, v552);
															'l125: loop {
																'b142: {
																	v590 = any(&v587);
																	if v590 {
																		v594 = clt_r(splat(v588 as u32), v87);
																		v597 = and_r(v594, ceq_r(v589, splat(4294967295u32 as u32)));
																		v598 = and_r(v587, v597);
																		v599 = any(&v598);
																		if v599 {
																			v602 = (v588 as u64);
																			v606 = eq64(and_r(shr64(v439, (v602 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v607 = and_r(v598, v606);
																			v608 = bsl_r(v607, splat(v588 as u32), v589);
																			v609 = bic_r(v598, v441);
																			v610 = any(&v609);
																			if v610 {
																				v613 = v588.wrapping_add(1u32);
																				(v587, v588, v589) = (v609, v613, v608);
																				continue 'l125;
																			} else {
																				v592 = v608;
																				break 'b142;
																			}
																		} else {
																			v592 = v589;
																			break 'b142;
																		}
																	} else {
																		v592 = v589;
																		break 'b142;
																	}
																}
																'b153: {
																	if a7 {
																		v616 = if18355db90dafe05(cx, fp.wrapping_add(22528), v553[0], v553[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v592[0], v592[1]);
																		v617 = bsl_r(v553, v616, splat(if a7 { u32::MAX } else { 0 }));
																		v620 = v617;
																		break 'b153;
																	} else {
																		v620 = splat(if a7 { u32::MAX } else { 0 });
																		break 'b153;
																	}
																}
																v621 = v620;
																v622 = and_r(v553, v621);
																v623 = any(&v622);
																if v623 {
																	(v627, v628, v629) = (v622, 0u32, splat(4294967295u32 as u32));
																	'l162: loop {
																		'b178: {
																			v630 = any(&v627);
																			if v630 {
																				'b186: {
																					v639 = (v628 < 64u32);
																					if v639 {
																						v643 = bsl_r(v627, ceq_r(v629, splat(4294967295u32 as u32)), splat(if v639 { u32::MAX } else { 0 }));
																						v646 = v643;
																						break 'b186;
																					} else {
																						v646 = splat(if v639 { u32::MAX } else { 0 });
																						break 'b186;
																					}
																				}
																				v647 = v646;
																				v648 = and_r(v627, v647);
																				v649 = any(&v648);
																				if v649 {
																					'b209: {
																						v654 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v628 as u32)), R([vdupq_n_u32(0); 2]))), v648);
																						v655 = v654;
																						v656 = clt_r(v655, v87);
																						v661 = and_r(v656, eq64(and_r(shrv64(v439, and_r(lo::<2, 4>(cat_w(v654, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																						v662 = v661;
																						v663 = and_r(v648, v662);
																						v664 = any(&v663);
																						if v664 {
																							v667 = if18355db90dafe05(cx, fp.wrapping_add(22528), v663[0], v663[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v655[0], v655[1]);
																							v668 = bsl_r(v663, v667, v661);
																							v671 = v668;
																							break 'b209;
																						} else {
																							v671 = v661;
																							break 'b209;
																						}
																					}
																					'b222: {
																						v672 = v671;
																						v673 = and_r(v648, v672);
																						v674 = any(&v673);
																						if v674 {
																							v676 = i4c194019df4bceb4(cx, fp.wrapping_add(22528), v673[0], v673[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v655[0], v655[1], v439[0], v439[1], v439[2], v439[3], a4[0], a4[1], v440[0], v440[1]);
																							v678 = bsl_r(v673, ceq_r(v676, R([vdupq_n_u32(0); 2])), v671);
																							v681 = v678;
																							break 'b222;
																						} else {
																							v681 = v671;
																							break 'b222;
																						}
																					}
																					v682 = v681;
																					v683 = and_r(v648, v682);
																					v684 = bsl_r(v683, v655, v629);
																					v685 = bic_r(v648, v441);
																					v686 = any(&v685);
																					if v686 {
																						v688 = v628.wrapping_add(1u32);
																						(v627, v628, v629) = (v685, v688, v684);
																						continue 'l162;
																					} else {
																						v632 = v684;
																						break 'b178;
																					}
																				} else {
																					v632 = v629;
																					break 'b178;
																				}
																			} else {
																				v632 = v629;
																				break 'b178;
																			}
																		}
																		v633 = bic_r(v622, v441);
																		v635 = cne_r(v632, splat(4294967295u32 as u32));
																		v636 = and_r(v633, v635);
																		v637 = bsl_r(v636, v632, v592);
																		v477 = v637;
																		break 'b67;
																	}
																} else {
																	v477 = v592;
																	break 'b67;
																}
															}
														}
													} else {
														v477 = v506;
														break 'b67;
													}
												}
											} else {
												v477 = v471;
												break 'b67;
											}
										}
										'b75: {
											v481 = bsl_w(v456, orr_r(v439, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v477, R([vdupq_n_u32(0); 2]))), splat(63)))), v439);
											v482 = i769440e3db6c9d76(cx, fp.wrapping_add(22528), v456[0], v456[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v477[0], v477[1]);
											v483 = fla((fp as u64).wrapping_add(15616), 4);
											v1523 = (fp as u64).wrapping_add(15616);
											v484 = fla((fp as u64).wrapping_add(15872), 4);
											v1524 = (fp as u64).wrapping_add(15872);
											i64ec28a5368664a4(cx, fp.wrapping_add(22528), v456[0], v456[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1], v1523, v1524);
											v486 = ief6228c4397394d5(cx, fp.wrapping_add(22528), v456[0], v456[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1]);
											v487 = ib8e6c8afd31b6705(cx, fp.wrapping_add(22528), v456[0], v456[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1]);
											v488 = ifbeb735be32a407c(cx, fp.wrapping_add(22528), v456[0], v456[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1]);
											v490 = eq64(v486, v112);
											v491 = and_r(v456, v490);
											v492 = any(&v491);
											if v492 {
												v691 = fla((fp as u64).wrapping_add(16896), 4);
												v1526 = (fp as u64).wrapping_add(16896);
												{ let v = v440; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v491, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v693 = idda706bb42dc0993(cx, fp.wrapping_add(22528), v491[0], v491[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v440[0], v440[1], v83[0], v83[1], v83[2], v83[3], v85[0], v85[1], v85[2], v85[3], v482[0], v482[1], v1525, v1526);
												v695 = cne_r(v693, splat(0u32 as u32));
												v696 = and_r(v491, v695);
												v697 = bsl_r(v696, v693, v442);
												v698 = orr_r(v441, v696);
												v699 = bic_r(v491, v698);
												v700 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16896)).wrapping_add(0) as *const u32).add(4 * r))));
												v701 = bsl_r(v699, v700, v440);
												(v704, v705, v706, v707) = (v699, v698, v701, v697);
												break 'b75;
											} else {
												(v704, v705, v706, v707) = (v34, v441, v440, v442);
												break 'b75;
											}
										}
										'b90: {
											v708 = bic_r(v456, v704);
											v709 = bic_r(v708, v705);
											v710 = any(&v709);
											if v710 {
												'b99: {
													if v460 {
														v724 = bsl_r(v709, cne_r(v121, splat(4294967295u32 as u32)), splat(if v460 { u32::MAX } else { 0 }));
														v727 = v724;
														break 'b99;
													} else {
														v727 = splat(if v460 { u32::MAX } else { 0 });
														break 'b99;
													}
												}
												v728 = ceq_r(v121, splat(4294967295u32 as u32));
												v729 = eq64(v486, v106);
												v731 = orr_r(v728, v729);
												v732 = bic_r(v709, v731);
												v733 = v727;
												v734 = bic_r(v732, v733);
												v736 = clt_r(v477, v121);
												v737 = bic_r(v734, v736);
												v740 = bsl_r(v732, bsl_r(v734, bsl_r(v737, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v742, v743, v744, v745, v746, v747, v748) = (v709, 0u32, v707, v705, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v444);
												'l105: loop {
													'b120: {
														v749 = any(&v742);
														if v749 {
															v760 = clt_r(splat(v743 as u32), v488);
															v761 = and_r(v742, v760);
															v762 = any(&v761);
															if v762 {
																'b135: {
																	v765 = fla((fp as u64).wrapping_add(18176), 8);
																	v766 = { let c0: R<2> = splat(v743 as u32); id97df4763cc588d4(cx, fp.wrapping_add(22528), v761[0], v761[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1], c0[0], c0[1], v765[0], v765[1], v765[2], v765[3]) };
																	v768 = ceq_r(v766, splat(0u32 as u32));
																	v769 = and_r(v761, v768);
																	v770 = bsl_r(v769, splat(8u32 as u32), v744);
																	v771 = orr_r(v745, v769);
																	v772 = bic_r(v761, v771);
																	v773 = any(&v772);
																	if v773 {
																		'b143: {
																			v776 = ceq_r(v766, splat(1u32 as u32));
																			v777 = v776;
																			v778 = and_r(v772, v777);
																			v779 = any(&v778);
																			if v779 {
																				v785 = ld64n((fp as u64).wrapping_add(18176) as u64);
																				v786 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(22528), v778[0], v778[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v706[0], v706[1], v785[0], v785[1], v785[2], v785[3]);
																				v788 = bsl_r(v778, ceq_r(v786, splat(4294967295u32 as u32)), v776);
																				v791 = v788;
																				break 'b143;
																			} else {
																				v791 = v776;
																				break 'b143;
																			}
																		}
																		v792 = v791;
																		v793 = and_r(v772, v792);
																		v794 = bsl_r(v793, splat(if true { u32::MAX } else { 0 }), v746);
																		v796 = ceq_r(v766, splat(6u32 as u32));
																		v797 = and_r(v772, v796);
																		v798 = bsl_r(v797, splat(if true { u32::MAX } else { 0 }), v747);
																		(v782, v783) = (v794, v798);
																		break 'b135;
																	} else {
																		(v782, v783) = (v746, v747);
																		break 'b135;
																	}
																}
																if v773 {
																	v800 = v743.wrapping_add(1u32);
																	(v742, v743, v744, v745, v746, v747, v748) = (v772, v800, v770, v771, v782, v783, v766);
																	continue 'l105;
																} else {
																	(v751, v752, v753, v754, v755) = (v771, v770, v782, v783, v766);
																	break 'b120;
																}
															} else {
																(v751, v752, v753, v754, v755) = (v745, v744, v746, v747, v748);
																break 'b120;
															}
														} else {
															(v751, v752, v753, v754, v755) = (v745, v744, v746, v747, v748);
															break 'b120;
														}
													}
													v756 = bic_r(v709, v751);
													v757 = any(&v756);
													if v757 {
														'b146: {
															v803 = v729;
															v804 = bic_r(v756, v803);
															v805 = any(&v804);
															if v805 {
																v808 = i6e568d29ed083069(cx, fp.wrapping_add(22528), v804[0], v804[1], a1[0], a1[1], a1[2], a1[3], v487[0], v487[1], v487[2], v487[3], v488[0], v488[1]);
																v809 = bsl_r(v804, v808, splat(4294967295u32 as u32));
																v812 = v809;
																break 'b146;
															} else {
																v812 = splat(4294967295u32 as u32);
																break 'b146;
															}
														}
														'b155: {
															v813 = and_r(v756, v803);
															v814 = any(&v813);
															if v814 {
																(v823, v824, v825) = (v813, 0u32, splat(4294967295u32 as u32));
																'l154: loop {
																	'b165: {
																		v826 = any(&v823);
																		if v826 {
																			'b171: {
																				v847 = (v824 < 6u32);
																				if v847 {
																					v851 = bsl_r(v823, ceq_r(v825, splat(4294967295u32 as u32)), splat(if v847 { u32::MAX } else { 0 }));
																					v854 = v851;
																					break 'b171;
																				} else {
																					v854 = splat(if v847 { u32::MAX } else { 0 });
																					break 'b171;
																				}
																			}
																			v855 = v854;
																			v856 = and_r(v823, v855);
																			v857 = any(&v856);
																			if v857 {
																				'b197: {
																					v863 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v824))) as u64)) as u64));
																					v864 = lda_u32(v863, v856);
																					v866 = ne64(cat_w(v864, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v867 = v866;
																					v868 = and_r(v856, v867);
																					v869 = any(&v868);
																					if v869 {
																						v872 = lda_u32(v863, v868);
																						v875 = bsl_r(v868, eq64(cat_w(v872, R([vdupq_n_u32(0); 2])), v487), v866);
																						v878 = v875;
																						break 'b197;
																					} else {
																						v878 = v866;
																						break 'b197;
																					}
																				}
																				v879 = v878;
																				v880 = and_r(v856, v879);
																				v881 = bsl_r(v880, splat(v824 as u32), v825);
																				v882 = bic_r(v856, v751);
																				v883 = any(&v882);
																				if v883 {
																					v885 = v824.wrapping_add(1u32);
																					(v823, v824, v825) = (v882, v885, v881);
																					continue 'l154;
																				} else {
																					v828 = v881;
																					break 'b165;
																				}
																			} else {
																				v828 = v825;
																				break 'b165;
																			}
																		} else {
																			v828 = v825;
																			break 'b165;
																		}
																	}
																	v829 = bic_r(v813, v751);
																	v831 = ceq_r(v828, splat(4294967295u32 as u32));
																	v832 = and_r(v829, v831);
																	v833 = bsl_r(v832, splat(7u32 as u32), v752);
																	v834 = orr_r(v751, v832);
																	v835 = bic_r(v829, v704);
																	v836 = bic_r(v835, v834);
																	v838 = orr_r(v753, v754);
																	v839 = and_r(v836, v838);
																	v840 = bsl_r(v839, splat(5u32 as u32), v833);
																	v841 = orr_r(v834, v839);
																	v842 = bic_r(v836, v704);
																	v843 = bic_r(v842, v841);
																	v844 = bsl_r(v843, splat(5u32 as u32), v443);
																	v845 = bsl_r(v843, v828, v755);
																	(v818, v819, v820, v821) = (v840, v841, v844, v845);
																	break 'b155;
																}
															} else {
																(v818, v819, v820, v821) = (v752, v751, v443, v755);
																break 'b155;
															}
														}
														'b168: {
															if v805 {
																v889 = eq64(v486, v109);
																v890 = and_r(v804, v889);
																v891 = bic_r(v804, v889);
																v894 = and_r(ceq_r(v727, R([vdupq_n_u32(0); 2])), v753);
																v895 = and_r(v890, v894);
																v896 = bsl_r(v895, splat(4u32 as u32), v818);
																v897 = orr_r(v819, v895);
																v898 = bic_r(v890, v704);
																v899 = bic_r(v898, v897);
																v900 = bic_r(v899, v733);
																v902 = bsl_r(v899, bsl_r(v900, splat(4u32 as u32), splat(1u32 as u32)), v820);
																v904 = ceq_r(v812, splat(4294967295u32 as u32));
																v905 = bic_r(v899, v904);
																v907 = bsl_r(v899, bsl_r(v905, v812, splat(255u32 as u32)), v821);
																v908 = bsl_r(v899, splat(1u32 as u32), splat(0u32 as u32));
																v909 = any(&v891);
																if v909 {
																	'b183: {
																		v921 = and_r(v754, v124);
																		v924 = orr_r(v753, and_r(v921, ceq_r(v132, R([vdupq_n_u32(0); 2]))));
																		v925 = v924;
																		v926 = bic_r(v891, v925);
																		v927 = any(&v926);
																		if v927 {
																			'b191: {
																				v930 = v124;
																				v931 = and_r(v926, v930);
																				v932 = any(&v931);
																				if v932 {
																					'b198: {
																						v949 = eq64(v487, v101);
																						v950 = v949;
																						v951 = bic_r(v931, v950);
																						v952 = any(&v951);
																						if v952 {
																							v958 = i35656c89cf128206(cx, fp.wrapping_add(22528), v951[0], v951[1], a0[0], a0[1], a0[2], a0[3], v487[0], v487[1], v487[2], v487[3]);
																							v959 = bsl_r(v951, v958, v949);
																							v962 = v959;
																							break 'b198;
																						} else {
																							v962 = v949;
																							break 'b198;
																						}
																					}
																					v963 = bsl_r(v931, v962, v124);
																					v955 = v963;
																					break 'b191;
																				} else {
																					v955 = v124;
																					break 'b191;
																				}
																			}
																			v956 = bsl_r(v926, v955, v924);
																			v935 = v956;
																			break 'b183;
																		} else {
																			v935 = v924;
																			break 'b183;
																		}
																	}
																	v938 = orr_r(v727, and_r(v935, v445));
																	v939 = bic_r(v891, v938);
																	v940 = v935;
																	v941 = bic_r(v939, v940);
																	v944 = bsl_r(v891, bsl_r(v939, bsl_r(v941, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v902);
																	v945 = bic_r(v891, v904);
																	v947 = bsl_r(v891, bsl_r(v945, v812, splat(255u32 as u32)), v907);
																	(v912, v913, v914, v915, v916) = (v897, v944, v947, v908, v896);
																	break 'b168;
																} else {
																	(v912, v913, v914, v915, v916) = (v897, v902, v907, v908, v896);
																	break 'b168;
																}
															} else {
																(v912, v913, v914, v915, v916) = (v819, v820, v821, splat(0u32 as u32), v818);
																break 'b168;
															}
														}
														v917 = bic_r(v756, v704);
														v918 = bic_r(v917, v912);
														v919 = any(&v918);
														if v919 {
															'b194: {
																v965 = ceq_r(v913, splat(1u32 as u32));
																v968 = orr_r(v965, ceq_r(v913, splat(2u32 as u32)));
																v969 = and_r(v918, v968);
																v970 = any(&v969);
																if v970 {
																	'b199: {
																		v974 = ceq_r(v812, splat(4294967295u32 as u32));
																		v975 = bic_r(v969, v974);
																		v976 = any(&v975);
																		if v976 {
																			v988 = ceq_r(v812, splat(2u32 as u32));
																			v989 = bic_r(v975, v988);
																			v991 = ceq_r(v812, splat(3u32 as u32));
																			v992 = bic_r(v989, v991);
																			v994 = ceq_r(v812, splat(6u32 as u32));
																			v995 = bic_r(v992, v994);
																			v999 = bsl_r(v975, bsl_r(v989, bsl_r(v992, bsl_r(v995, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1002 = v999;
																			break 'b199;
																		} else {
																			v1002 = splat(4294967295u32 as u32);
																			break 'b199;
																		}
																	}
																	'b212: {
																		v1004 = cne_r(v1002, splat(4294967295u32 as u32));
																		v1005 = and_r(v969, v1004);
																		v1006 = any(&v1005);
																		if v1006 {
																			v1008 = fla((fp as u64).wrapping_add(19968), 8);
																			v1009 = id97df4763cc588d4(cx, fp.wrapping_add(22528), v1005[0], v1005[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1], v1002[0], v1002[1], v1008[0], v1008[1], v1008[2], v1008[3]);
																			v1011 = ceq_r(v1009, splat(1u32 as u32));
																			v1012 = and_r(v1005, v1011);
																			v1013 = any(&v1012);
																			if v1013 {
																				v1023 = ld64n((fp as u64).wrapping_add(19968) as u64);
																				v1024 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(22528), v1012[0], v1012[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v706[0], v706[1], v1023[0], v1023[1], v1023[2], v1023[3]);
																				v1026 = cne_r(v1024, splat(4294967295u32 as u32));
																				v1027 = and_r(v1012, v1026);
																				v1028 = any(&v1027);
																				if v1028 {
																					'b231: {
																						v1036 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1024, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1027);
																						v1038 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1036.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1039 = clt_r(v1038, splat(6u32 as u32));
																						v1040 = v1039;
																						v1041 = and_r(v1027, v1040);
																						v1042 = any(&v1041);
																						if v1042 {
																							v1046 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1036.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1048 = ceq_r(v1038, splat(2u32 as u32));
																							v1049 = bic_r(v1041, v1048);
																							v1051 = ceq_r(v1038, splat(3u32 as u32));
																							v1052 = bic_r(v1049, v1051);
																							v1054 = ceq_r(v1038, splat(6u32 as u32));
																							v1055 = bic_r(v1052, v1054);
																							v1060 = bsl_r(v1041, ceq_r(v1046, bsl_r(v1049, bsl_r(v1052, bsl_r(v1055, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1039);
																							v1063 = v1060;
																							break 'b231;
																						} else {
																							v1063 = v1039;
																							break 'b231;
																						}
																					}
																					v1064 = v1063;
																					v1065 = and_r(v1027, v1064);
																					v1066 = bsl_r(v1065, v1036, splat(4294967295u32 as u32));
																					v1016 = v1066;
																					break 'b212;
																				} else {
																					v1016 = splat(4294967295u32 as u32);
																					break 'b212;
																				}
																			} else {
																				v1016 = splat(4294967295u32 as u32);
																				break 'b212;
																			}
																		} else {
																			v1016 = splat(4294967295u32 as u32);
																			break 'b212;
																		}
																	}
																	'b225: {
																		v1018 = cne_r(v1016, splat(4294967295u32 as u32));
																		v1019 = and_r(v969, v1018);
																		v1020 = bic_r(v969, v1018);
																		v1021 = any(&v1019);
																		if v1021 {
																			v1069 = bsl_r(v1019, and_r(v1016, splat(255u32 as u32)), splat(255u32 as u32));
																			v1072 = v1069;
																			break 'b225;
																		} else {
																			v1072 = splat(255u32 as u32);
																			break 'b225;
																		}
																	}
																	v1077 = orr_r(ceq_r(and_r(v100, ceq_r(v812, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v727);
																	v1078 = and_r(v1020, v1077);
																	v1079 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1080 = bsl_r(v1078, v1079, splat(4294967295u32 as u32));
																	v1081 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
																	v1082 = bsl_r(v1078, v1081, v1072);
																	v1083 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
																	{ let v = add_r(v1083, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1078, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v979, v980) = (v1080, v1082);
																	break 'b194;
																} else {
																	(v979, v980) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b194;
																}
															}
															'b208: {
																v981 = i62120d567cfde102(cx, fp.wrapping_add(22528), v918[0], v918[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1]);
																v983 = ceq_r(v981, splat(4294967295u32 as u32));
																v984 = bic_r(v918, v983);
																v985 = any(&v984);
																if v985 {
																	v1090 = lda_u32(add64(a1, cat_w(add_r(v981, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v984);
																	v1091 = bsl_r(v984, v1090, splat(0u32 as u32));
																	v1094 = v1091;
																	break 'b208;
																} else {
																	v1094 = splat(0u32 as u32);
																	break 'b208;
																}
															}
															v1095 = i2d38cd7310394343(cx, fp.wrapping_add(22528), v918[0], v918[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1]);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v706)), R([vdupq_n_u32(0); 2]))), v918, v913);
															v1105 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1105, v918, (lo::<2, 4>(v487)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v918, v488);
															v1118 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1119 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
															sta_u32(v1118, v918, (lo::<2, 4>(v1119)));
															v1126 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1127 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
															sta_u32(v1126, v918, (lo::<2, 4>(v1127)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v918, v979);
															(v1137, v1138, v1139) = (v918, 0u32, splat(0u32 as u32));
															'l213: loop {
																'b228: {
																	v1140 = any(&v1137);
																	if v1140 {
																		v1178 = clt_r(splat(v1138 as u32), v488);
																		v1179 = and_r(v1137, v1178);
																		v1180 = any(&v1179);
																		if v1180 {
																			'b236: {
																				v1183 = fla((fp as u64).wrapping_add(20736), 8);
																				v1184 = { let c0: R<2> = splat(v1138 as u32); id97df4763cc588d4(cx, fp.wrapping_add(22528), v1179[0], v1179[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v482[0], v482[1], c0[0], c0[1], v1183[0], v1183[1], v1183[2], v1183[3]) };
																				v1185 = add_r(v706, splat(8u32 as u32));
																				v1187 = add_r(v1185, splat(4u32.wrapping_mul(v1138) as u32));
																				v1191 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1187)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1191, v1179, splat(0u32 as u32));
																				v1194 = ceq_r(v1184, splat(1u32 as u32));
																				v1195 = and_r(v1179, v1194);
																				v1196 = any(&v1195);
																				if v1196 {
																					v1199 = ld64n((fp as u64).wrapping_add(20736) as u64);
																					v1200 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(22528), v1195[0], v1195[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v1187[0], v1187[1], v1199[0], v1199[1], v1199[2], v1199[3]);
																					v1201 = cne_r(v1200, splat(4294967295u32 as u32));
																					v1204 = and_r(v1201, cge_r(v1200, v706));
																					v1205 = and_r(v1195, v1204);
																					v1206 = bic_r(v1195, v1204);
																					v1207 = bsl_r(v1205, splat(3u32 as u32), v1184);
																					v1212 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1200, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1213 = lda_u32(v1212, v1205);
																					v1214 = bsl_r(v1205, v1213, splat(0u32 as u32));
																					v1215 = any(&v1206);
																					if v1215 {
																						v1258 = v1201;
																						v1259 = and_r(v1206, v1258);
																						v1260 = bic_r(v1206, v1258);
																						v1261 = bsl_r(v1259, splat(2u32 as u32), v1207);
																						v1262 = lda_u32(v1212, v1259);
																						v1263 = bsl_r(v1259, v1262, v1214);
																						v1264 = any(&v1260);
																						if v1264 {
																							'b243: {
																								v1268 = and_r(v100, cne_r(v812, splat(4294967295u32 as u32)));
																								v1271 = and_r(v1268, splat(if ((v1138 == 0u32)) { u32::MAX } else { 0 }));
																								v1272 = and_r(v1260, v1271);
																								v1273 = bic_r(v1260, v1271);
																								v1274 = any(&v1272);
																								if v1274 {
																									v1277 = bsl_r(v1272, splat(65535u32 as u32), v1263);
																									v1280 = v1277;
																									break 'b243;
																								} else {
																									v1280 = v1263;
																									break 'b243;
																								}
																							}
																							v1281 = any(&v1273);
																							if v1281 {
																								v1284 = ceq_r(v812, splat(4294967295u32 as u32));
																								v1285 = bic_r(v1273, v1284);
																								v1288 = orr_r(v980, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1285, v812, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1291 = bsl_r(v1273, orr_r(v1288, splat(v1138.wrapping_shl(16u32 as u32) as u32)), v1280);
																								(v1218, v1219) = (v1261, v1291);
																								break 'b236;
																							} else {
																								(v1218, v1219) = (v1261, v1280);
																								break 'b236;
																							}
																						} else {
																							(v1218, v1219) = (v1261, v1263);
																							break 'b236;
																						}
																					} else {
																						(v1218, v1219) = (v1207, v1214);
																						break 'b236;
																					}
																				} else {
																					(v1218, v1219) = (v1184, splat(0u32 as u32));
																					break 'b236;
																				}
																			}
																			v1220 = ceq_r(v1218, splat(2u32 as u32));
																			v1222 = orr_r(v1220, ceq_r(v1218, splat(4u32 as u32)));
																			v1225 = orr_r(v1222, ceq_r(v1218, splat(5u32 as u32)));
																			v1226 = and_r(v1179, v1225);
																			v1229 = bsl_r(v1226, orr_r(v1139, splat(1u32.wrapping_shl(v1138 as u32) as u32)), v1139);
																			sta_u32(v1191, v1179, v1218);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1179, v1219);
																			v1241 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1242 = ld64n((fp as u64).wrapping_add(20736) as u64);
																			sta_u32(v1241, v1179, (lo::<2, 4>(v1242)));
																			v1249 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1187, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1250 = ld64n((fp as u64).wrapping_add(20736) as u64);
																			sta_u32(v1249, v1179, (lo::<2, 4>(shr64(v1250, (32u64 as u32) % 64))));
																			v1255 = bic_r(v1179, v912);
																			v1256 = any(&v1255);
																			if v1256 {
																				v1294 = v1138.wrapping_add(1u32);
																				(v1137, v1138, v1139) = (v1255, v1294, v1229);
																				continue 'l213;
																			} else {
																				v1142 = v1229;
																				break 'b228;
																			}
																		} else {
																			v1142 = v1139;
																			break 'b228;
																		}
																	} else {
																		v1142 = v1139;
																		break 'b228;
																	}
																}
																v1144 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1094.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
																v1149 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1151 = orr_r(v914, R(core::array::from_fn(|r| vshlq_u32(v740.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																v1153 = orr_r(v1151, R(core::array::from_fn(|r| vshlq_u32(v915.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																v1157 = and_r(v1095, ceq_r(and_r(v1142, v1144), v1144));
																v1158 = bic_r(v918, v1157);
																sta_u32(v1149, v918, orr_r(v1153, bsl_r(v1158, splat(0u32 as u32), splat(536870912u32 as u32))));
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v706, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v918, v1142);
																v1171 = bsl_r(v918, add_r(v706, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v488))), v706);
																v1173 = ne64(v486, v106);
																v1174 = and_r(v918, v1173);
																v1175 = bsl_r(v1174, splat(if false { u32::MAX } else { 0 }), v445);
																(v714, v715, v716, v717, v718, v719) = (v912, v1171, v916, v913, v914, v1175);
																break 'b90;
															}
														} else {
															(v714, v715, v716, v717, v718, v719) = (v912, v706, v916, v913, v914, v445);
															break 'b90;
														}
													} else {
														(v714, v715, v716, v717, v718, v719) = (v751, v706, v752, v443, v755, v445);
														break 'b90;
													}
												}
											} else {
												(v714, v715, v716, v717, v718, v719) = (v705, v706, v707, v443, v444, v445);
												break 'b90;
											}
										}
										v720 = bic_r(v456, v714);
										v721 = any(&v720);
										if v721 {
											v1297 = v438.wrapping_add(1u32);
											(v437, v438, v439, v440, v441, v442, v443, v444, v445) = (v720, v1297, v481, v715, v714, v716, v717, v718, v719);
											continue 'l37;
										} else {
											(v448, v449, v450) = (v714, v715, v716);
											break 'b49;
										}
									} else {
										(v448, v449, v450) = (v441, v440, v442);
										break 'b49;
									}
								} else {
									(v448, v449, v450) = (v441, v440, v442);
									break 'b49;
								}
							}
							v451 = bic_r(v307, v448);
							v452 = any(&v451);
							if v452 {
								'b64: {
									v1300 = and_r(v451, v225);
									v1301 = any(&v1300);
									if v1301 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v449)), R([vdupq_n_u32(0); 2]))), v1300, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1300, v146);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1300, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1300, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1300, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1300, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1300, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1300, splat(0u32 as u32));
										v1351 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
										sta_u32(v241, v1300, v1351);
										v1353 = bsl_r(v1300, splat(0u32 as u32), v450);
										v1354 = orr_r(v448, v1300);
										(v1357, v1358) = (v1354, v1353);
										break 'b64;
									} else {
										(v1357, v1358) = (v448, v450);
										break 'b64;
									}
								}
								v1359 = bic_r(v451, v1357);
								v1360 = any(&v1359);
								if v1360 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v449)), R([vdupq_n_u32(0); 2]))), v1359, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1359, v146);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1359, v102);
									v1383 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									sta_u32_o(v1383, v1359, orr_r(splat(255u32 as u32), v103));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1359, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1359, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1359, splat(4294967295u32 as u32));
									(v1406, v1407, v1408, v1409, v1410) = (v1359, 0u32, v1358, v1357, splat(0u32 as u32));
									'l73: loop {
										'b84: {
											v1411 = any(&v1406);
											if v1411 {
												v1420 = clt_r(splat(v1407 as u32), v102);
												v1421 = and_r(v1406, v1420);
												v1422 = any(&v1421);
												if v1422 {
													'b102: {
														v1425 = fla((fp as u64).wrapping_add(15360), 8);
														v1426 = i4c900562a284a260(cx, fp.wrapping_add(22528), v1421[0], v1421[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v71[0], v71[1], v71[2], v71[3], v1407, v1425[0], v1425[1], v1425[2], v1425[3]);
														v1427 = add_r(v449, splat(8u32 as u32));
														v1429 = add_r(v1427, splat(4u32.wrapping_mul(v1407) as u32));
														v1431 = ceq_r(v1426, splat(1u32 as u32));
														v1432 = and_r(v1421, v1431);
														v1433 = bic_r(v1421, v1431);
														v1434 = any(&v1432);
														if v1434 {
															v1437 = ld64n((fp as u64).wrapping_add(15360) as u64);
															v1438 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(22528), v1432[0], v1432[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v449[0], v449[1], v1437[0], v1437[1], v1437[2], v1437[3]);
															v1440 = ceq_r(v1438, splat(4294967295u32 as u32));
															v1441 = and_r(v1432, v1440);
															v1442 = bsl_r(v1441, splat(6u32 as u32), v1408);
															v1443 = orr_r(v1409, v1441);
															v1444 = bic_r(v1432, v1443);
															v1445 = bsl_r(v1444, splat(2u32 as u32), v1426);
															v1451 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1438, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1444);
															v1452 = bsl_r(v1444, v1451, splat(0u32 as u32));
															(v1455, v1456, v1457, v1458) = (v1445, v1442, v1443, v1452);
															break 'b102;
														} else {
															(v1455, v1456, v1457, v1458) = (v1426, v1408, v1409, splat(0u32 as u32));
															break 'b102;
														}
													}
													'b114: {
														v1460 = ceq_r(v1455, splat(6u32 as u32));
														v1461 = and_r(v1433, v1460);
														v1462 = bic_r(v1433, v1460);
														v1463 = bsl_r(v1461, splat(6u32 as u32), v1456);
														v1464 = orr_r(v1457, v1461);
														v1466 = ceq_r(v1455, splat(0u32 as u32));
														v1467 = and_r(v1462, v1466);
														v1468 = bsl_r(v1467, splat(8u32 as u32), v1463);
														v1469 = orr_r(v1464, v1467);
														v1470 = bic_r(v1421, v1469);
														v1471 = any(&v1470);
														if v1471 {
															v1475 = bsl_r(v1470, orr_r(v1410, splat(1u32.wrapping_shl(v1407 as u32) as u32)), v1410);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1429)), R([vdupq_n_u32(0); 2]))), v1470, v1455);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1429, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1470, v1458);
															v1491 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1429, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1492 = ld64n((fp as u64).wrapping_add(15360) as u64);
															sta_u32(v1491, v1470, (lo::<2, 4>(v1492)));
															v1499 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1429, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1500 = ld64n((fp as u64).wrapping_add(15360) as u64);
															sta_u32(v1499, v1470, (lo::<2, 4>(shr64(v1500, (32u64 as u32) % 64))));
															v1507 = v1475;
															break 'b114;
														} else {
															v1507 = v1410;
															break 'b114;
														}
													}
													if v1471 {
														v1509 = v1407.wrapping_add(1u32);
														(v1406, v1407, v1408, v1409, v1410) = (v1470, v1509, v1468, v1469, v1507);
														continue 'l73;
													} else {
														(v1413, v1414, v1415) = (v1469, v1507, v1468);
														break 'b84;
													}
												} else {
													(v1413, v1414, v1415) = (v1409, v1410, v1408);
													break 'b84;
												}
											} else {
												(v1413, v1414, v1415) = (v1409, v1410, v1408);
												break 'b84;
											}
										}
										v1416 = bic_r(v1359, v1413);
										v1417 = any(&v1416);
										if v1417 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v449, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1416, v1414);
											v1518 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(4 * r))));
											sta_u32(v241, v1416, v1518);
											v1520 = bsl_r(v1416, splat(0u32 as u32), v1415);
											v81 = v1520;
											break 'b5;
										} else {
											v81 = v1415;
											break 'b5;
										}
									}
								} else {
									v81 = v1358;
									break 'b5;
								}
							} else {
								v81 = v450;
								break 'b5;
							}
						}
					} else {
						v81 = v305;
						break 'b5;
					}
				}
			} else {
				v81 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v79 = ib41460e6ca036516(cx, fp.wrapping_add(0), v25[0], v25[1], v55, v59, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], v64, a6[0], a6[1], a7);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `po_line_of`, called.
pub(super) unsafe extern "C" fn ie5f7b8e0429e43e4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	'b3: {
		v1 = k;
		v18 = 0i64;
		v19 = fla((fp as u64).wrapping_add(8192), 128);
		stj_u64(v1, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(8192)).wrapping_add(j as u64 * 128)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(8200), 128);
		stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(8200)).wrapping_add(j as u64 * 128)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(8208), 128);
		stj_u64(v1, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(8208)).wrapping_add(j as u64 * 128)) as *mut u8);
		v25 = fla((fp as u64).wrapping_add(8216), 128);
		v28 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, a5), 1);
		stj_u64(v1, sx64(v28), |j| (((fp as u64).wrapping_add(8216)).wrapping_add(j as u64 * 128)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(8224), 128);
		v33 = add_r(a5, splat(4u32 as u32));
		v36 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v33), 1);
		stj_u64(v1, sx64(v36), |j| (((fp as u64).wrapping_add(8224)).wrapping_add(j as u64 * 128)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(8240), 128);
		v41 = add_r(a5, splat(20u32 as u32));
		v44 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v41), 1);
		v46 = ceq_r(v44, splat(2u32 as u32));
		v47 = bic_r(v1, v46);
		stj_u32(v1, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8240)).wrapping_add(j as u64 * 128)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(8248), 128);
		stj_u32(v1, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((fp as u64).wrapping_add(8248)).wrapping_add(j as u64 * 128)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(8252), 128);
		stj_u32(v1, a5, |j| (((fp as u64).wrapping_add(8252)).wrapping_add(j as u64 * 128)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(8256), 128);
		v57 = add_r(a5, splat(36u32 as u32));
		v60 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v57), 1);
		v61 = add_r(a5, splat(40u32 as u32));
		v64 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v61), 1);
		v65 = add64(v19, splat64(72u64 as u64));
		v66 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i280ecbe7c48b66a6(cx, fp.wrapping_add(16384), v1[0], v1[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v60[0], v60[1], v64[0], v64[1], v65[0], v65[1], v65[2], v65[3]) };
		v67 = v66;
		v68 = bic_r(v1, v67);
		stj_u32(v1, bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8256)).wrapping_add(j as u64 * 128)) as *mut u8);
		v71 = fla((fp as u64).wrapping_add(8244), 128);
		v72 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v74 = cne_r(v72, splat(0u32 as u32));
		v75 = and_r(v1, v74);
		v76 = bic_r(v1, v74);
		v77 = fla((fp as u64).wrapping_add(8312), 128);
		v78 = ld_u32(((fp as u64).wrapping_add(8312)) as *const u8, iota(0), 128);
		stj_u32(v1, bsl_r(v76, splat(0u32 as u32), v78), |j| (((fp as u64).wrapping_add(8244)).wrapping_add(j as u64 * 128)) as *mut u8);
		v81 = fla((fp as u64).wrapping_add(8232), 128);
		v82 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v84 = cne_r(v82, splat(0u32 as u32));
		v85 = and_r(v1, v84);
		v86 = bic_r(v1, v84);
		v87 = any(&v85);
		if v87 {
			v89 = { let c0: R<4> = splat64(a1 as u64); icac7d9c8dd1a4768(cx, fp.wrapping_add(16384), v85[0], v85[1], c0[0], c0[1], c0[2], c0[3], v65[0], v65[1], v65[2], v65[3]) };
			v92 = v89;
			break 'b3;
		} else {
			v92 = splat64(v18 as u64);
			break 'b3;
		}
	}
	stj_u64(v1, bsl_w(v86, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(8232)).wrapping_add(j as u64 * 128)) as *mut u8);
	v95 = fla((fp as u64).wrapping_add(12288), 128);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(8192), &v1, 128);
	return ;
}

