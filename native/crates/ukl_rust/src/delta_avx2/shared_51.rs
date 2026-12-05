//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb9aaf8c158cbeb4(cx: Cx) {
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
	ia159a2772f81d20d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `blk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieba47f00976cca19(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<1>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebe189346b08cf3e(cx: Cx) {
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
	i101caf3a07a6c605(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec00e45850c28b3e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
			v113 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v120);
				v123 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, ((v123 as u32)));
				ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v121, v125);
				v127 = (((v119 as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v51, v127);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v58, v129);
				v132 = (((v130.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v128, v132);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec21a7cd4d6767bf(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v13: i64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: i64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v83: u64;
	let mut v85: i64;
	let mut v86: R<2>;
	let mut v89: u64;
	let mut v93: u64;
	let mut v95: i64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v119: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v222: R<1>;
	v3 = k;
	v7 = 0u32;
	v13 = 0i64;
	v27 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v28 = a0.wrapping_add(240u64);
	v29 = (((v28 as u64)) as *const u64).read_unaligned();
	v30 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(splat(v27 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v31 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(splat(v27 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v32 = and_r(v31, splat(1));
	v33 = R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-1))));
	v34 = fla((cx.fp as u64).wrapping_add(12288), 32);
	v35 = fla((cx.fp as u64).wrapping_add(13312), 32);
	i5775a9328d50cf16(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v28, v33, v32);
	v37 = fla((cx.fp as u64).wrapping_add(26624), 32);
	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v3, 32);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v42 = mul_r(v30, splat(128u32 as u32));
	v43 = add_r(v42, splat(128u32 as u32));
	v45 = clt_r(v41, v43);
	v46 = bic_r(v3, v45);
	v47 = bsl_r(v46, v43, v41);
	v49 = cge_r(v42, v47);
	v50 = and_r(v3, v49);
	v51 = bic_r(v3, v50);
	v52 = any(&v51);
	if v52 {
		'b5: {
			v54 = i55a7fe8bce3ecc0d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v51, splat64(a0 as u64), v34, splat(0u32 as u32));
			v56 = i55a7fe8bce3ecc0d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v51, splat64(a0 as u64), v34, sub_r(v41, splat(1u32 as u32)));
			v57 = i6571349c27848500(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v51, v54, v56, v41);
			v58 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v60 = cgt_r(v42, splat(0u32 as u32));
			v61 = and_r(v51, v60);
			v62 = bic_r(v51, v60);
			v63 = any(&v61);
			if v63 {
				v67 = i55a7fe8bce3ecc0d(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, splat64(a0 as u64), v34, sub_r(v42, splat(1u32 as u32)));
				v70 = v67;
				break 'b5;
			} else {
				v70 = splat64(v13 as u64);
				break 'b5;
			}
		}
		v71 = bsl_w(v62, splat64((0i64 as i64) as u64), v70);
		v72 = fla((cx.fp as u64).wrapping_add(16128), 16);
		v73 = (!0u64);
		v74 = (cx.fp as u64).wrapping_add(22016);
		v75 = v74.wrapping_add(0u64);
		(((v75 as u64)) as *mut u64).write_unaligned(v73);
		v77 = v74.wrapping_add(8u64);
		(((v77 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v79 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::copy((v74 as u64) as *const u8, (v79 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16128), iota(0), 16), [(v79 as u64); 8], &v51, 16);
		v83 = (((v79.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v85 = (((v79.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v86 = fla((cx.fp as u64).wrapping_add(17152), 16);
		(((v75 as u64)) as *mut u64).write_unaligned(0u64);
		(((v77 as u64)) as *mut i64).write_unaligned(v58);
		v89 = (cx.fp as u64).wrapping_add(17664);
		core::ptr::copy((v74 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17152), iota(0), 16), [(v89 as u64); 8], &v51, 16);
		v93 = (((v89.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v95 = (((v89.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v51, v42, splat64((9223372036854775807i64 as i64) as u64), splat64(v13 as u64), splat64(v58 as u64), splat64(v13 as u64), v71, splat(v7 as u32), splat(0u32 as u32), splat64(v83 as u64), splat64(v85 as u64), splat64(v93 as u64), splat64(v95 as u64));
		'l6: loop {
			'b11: {
				v110 = any(&v97);
				if v110 {
					v160 = clt_r(v98, v47);
					v161 = and_r(v97, v160);
					v162 = any(&v161);
					if v162 {
						v165 = idff9b01daaa6b9e4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, a0, v34, v98);
						v167 = lt64s(v165, v99);
						v168 = and_r(v161, v167);
						v169 = bic_r(v161, v167);
						v171 = bsl_w(v169, v99, bsl_w(v168, v165, v100));
						v172 = bsl_w(v161, v171, v99);
						v174 = lt64s(v101, v165);
						v175 = and_r(v161, v174);
						v176 = bic_r(v161, v174);
						v178 = bsl_w(v176, v101, bsl_w(v175, v165, v102));
						v179 = bsl_w(v161, v178, v101);
						v180 = ceq_r(v98, splat(0u32 as u32));
						v183 = orr_r(v180, ne64(v165, v103));
						v184 = and_r(v161, v183);
						v185 = bic_r(v161, v183);
						v187 = bsl_r(v185, splat(0u32 as u32), bsl_r(v184, splat(1u32 as u32), v104));
						v189 = bsl_r(v161, add_r(v105, v187), v105);
						v190 = bsl_w(v161, v165, v103);
						v191 = fla((cx.fp as u64).wrapping_add(18944), 16);
						v192 = fla((cx.fp as u64).wrapping_add(19456), 16);
						i08737166477e628a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, v165, v54, v98, v57);
						v194 = fla((cx.fp as u64).wrapping_add(26112), 16);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(26112), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19456), &v161, 16);
						v197 = fla((cx.fp as u64).wrapping_add(19968), 16);
						iba3d60b0924ffdbe(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, v72, v191);
						v199 = fla((cx.fp as u64).wrapping_add(23040), 16);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(23040), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(19968), &v161, 16);
						v203 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v205 = ld_u64(((cx.fp as u64).wrapping_add(19968).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v206 = bsl_w(v161, v203, v106);
						v207 = bsl_w(v161, v205, v107);
						v208 = fla((cx.fp as u64).wrapping_add(20480), 16);
						i667ee7253273075a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v161, v86, v191);
						cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(23040), &v161, 16);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(20480), &v161, 16);
						v213 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((cx.fp as u64).wrapping_add(20480).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v161, v213, v108);
						v217 = bsl_w(v161, v215, v109);
						v218 = bic_r(v161, v50);
						v219 = any(&v218);
						if v219 {
							v222 = add_r(v98, splat(1u32 as u32));
							(v97, v98, v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v218, v222, v172, v171, v179, v178, v190, v187, v189, v206, v207, v216, v217);
							continue 'l6;
						} else {
							(v112, v113, v114, v115, v116, v117, v118) = (v172, v179, v206, v207, v216, v217, v189);
							break 'b11;
						}
					} else {
						(v112, v113, v114, v115, v116, v117, v118) = (v99, v101, v106, v107, v108, v109, v105);
						break 'b11;
					}
				} else {
					(v112, v113, v114, v115, v116, v117, v118) = (v99, v101, v106, v107, v108, v109, v105);
					break 'b11;
				}
			}
			v119 = (cx.fp as u64).wrapping_add(21504);
			core::ptr::copy((v28 as u64) as *const u8, (v119 as u64) as *mut u8, 104);
			v121 = (cx.fp as u64).wrapping_add(21548);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v124 = add_r(mul_r(splat(2u32 as u32), v33), v32);
			v125 = (cx.fp as u64).wrapping_add(21596);
			v126 = (((v125 as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(v122 as u32), mul_r(add_r(mul_r(v124, splat(v126 as u32)), v30), splat(64u32 as u32)));
			{ let i = words1(v130); stj_u64(v51, v112, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v134 = add_r(v130, splat(8u32 as u32));
			{ let i = words1(v134); stj_u64(v51, v113, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v138 = add_r(v130, splat(16u32 as u32));
			{ let i = words1(v138); stj_u64(v51, v114, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v142 = add_r(v130, splat(24u32 as u32));
			{ let i = words1(v142); stj_u64(v51, v115, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v146 = add_r(v130, splat(32u32 as u32));
			{ let i = words1(v146); stj_u64(v51, v116, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v150 = add_r(v130, splat(40u32 as u32));
			{ let i = words1(v150); stj_u64(v51, v117, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v154 = add_r(v130, splat(56u32 as u32));
			{ let i = words1(v154); stj_u32(v51, v118, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	} else {
		return ;
	}
}

/// `state_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec7209e79656b63b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i344e27edc0ce6786(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied1ebec69a1f5a48(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			ia16845c7efec15ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, splat64(a0 as u64), splat(v14 as u32), v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, splat64(a0 as u64), v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, splat64(a3 as u64));
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), splat(v14 as u32), v29);
								i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, splat64(a4 as u64)), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							(v28, v29, v30, v31, v32) = (v37, v70, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied64e15f6ca50d5d(cx: Cx) {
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
	ic62ee97d472ba75b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied9c514d75c1a8f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words1(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words1(v154)[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede1d64caa3529e4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede2e8893077aa1d(cx: Cx) {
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
	id4d8a8220f4f2da9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3b4d12028f72ac(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v112: R<1>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(32u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 32);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v57 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 32);
				v58 = add64(a0, splat64(64u64 as u64));
				v60 = add64(v58, splat64(v29.wrapping_mul(8u64) as u64));
				v61 = lda_u64(v60, v36);
				v62 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v61, v62, splat(0u32 as u32), a2);
				v64 = lda_u64(v60, v36);
				v65 = lda_u32(v31, v36);
				id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v64, v65, splat(1u32 as u32), a3);
				v68 = cgt_r(v57, splat(2u32 as u32));
				v69 = and_r(v36, v68);
				v70 = any(&v69);
				if v70 {
					v78 = lda_u64(v60, v69);
					v79 = lda_u32(v31, v69);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v69, v78, v79, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v84 = cgt_r(v57, splat(3u32 as u32));
				v85 = and_r(v36, v84);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v60, v85);
					v89 = lda_u32(v31, v85);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v88, v89, splat(3u32 as u32), splat64(a5 as u64));
					v91 = lda_u64(v60, v85);
					v92 = lda_u32(v31, v85);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v91, v92, splat(4u32 as u32), a6);
					v94 = lda_u64(v60, v85);
					v95 = lda_u32(v31, v85);
					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v94, v95, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v99 = lda_u64(v60, v36);
			v100 = lda_u32(v31, v36);
			v102 = lda_u32(add64(a0, splat64(132u64 as u64)), v36);
			v104 = lda_u64(add64(v99, splat64(600u64 as u64)), v36);
			sta_u32(add64(v99, add64(v104, cat_w(mul_r(splat(4u32 as u32), v100), R([vdupq_n_u32(0); 1])))), v36, v102);
			ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v99, v100, v102);
			v112 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v112, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v73 = add64(a0, splat64(v30 as u64));
	v74 = lda_u32(v73, v1);
	sta_u32(v73, v1, add_r(v74, splat(1u32 as u32)));
	return ;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee5e879cdaa5d81f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v13);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v13);
			v20 = i48bb9a365e50e7d7(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieea3091bfbd0c530(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v315: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v354: bool;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v425: R<2>;
	let mut v426: R<1>;
	let mut v432: R<1>;
	let mut v433: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v443: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v462: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v379: R<2>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v195: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v493: bool;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v402: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v550: R<1>;
	let mut v553: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v561: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v278: R<1>;
	let mut v541: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v636: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v651: R<2>;
	let mut v653: R<2>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v661: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v618: R<1>;
	let mut v676: bool;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v779: R<1>;
	let mut v780: u32;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v700: R<1>;
	let mut v701: u32;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v784: bool;
	let mut v705: bool;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v733: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v819: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v824: R<1>;
	let mut v826: R<1>;
	let mut v829: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v753: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v850: u32;
	let mut v774: u32;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = i92c052fe3f2ba9fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v69 = add64(a0, splat64(200u64 as u64));
						v70 = lda_u32(v69, v55);
						v72 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v79 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v72, v70), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v55);
						v81 = iaad9ff894e9500f2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
						v86 = ceq_r(v81, splat(4294967295u32 as u32));
						v87 = and_r(v55, v86);
						v88 = any(&v87);
						if v88 {
							'b14: {
								v98 = cne_r(v84, splat(4294967295u32 as u32));
								v99 = and_r(v87, v98);
								v100 = bic_r(v87, v98);
								v101 = any(&v99);
								if v101 {
									v109 = i2fdc01a771dc4dc4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
									v112 = v109;
									break 'b14;
								} else {
									v112 = splat(v11 as u32);
									break 'b14;
								}
							}
							v114 = bsl_r(v87, bsl_r(v100, splat(0u32 as u32), v112), splat(0u32 as u32));
							v115 = orr_r(v42, v87);
							(v104, v105) = (v115, v114);
							break 'b11;
						} else {
							(v104, v105) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v106 = bic_r(v55, v104);
					v107 = any(&v106);
					if v107 {
						v117 = lda_u64(v33, v106);
						v119 = lda_u32(add64(v117, v48), v106);
						v122 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v123 = lda_u64(v31, v106);
						v130 = lda_u32(add64(v123, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
						v133 = and_r(v122, ceq_r(v130, splat(4294967295u32 as u32)));
						v134 = and_r(v106, v133);
						v135 = bsl_r(v134, splat(0u32 as u32), v105);
						v136 = orr_r(v104, v134);
						v137 = bic_r(v106, v136);
						v138 = any(&v137);
						if v138 {
							'b29: {
								v141 = v122;
								v142 = and_r(v137, v141);
								v143 = bic_r(v137, v141);
								v144 = any(&v142);
								if v144 {
									v147 = i875bc045ea796e5a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v142, a0, v130);
									v150 = v147;
									break 'b29;
								} else {
									v150 = splat(v11 as u32);
									break 'b29;
								}
							}
							'b41: {
								v151 = bsl_r(v143, splat(0u32 as u32), v150);
								v152 = lda_u64(v31, v137);
								v153 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v152, v83, v39);
								v154 = lda_u64(v33, v137);
								v156 = lda_u32(add64(v154, v48), v137);
								v159 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v160 = v159;
								v161 = and_r(v137, v160);
								v162 = any(&v161);
								if v162 {
									v164 = lda_u64(v66, v161);
									v165 = lda_u64(v66, v161);
									v166 = lda_u32(v69, v161);
									v168 = lda_u32(add64(v165, splat64(324u64 as u64)), v161);
									v175 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v168, v166), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v161);
									v178 = bsl_r(v161, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v175.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v159);
									v181 = v178;
									break 'b41;
								} else {
									v181 = v159;
									break 'b41;
								}
							}
							v182 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v183 = fla((cx.fp as u64).wrapping_add(22784), 352);
							i7298c8b169bb9166(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
							v185 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v188 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v182);
							(v190, v191, v192, v193, v194) = (v137, v188, v136, splat(0u32 as u32), v135);
							'l47: loop {
								'b64: {
									v195 = any(&v190);
									if v195 {
										v204 = cne_r(v191, splat(4294967295u32 as u32));
										v205 = and_r(v190, v204);
										v206 = any(&v205);
										if v206 {
											'b78: {
												v209 = and_r(v205, v141);
												v210 = any(&v209);
												if v210 {
													'b84: {
														v213 = cge_r(v191, v151);
														v214 = v213;
														v215 = bic_r(v209, v214);
														v216 = any(&v215);
														if v216 {
															v226 = i921a5e10faafdceb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v215, a0, v130, v191);
															v228 = bsl_r(v215, ceq_r(v226, R([vdupq_n_u32(0); 1])), v213);
															v231 = v228;
															break 'b84;
														} else {
															v231 = v213;
															break 'b84;
														}
													}
													v232 = bsl_r(v209, v231, v122);
													v219 = v232;
													break 'b78;
												} else {
													v219 = v122;
													break 'b78;
												}
											}
											'b95: {
												v220 = v219;
												v221 = and_r(v205, v220);
												v222 = bic_r(v205, v221);
												v223 = bic_r(v222, v192);
												v224 = any(&v223);
												if v224 {
													v234 = i43cd90ee74d68fd1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v223, a0, a1, v39, v81, v191);
													v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
													v237 = and_r(v223, v236);
													v238 = orr_r(v221, v237);
													v239 = bic_r(v223, v238);
													v240 = bic_r(v239, v192);
													v241 = any(&v240);
													if v241 {
														'b112: {
															v250 = cne_r(v153, splat(4294967295u32 as u32));
															v251 = v250;
															v252 = and_r(v240, v251);
															v253 = any(&v252);
															if v253 {
																v256 = lda_u64(v31, v252);
																v257 = ia9aa3ab0f60e5e0d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v252, a0, v256, v83, v39, v153, v81, v191, v181);
																v259 = bsl_r(v252, ceq_r(v257, R([vdupq_n_u32(0); 1])), v250);
																v262 = v259;
																break 'b112;
															} else {
																v262 = v250;
																break 'b112;
															}
														}
														v263 = v262;
														v264 = and_r(v240, v263);
														v265 = orr_r(v238, v264);
														v266 = bic_r(v240, v265);
														v267 = bic_r(v266, v192);
														v268 = any(&v267);
														if v268 {
															v270 = i8764d5d924b14ab9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v267, a0, a1, v191, splat((1i64 as i32) as u32), a3, a4, v193);
															v271 = bsl_r(v267, v270, v193);
															if a2 {
																v274 = bsl_r(v267, v270, v194);
																v275 = orr_r(v192, v267);
																(v244, v245, v246) = (v275, v271, v274);
																break 'b95;
															} else {
																(v244, v245, v246) = (v192, v271, v194);
																break 'b95;
															}
														} else {
															(v244, v245, v246) = (v192, v193, v194);
															break 'b95;
														}
													} else {
														(v244, v245, v246) = (v192, v193, v194);
														break 'b95;
													}
												} else {
													(v244, v245, v246) = (v192, v193, v194);
													break 'b95;
												}
											}
											v247 = bic_r(v205, v244);
											v248 = any(&v247);
											if v248 {
												v278 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, v182);
												(v190, v191, v192, v193, v194) = (v247, v278, v244, v245, v246);
												continue 'l47;
											} else {
												(v197, v198, v199) = (v244, v245, v246);
												break 'b64;
											}
										} else {
											(v197, v198, v199) = (v192, v193, v194);
											break 'b64;
										}
									} else {
										(v197, v198, v199) = (v192, v193, v194);
										break 'b64;
									}
								}
								v200 = bic_r(v137, v197);
								v201 = any(&v200);
								if v201 {
									'b87: {
										v282 = cne_r(v153, splat(4294967295u32 as u32));
										v283 = and_r(v200, v282);
										v284 = bic_r(v200, v282);
										v285 = any(&v283);
										if v285 {
											v288 = i2fdc01a771dc4dc4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v283, a0, a1, v153, a2, a3, a4, v198);
											v291 = v288;
											break 'b87;
										} else {
											v291 = splat(v11 as u32);
											break 'b87;
										}
									}
									v293 = bsl_r(v200, bsl_r(v284, v198, v291), v199);
									v294 = orr_r(v197, v200);
									(v91, v92, v93) = (v294, v293, v198);
									break 'b8;
								} else {
									(v91, v92, v93) = (v197, v199, v198);
									break 'b8;
								}
							}
						} else {
							(v91, v92, v93) = (v136, v135, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v91, v92, v93) = (v104, v105, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v91, v92, v93) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v94 = bic_r(v43, v91);
			v95 = any(&v94);
			if v95 {
				'b23: {
					v296 = lda_u64(v31, v94);
					v297 = add64(a0, splat64(208u64 as u64));
					v298 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v296, v297, v39);
					v300 = cne_r(v298, splat(4294967295u32 as u32));
					v301 = and_r(v94, v300);
					v302 = any(&v301);
					if v302 {
						v305 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v297), &v301, 48);
						v307 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v308 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v310 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v298));
						v313 = lda_u32(add64(v308, cat_w(v310, R([vdupq_n_u32(0); 1]))), v301);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v297), &v301, 48);
						v315 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v319 = lda_u32(add64(v315, cat_w(add_r(v310, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v301);
						v321 = cge_r(v313, v319);
						v322 = and_r(v301, v321);
						v323 = bsl_r(v322, splat(0u32 as u32), v92);
						v324 = orr_r(v91, v322);
						v325 = bic_r(v301, v324);
						v326 = any(&v325);
						if v326 {
							v335 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v297), &v325, 48);
							v337 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v338 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v339 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v344 = lda_u32(add64(v337, mul64(cat_w(add_r(v339, v298), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v325);
							v345 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v325, a0, v344);
							(v348, v349, v350, v351, v352, v353) = (v325, v313, v324, splat(v27 as u32), v93, v323);
							'l26: loop {
								'b38: {
									v354 = any(&v348);
									if v354 {
										v364 = clt_r(v349, v319);
										v365 = and_r(v348, v364);
										v366 = any(&v365);
										if v366 {
											'b50: {
												v369 = i297e266409f6410e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v365, a0, a1, v345, v349);
												v371 = ceq_r(v369, R([vdupq_n_u32(0); 1]));
												v372 = and_r(v365, v371);
												v373 = bic_r(v365, v372);
												v374 = bic_r(v373, v350);
												v375 = any(&v374);
												if v375 {
													v379 = lda_u64(add64(v345, splat64(600u64 as u64)), v374);
													v385 = lda_u32(add64(v345, add64(v379, cat_w(mul_r(splat(4u32 as u32), v349), R([vdupq_n_u32(0); 1])))), v374);
													v386 = bsl_r(v374, v385, v351);
													v387 = i8764d5d924b14ab9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v374, a0, a1, v349, v386, a3, a4, v352);
													v388 = bsl_r(v374, v387, v352);
													if a2 {
														v398 = bsl_r(v374, v387, v353);
														v399 = orr_r(v350, v374);
														(v391, v392, v393, v394) = (v399, v386, v388, v398);
														break 'b50;
													} else {
														(v391, v392, v393, v394) = (v350, v386, v388, v353);
														break 'b50;
													}
												} else {
													(v391, v392, v393, v394) = (v350, v351, v352, v353);
													break 'b50;
												}
											}
											v395 = bic_r(v365, v391);
											v396 = any(&v395);
											if v396 {
												v402 = add_r(v349, splat(1u32 as u32));
												(v348, v349, v350, v351, v352, v353) = (v395, v402, v391, v392, v393, v394);
												continue 'l26;
											} else {
												(v356, v357, v358) = (v391, v393, v394);
												break 'b38;
											}
										} else {
											(v356, v357, v358) = (v350, v352, v353);
											break 'b38;
										}
									} else {
										(v356, v357, v358) = (v350, v352, v353);
										break 'b38;
									}
								}
								v359 = bic_r(v325, v356);
								v360 = bsl_r(v359, v357, v358);
								v361 = orr_r(v356, v359);
								(v329, v330, v331) = (v361, v360, v357);
								break 'b23;
							}
						} else {
							(v329, v330, v331) = (v324, v323, v93);
							break 'b23;
						}
					} else {
						(v329, v330, v331) = (v91, v92, v93);
						break 'b23;
					}
				}
				v332 = bic_r(v94, v329);
				v333 = any(&v332);
				if v333 {
					v405 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v297), &v332, 48);
					v407 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v408 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v409 = cle_r(v408, splat(1u32 as u32));
					v410 = v409;
					v411 = bic_r(v332, v410);
					v412 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v413 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v417 = ceq_r(orr_r(v409, ceq_r(v413, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v418 = and_r(v332, v417);
					v419 = bsl_r(v418, splat(0u32 as u32), v330);
					v420 = orr_r(v329, v418);
					v421 = bic_r(v332, v420);
					v422 = any(&v421);
					if v422 {
						'b46: {
							v425 = lda_u64(v31, v421);
							v426 = mul_r(splat(8u32 as u32), v39);
							v432 = lda_u32(add64(v425, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v426, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v421);
							v433 = lda_u64(v31, v421);
							v439 = lda_u32(add64(v433, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v426, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v421);
							v440 = i875bc045ea796e5a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, a0, v432);
							v441 = lda_u64(v33, v421);
							v443 = lda_u32(add64(v441, v48), v421);
							v447 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v443.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v448 = bic_r(v421, v447);
							v450 = bsl_r(v448, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v451 = i1039ab845952f02a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, a0);
							v452 = v450;
							v453 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, v297, v452, v451);
							v454 = sub_r(R([vdupq_n_u32(0); 1]), v452);
							v455 = i460b4b6dec03006a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v421, v297, v454, v451);
							v457 = ceq_r(v439, splat(4294967295u32 as u32));
							v458 = and_r(v421, v457);
							v459 = any(&v458);
							if v459 {
								v462 = ceq_r(v432, splat(4294967295u32 as u32));
								v465 = orr_r(v462, ceq_r(v455, R([vdupq_n_u32(0); 1])));
								v466 = and_r(v458, v465);
								v467 = bsl_r(v466, splat(0u32 as u32), v419);
								v468 = orr_r(v420, v466);
								v469 = bic_r(v458, v468);
								v470 = any(&v469);
								if v470 {
									v479 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v480 = fla((cx.fp as u64).wrapping_add(23040), 352);
									i051c4c6dd11a2f04(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v469, a0, v432);
									v482 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v469, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v469, 352);
									v485 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v469, v479);
									(v488, v489, v490, v491, v492) = (v469, v485, v468, v331, v467);
									'l51: loop {
										'b67: {
											v493 = any(&v488);
											if v493 {
												v503 = cne_r(v489, splat(4294967295u32 as u32));
												v504 = and_r(v488, v503);
												v505 = any(&v504);
												if v505 {
													'b81: {
														v508 = i43cd90ee74d68fd1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v504, a0, a1, v39, v432, v489);
														v509 = ceq_r(v508, R([vdupq_n_u32(0); 1]));
														v510 = v509;
														v511 = bic_r(v504, v510);
														v512 = any(&v511);
														if v512 {
															v515 = i92618faf75ad15bc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v511, a0, a1, v39, v489, (-1i64 as i32));
															v517 = bsl_r(v511, ceq_r(v515, R([vdupq_n_u32(0); 1])), v509);
															v520 = v517;
															break 'b81;
														} else {
															v520 = v509;
															break 'b81;
														}
													}
													'b98: {
														v521 = v520;
														v522 = and_r(v504, v521);
														v523 = bic_r(v504, v522);
														v524 = bic_r(v523, v490);
														v525 = any(&v524);
														if v525 {
															v527 = i8764d5d924b14ab9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v524, a0, a1, v489, v454, a3, a4, v491);
															v528 = bsl_r(v524, v527, v491);
															if a2 {
																v537 = bsl_r(v524, v527, v492);
																v538 = orr_r(v490, v524);
																(v531, v532, v533) = (v538, v528, v537);
																break 'b98;
															} else {
																(v531, v532, v533) = (v490, v528, v492);
																break 'b98;
															}
														} else {
															(v531, v532, v533) = (v490, v491, v492);
															break 'b98;
														}
													}
													v534 = bic_r(v504, v531);
													v535 = any(&v534);
													if v535 {
														v541 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v534, v479);
														(v488, v489, v490, v491, v492) = (v534, v541, v531, v532, v533);
														continue 'l51;
													} else {
														(v495, v496, v497) = (v531, v532, v533);
														break 'b67;
													}
												} else {
													(v495, v496, v497) = (v490, v491, v492);
													break 'b67;
												}
											} else {
												(v495, v496, v497) = (v490, v491, v492);
												break 'b67;
											}
										}
										v498 = bic_r(v469, v495);
										v499 = bsl_r(v498, v496, v497);
										v500 = orr_r(v495, v498);
										(v473, v474, v475) = (v500, v496, v499);
										break 'b46;
									}
								} else {
									(v473, v474, v475) = (v468, v331, v467);
									break 'b46;
								}
							} else {
								(v473, v474, v475) = (v420, v331, v419);
								break 'b46;
							}
						}
						v476 = bic_r(v421, v473);
						v477 = any(&v476);
						if v477 {
							'b68: {
								v544 = v453;
								v545 = and_r(v476, v544);
								v546 = bic_r(v476, v544);
								v547 = any(&v545);
								if v547 {
									v550 = i875bc045ea796e5a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v545, a0, v439);
									v553 = v550;
									break 'b68;
								} else {
									v553 = splat(v11 as u32);
									break 'b68;
								}
							}
							v554 = bsl_r(v546, v440, v553);
							(v556, v557, v558, v559, v560) = (v476, v440, v473, v474, v475);
							'l75: loop {
								'b92: {
									v561 = any(&v556);
									if v561 {
										v570 = clt_r(v557, v554);
										v571 = and_r(v556, v570);
										v572 = any(&v571);
										if v572 {
											'b109: {
												v575 = i921a5e10faafdceb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, a0, v439, v557);
												v576 = ceq_r(v575, R([vdupq_n_u32(0); 1]));
												v577 = v576;
												v578 = bic_r(v571, v577);
												v579 = any(&v578);
												if v579 {
													v582 = i43cd90ee74d68fd1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v578, a0, a1, v39, v439, v557);
													v584 = bsl_r(v578, ceq_r(v582, R([vdupq_n_u32(0); 1])), v576);
													v587 = v584;
													break 'b109;
												} else {
													v587 = v576;
													break 'b109;
												}
											}
											'b118: {
												v588 = v587;
												v589 = bic_r(v571, v588);
												v590 = any(&v589);
												if v590 {
													v592 = i92618faf75ad15bc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v589, a0, a1, v39, v557, (1i64 as i32));
													v594 = bsl_r(v589, ceq_r(v592, R([vdupq_n_u32(0); 1])), v587);
													v597 = v594;
													break 'b118;
												} else {
													v597 = v587;
													break 'b118;
												}
											}
											'b130: {
												v598 = v597;
												v599 = and_r(v571, v598);
												v600 = bic_r(v571, v599);
												v601 = bic_r(v600, v558);
												v602 = any(&v601);
												if v602 {
													v604 = i8764d5d924b14ab9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v601, a0, a1, v557, v452, a3, a4, v559);
													v605 = bsl_r(v601, v604, v559);
													if a2 {
														v614 = bsl_r(v601, v604, v560);
														v615 = orr_r(v558, v601);
														(v608, v609, v610) = (v615, v605, v614);
														break 'b130;
													} else {
														(v608, v609, v610) = (v558, v605, v560);
														break 'b130;
													}
												} else {
													(v608, v609, v610) = (v558, v559, v560);
													break 'b130;
												}
											}
											v611 = bic_r(v571, v608);
											v612 = any(&v611);
											if v612 {
												v618 = add_r(v557, splat(1u32 as u32));
												(v556, v557, v558, v559, v560) = (v611, v618, v608, v609, v610);
												continue 'l75;
											} else {
												(v563, v564, v565) = (v608, v609, v610);
												break 'b92;
											}
										} else {
											(v563, v564, v565) = (v558, v559, v560);
											break 'b92;
										}
									} else {
										(v563, v564, v565) = (v558, v559, v560);
										break 'b92;
									}
								}
								v566 = bic_r(v476, v563);
								v567 = any(&v566);
								if v567 {
									v621 = ceq_r(v432, splat(4294967295u32 as u32));
									v624 = orr_r(v621, ceq_r(v455, R([vdupq_n_u32(0); 1])));
									v625 = and_r(v566, v624);
									v626 = bsl_r(v625, v564, v565);
									v627 = orr_r(v563, v625);
									v628 = bic_r(v566, v627);
									v629 = any(&v628);
									if v629 {
										(v634, v635) = (v628, v439);
										'l115: loop {
											'b127: {
												v636 = any(&v634);
												if v636 {
													v643 = cne_r(v635, splat(4294967295u32 as u32));
													v646 = and_r(v643, cne_r(v635, v432));
													v647 = and_r(v634, v646);
													v648 = any(&v647);
													if v648 {
														v651 = fla((cx.fp as u64).wrapping_add(12032), 80);
														i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v647, a0, v635);
														v653 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v647, 80);
														v656 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v657 = bsl_r(v647, v656, v635);
														v658 = bic_r(v647, v627);
														(v634, v635) = (v658, v657);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v639 = ceq_r(v635, v432);
												v640 = and_r(v628, v639);
												v641 = any(&v640);
												if v641 {
													v661 = bsl_r(v640, v439, v635);
													(v670, v671, v672, v673, v674, v675) = (v640, v661, splat(v11 as u32), v627, v564, v626);
													'l135: loop {
														'b143: {
															v676 = any(&v670);
															if v676 {
																v683 = cne_r(v671, v432);
																v684 = and_r(v670, v683);
																v685 = any(&v684);
																if v685 {
																	v688 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v689 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v684, a0, v671);
																	v691 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v684, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v684, 80);
																	v695 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v696 = bsl_r(v684, v695, v672);
																	v697 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v684, v688);
																	(v700, v701, v702, v703, v704) = (v684, 0u32, v673, v674, v675);
																	'l145: loop {
																		'b155: {
																			v705 = any(&v700);
																			if v705 {
																				v714 = clt_r(splat(v701 as u32), v697);
																				v715 = and_r(v700, v714);
																				v716 = any(&v715);
																				if v716 {
																					'b161: {
																						v719 = i714f04f156661c21(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v715, a0, v688, splat(v701 as u32));
																						v720 = ceq_r(v719, splat(4294967295u32 as u32));
																						v722 = orr_r(v720, cge_r(v719, v440));
																						v723 = v722;
																						v724 = bic_r(v715, v723);
																						v725 = any(&v724);
																						if v725 {
																							v728 = i921a5e10faafdceb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v724, a0, v696, v719);
																							v730 = bsl_r(v724, ceq_r(v728, R([vdupq_n_u32(0); 1])), v722);
																							v733 = v730;
																							break 'b161;
																						} else {
																							v733 = v722;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v734 = v733;
																						v735 = bic_r(v715, v734);
																						v736 = any(&v735);
																						if v736 {
																							v738 = i43cd90ee74d68fd1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v735, a0, a1, v39, v432, v719);
																							v740 = bsl_r(v735, ceq_r(v738, R([vdupq_n_u32(0); 1])), v733);
																							v743 = v740;
																							break 'b167;
																						} else {
																							v743 = v733;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v744 = v743;
																						v745 = bic_r(v715, v744);
																						v746 = any(&v745);
																						if v746 {
																							v748 = i92618faf75ad15bc(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v745, a0, a1, v39, v719, (-1i64 as i32));
																							v750 = bsl_r(v745, ceq_r(v748, R([vdupq_n_u32(0); 1])), v743);
																							v753 = v750;
																							break 'b173;
																						} else {
																							v753 = v743;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v754 = v753;
																						v755 = and_r(v715, v754);
																						v756 = bic_r(v715, v755);
																						v757 = bic_r(v756, v702);
																						v758 = any(&v757);
																						if v758 {
																							v760 = i8764d5d924b14ab9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v757, a0, a1, v719, v454, a3, a4, v703);
																							v761 = bsl_r(v757, v760, v703);
																							if a2 {
																								v770 = bsl_r(v757, v760, v704);
																								v771 = orr_r(v702, v757);
																								(v764, v765, v766) = (v771, v761, v770);
																								break 'b183;
																							} else {
																								(v764, v765, v766) = (v702, v761, v704);
																								break 'b183;
																							}
																						} else {
																							(v764, v765, v766) = (v702, v703, v704);
																							break 'b183;
																						}
																					}
																					v767 = bic_r(v715, v764);
																					v768 = any(&v767);
																					if v768 {
																						v774 = v701.wrapping_add(1u32);
																						(v700, v701, v702, v703, v704) = (v767, v774, v764, v765, v766);
																						continue 'l145;
																					} else {
																						(v707, v708, v709) = (v764, v765, v766);
																						break 'b155;
																					}
																				} else {
																					(v707, v708, v709) = (v702, v703, v704);
																					break 'b155;
																				}
																			} else {
																				(v707, v708, v709) = (v702, v703, v704);
																				break 'b155;
																			}
																		}
																		v710 = bic_r(v684, v707);
																		v711 = bsl_r(v710, v696, v671);
																		(v670, v671, v672, v673, v674, v675) = (v710, v711, v696, v707, v708, v709);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v678 = bic_r(v640, v673);
														v679 = bsl_r(v678, v674, v675);
														v680 = orr_r(v673, v678);
														(v664, v665, v666) = (v680, v674, v679);
														break 'b136;
													}
												} else {
													(v664, v665, v666) = (v627, v564, v626);
													break 'b136;
												}
											}
											v667 = bic_r(v628, v664);
											v668 = any(&v667);
											if v668 {
												(v779, v780, v781, v782, v783) = (v667, 0u32, v664, v665, v666);
												'l144: loop {
													'b152: {
														v784 = any(&v779);
														if v784 {
															v793 = clt_r(splat(v780 as u32), v440);
															v794 = and_r(v779, v793);
															v795 = any(&v794);
															if v795 {
																'b160: {
																	v798 = i5f45ebfe396177bd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v794, a0, v432, v780);
																	v799 = ceq_r(v798, R([vdupq_n_u32(0); 1]));
																	v800 = v799;
																	v801 = bic_r(v794, v800);
																	v802 = any(&v801);
																	if v802 {
																		v805 = i5f45ebfe396177bd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v801, a0, v439, v780);
																		v806 = bsl_r(v801, v805, v799);
																		v809 = v806;
																		break 'b160;
																	} else {
																		v809 = v799;
																		break 'b160;
																	}
																}
																'b166: {
																	v810 = v809;
																	v811 = bic_r(v794, v810);
																	v812 = any(&v811);
																	if v812 {
																		v814 = i987ce90d19260931(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v811, a0, a1, v39, v432, v780);
																		v816 = bsl_r(v811, ceq_r(v814, R([vdupq_n_u32(0); 1])), v809);
																		v819 = v816;
																		break 'b166;
																	} else {
																		v819 = v809;
																		break 'b166;
																	}
																}
																'b172: {
																	v820 = v819;
																	v821 = bic_r(v794, v820);
																	v822 = any(&v821);
																	if v822 {
																		v824 = i51379a38e5cf8320(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v821, a0, a1, v39, v780, (-1i64 as i32));
																		v826 = bsl_r(v821, ceq_r(v824, R([vdupq_n_u32(0); 1])), v819);
																		v829 = v826;
																		break 'b172;
																	} else {
																		v829 = v819;
																		break 'b172;
																	}
																}
																'b180: {
																	v830 = v829;
																	v831 = and_r(v794, v830);
																	v832 = bic_r(v794, v831);
																	v833 = bic_r(v832, v781);
																	v834 = any(&v833);
																	if v834 {
																		v836 = i8764d5d924b14ab9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v833, a0, a1, splat(v780 as u32), v454, a3, a4, v782);
																		v837 = bsl_r(v833, v836, v782);
																		if a2 {
																			v846 = bsl_r(v833, v836, v783);
																			v847 = orr_r(v781, v833);
																			(v840, v841, v842) = (v847, v837, v846);
																			break 'b180;
																		} else {
																			(v840, v841, v842) = (v781, v837, v783);
																			break 'b180;
																		}
																	} else {
																		(v840, v841, v842) = (v781, v782, v783);
																		break 'b180;
																	}
																}
																v843 = bic_r(v794, v840);
																v844 = any(&v843);
																if v844 {
																	v850 = v780.wrapping_add(1u32);
																	(v779, v780, v781, v782, v783) = (v843, v850, v840, v841, v842);
																	continue 'l144;
																} else {
																	(v786, v787, v788) = (v840, v841, v842);
																	break 'b152;
																}
															} else {
																(v786, v787, v788) = (v781, v782, v783);
																break 'b152;
															}
														} else {
															(v786, v787, v788) = (v781, v782, v783);
															break 'b152;
														}
													}
													v789 = bic_r(v667, v786);
													v790 = bsl_r(v789, v787, v788);
													v59 = v790;
													break 'b5;
												}
											} else {
												v59 = v666;
												break 'b5;
											}
										}
									} else {
										v59 = v626;
										break 'b5;
									}
								} else {
									v59 = v565;
									break 'b5;
								}
							}
						} else {
							v59 = v475;
							break 'b5;
						}
					} else {
						v59 = v419;
						break 'b5;
					}
				} else {
					v59 = v330;
					break 'b5;
				}
			} else {
				v59 = v92;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

