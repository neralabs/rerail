//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `clearBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ief52f4dcc324a221(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v151: u32;
	let mut v155: u16;
	let mut v156: u32;
	let mut v157: bool;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v173: u64;
	let mut v180: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v188: bool;
	let mut v161: bool;
	let mut v193: u64;
	let mut v251: u32;
	let mut v196: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v205: u32;
	let mut v218: u32;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v235: u32;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b29: {
						v109 = v108;
						v110 = and_r(v0, v109);
						v111 = any(&v110);
						if v111 {
							(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v120 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
					if ((v120 == 0u32)) {
						return;
					} else {
						v126 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v127 = (fp as u64).wrapping_add(13312);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 12);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 8);
						(((v127 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v131 = (fp as u64).wrapping_add(13316);
						(((v131 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v133 = (fp as u64).wrapping_add(13320);
						(((v133 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v135 = v78.wrapping_mul(v30);
						v139 = v6.wrapping_add((((v135.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v140 = (v135 as u64);
						v142 = v7.wrapping_add(v140.wrapping_mul(12u64));
						v146 = v8.wrapping_add((((v135.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v148 = v4.wrapping_add(v140.wrapping_mul(2u64));
						if ((v65 < v120)) {
							v151 = v65;
							'l34: loop {
								'b37: {
									v155 = (((v148.wrapping_add((((v151 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
									v156 = (v155 as u32);
									v157 = (v63 == 0u32);
									if v157 {
										v163 = ceq_r(v64, splat(0u32 as u32));
										v166 = v163;
										break 'b37;
									} else {
										v166 = splat(if v157 { u32::MAX } else { 0 });
										break 'b37;
									}
								}
								'b40: {
									v167 = v166;
									v168 = and_r(v0, v167);
									v169 = any(&v168);
									if v169 {
										v173 = v142.wrapping_add((((v155 as u64)).wrapping_mul(12u64)));
										core::ptr::copy((v127 as u64) as *const u8, (v173 as u64) as *mut u8, 12);
										break 'b40;
									} else {
										break 'b40;
									}
								}
								'b43: {
									v180 = v146.wrapping_add((((v156.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
									v183 = v180.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
									v184 = (((v183 as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										break 'b43;
									} else {
										v188 = any(&v0);
										if v188 {
											'b54: {
												v193 = v139.wrapping_add((((v156.wrapping_mul(v126) as u64)).wrapping_mul(12u64)));
												if v188 {
													if ((v184 != 0u32)) {
														v196 = v184;
														'l57: loop {
															'b63: {
																v199 = (((v196 & 0u32.wrapping_sub(v196))).leading_zeros() as u32);
																v200 = 31u32.wrapping_sub(v199);
																v202 = (v196 & v196.wrapping_sub(1u32));
																v205 = v63.wrapping_mul(32u32).wrapping_add(v200).wrapping_mul(32u32);
																if v188 {
																	v218 = 0u32;
																	'l62: loop {
																		'b68: {
																			v220 = add_r(splat(v205.wrapping_add(v218) as u32), v64);
																			v222 = clt_r(v220, splat(v126 as u32));
																			v223 = and_r(v0, v222);
																			v224 = any(&v223);
																			if v224 {
																				cpy(at(0u64.wrapping_add((v193 as u64)), v220, 12), [(v127 as u64); 8], &v223, 12);
																				break 'b68;
																			} else {
																				break 'b68;
																			}
																		}
																		if v188 {
																			v235 = v218.wrapping_add(8u32);
																			if v188 {
																				if ((v235 < 32u32)) {
																					v218 = v235;
																					continue 'l62;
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
															}
															if v188 {
																if ((v202 != 0u32)) {
																	v196 = v202;
																	continue 'l57;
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
												} else {
													break 'b54;
												}
											}
											v208 = ceq_r(v64, splat(0u32 as u32));
											v209 = and_r(v0, v208);
											v210 = any(&v209);
											if v210 {
												(((v183 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b43;
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								}
								v161 = any(&v0);
								if v161 {
									v251 = v151.wrapping_add(v77);
									if v161 {
										if ((v251 < v120)) {
											v151 = v251;
											continue 'l34;
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							}
						} else {
							return;
						}
					}
				}
			}
		}
	}
}

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if38ed1ffc62c70fd(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v333: bool;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v508: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v736: R<2>;
	let mut v741: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: u32;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v517: R<4>;
	let mut v519: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: f32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v371: R<2>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v376: u64;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v480: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: u32;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v413: R<2>;
	let mut v494: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: f32;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v426: R<4>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v436: R<2>;
	let mut v442: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v421: R<2>;
	let mut v445: u32;
	let mut v546: R<2>;
	let mut v548: R<4>;
	let mut v550: R<4>;
	let mut v551: u64;
	let mut v553: R<4>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v719: R<4>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: bool;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v564: R<2>;
	let mut v568: R<2>;
	let mut v573: R<2>;
	let mut v578: R<2>;
	let mut v583: R<2>;
	let mut v587: R<2>;
	let mut v634: R<2>;
	let mut v589: R<2>;
	let mut v593: R<2>;
	let mut v598: R<2>;
	let mut v603: R<2>;
	let mut v608: R<2>;
	let mut v613: R<2>;
	let mut v618: R<2>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v632: R<2>;
	let mut v733: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v684: u32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v652: R<2>;
	let mut v665: R<4>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v675: R<2>;
	let mut v681: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v660: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	'b5: {
		v20 = k;
		v21 = (*cx.argv.add(0) as u64);
		v22 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v41 = R([vdupq_n_u32(0); 2]);
		v64 = false;
		v66 = (((v21 as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
	v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v104 = iota(cx.lid0);
	v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v106 = and_r(v104, splat(0xffff));
	v109 = v103.wrapping_mul(((((v105 as u16)) as u32)));
	v111 = add_r(splat(v109 as u32), v106);
	v113 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v114 = v66.checked_div(v68).unwrap_or(0);
	v115 = bsl_r(v20, { let w0 = words2(v111); let w1 = words2(splat(v114 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v117 = sub_r(v111, mul_r(v115, splat(v114 as u32)));
	v118 = cge_r(v111, splat(v66 as u32));
	v121 = orr_r(v118, cge_r(v117, splat(v113 as u32)));
	v122 = and_r(v20, v121);
	v123 = bic_r(v20, v122);
	v124 = any(&v123);
	if v124 {
		'b14: {
			v127 = add_r(mul_r(v117, splat(v68 as u32)), v115);
			v128 = (v70 <= 8u32);
			if ((0u32 < v70)) {
				v133 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(0u64), v117);
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v70)) {
				v140 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(32u64), v117);
				v143 = v140;
				break 'b17;
			} else {
				v143 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v70)) {
				v147 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(64u64), v117);
				v150 = v147;
				break 'b20;
			} else {
				v150 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v70)) {
				v154 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(96u64), v117);
				v157 = v154;
				break 'b23;
			} else {
				v157 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v70)) {
				v161 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(128u64), v117);
				v164 = v161;
				break 'b26;
			} else {
				v164 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v70)) {
				v168 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(160u64), v117);
				v171 = v168;
				break 'b29;
			} else {
				v171 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v70)) {
				v175 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(192u64), v117);
				v178 = v175;
				break 'b32;
			} else {
				v178 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v70)) {
				v182 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v123, v22.wrapping_add(224u64), v117);
				v185 = v182;
				break 'b35;
			} else {
				v185 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v128 {
				v195 = bsl_r(v123, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v136, v143), v150), v157), v164), v171), v178), v185), splat(256u32 as u32)), splat(if v128 { u32::MAX } else { 0 }));
				v198 = v195;
				break 'b38;
			} else {
				v198 = splat(if v128 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b43: {
			v199 = v198;
			v200 = and_r(v123, v199);
			v201 = bic_r(v123, v199);
			v203 = orr_r(v136, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v143.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v205 = orr_r(v203, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v208 = bsl_r(v200, orr_r(v205, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v210 = orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v212 = orr_r(v210, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v215 = bsl_r(v200, orr_r(v212, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v185.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
			v216 = any(&v201);
			if v216 {
				v220 = bsl_r(v201, orr_r(v136, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v143.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v223 = bsl_r(v201, orr_r(v150, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v226 = bsl_r(v201, orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v229 = bsl_r(v201, orr_r(v178, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v185.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				if ((!v128)) {
					'b48: {
						if ((8u32 < v70)) {
							v256 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(256u64), v117);
							v259 = v256;
							break 'b48;
						} else {
							v259 = splat(0u32 as u32);
							break 'b48;
						}
					}
					'b57: {
						if ((9u32 < v70)) {
							v263 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(288u64), v117);
							v266 = v263;
							break 'b57;
						} else {
							v266 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b70: {
						if ((10u32 < v70)) {
							v270 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(320u64), v117);
							v273 = v270;
							break 'b70;
						} else {
							v273 = splat(0u32 as u32);
							break 'b70;
						}
					}
					'b83: {
						if ((11u32 < v70)) {
							v277 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(352u64), v117);
							v280 = v277;
							break 'b83;
						} else {
							v280 = splat(0u32 as u32);
							break 'b83;
						}
					}
					'b102: {
						if ((12u32 < v70)) {
							v284 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(384u64), v117);
							v287 = v284;
							break 'b102;
						} else {
							v287 = splat(0u32 as u32);
							break 'b102;
						}
					}
					'b122: {
						if ((13u32 < v70)) {
							v291 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(416u64), v117);
							v294 = v291;
							break 'b122;
						} else {
							v294 = splat(0u32 as u32);
							break 'b122;
						}
					}
					'b134: {
						if ((14u32 < v70)) {
							v298 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(448u64), v117);
							v301 = v298;
							break 'b134;
						} else {
							v301 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b142: {
						if ((15u32 < v70)) {
							v305 = ib338e603f023eb1c(cx, fp.wrapping_add(29184), v201, v22.wrapping_add(480u64), v117);
							v308 = v305;
							break 'b142;
						} else {
							v308 = splat(0u32 as u32);
							break 'b142;
						}
					}
					v311 = bsl_r(v201, orr_r(v259, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v266.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v314 = bsl_r(v201, orr_r(v273, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v280.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v317 = bsl_r(v201, orr_r(v287, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v294.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v320 = bsl_r(v201, orr_r(v301, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v308.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					(v233, v234, v235, v236, v237, v238, v239, v240) = (v220, v223, v226, v229, v311, v314, v317, v320);
					break 'b43;
				} else {
					(v233, v234, v235, v236, v237, v238, v239, v240) = (v220, v223, v226, v229, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b43;
				}
			} else {
				(v233, v234, v235, v236, v237, v238, v239, v240) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b43;
			}
		}
		'b50: {
			v244 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v115.0[r], v123.0[r]); r += 1; } R(_o) };
			v245 = add_r(v115, splat(1u32 as u32));
			v249 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v245.0[r], v123.0[r]); r += 1; } R(_o) };
			v250 = any(&v200);
			if v250 {
				(v327, v328, v329, v330, v331, v332) = (v200, v244, v41, splat(if v64 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l49: loop {
					v333 = any(&v327);
					if v333 {
						v336 = clt_r(v328, v249);
						v337 = and_r(v327, v336);
						v338 = any(&v337);
						if v338 {
							'b73: {
								v342 = mul64(cat_w(v328, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v344 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v328.0[r], v337.0[r]); r += 1; } R(_o) };
								if v338 {
									if ((0u32 < v72)) {
										(v347, v348, v349, v350, v351) = (v337, v344, v41, v330, 0u32);
										'l78: loop {
											'b96: {
												v353 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v348.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v354 = and_r(v347, v353);
												v355 = orr_r(v349, v354);
												v356 = bic_r(v347, v355);
												v357 = bic_r(v356, v122);
												v358 = any(&v357);
												if v358 {
													'b105: {
														v371 = mul_r(v348, splat(2u32 as u32));
														v373 = mul64(cat_w(v371, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v375 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v357, v371), 8);
														v376 = v27.wrapping_add(8u64);
														v378 = ld_u64((0u64.wrapping_add((v376 as u64))) as *const u8, ix_on(v357, v371), 8);
														v379 = lo::<2, 4>(v375);
														v381 = lo::<2, 4>(shr64(v375, (32u64 as u32) % 64));
														v382 = and_r(v379, splat(65535u32 as u32));
														v383 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v379.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v385 = clt_r(v382, splat(4u32 as u32));
														v386 = bic_r(v357, v385);
														v387 = bsl_r(v386, v215, v208);
														v391 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v387.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v382, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v393 = ceq_r(v383, splat(1u32 as u32));
														v394 = and_r(v357, v393);
														v395 = bic_r(v357, v393);
														v397 = bsl_r(v394, clt_r(v391, v381), v350);
														v398 = any(&v395);
														if v398 {
															v405 = ceq_r(v383, splat(0u32 as u32));
															v406 = and_r(v395, v405);
															v407 = bic_r(v395, v405);
															v409 = bsl_r(v406, ceq_r(v391, v381), v397);
															v410 = any(&v407);
															if v410 {
																v426 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v381, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v428 = and_r(v391, splat(0xffff));
																v429 = clt_r(v428, splat(512u32 as u32));
																v430 = v429;
																v431 = and_r(v407, v430);
																v436 = lda_u32(add64(v426, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v428.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v431);
																v442 = bsl_r(v407, and_r(v429, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v436.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v428, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v409);
																v413 = v442;
																break 'b105;
															} else {
																v413 = v409;
																break 'b105;
															}
														} else {
															v413 = v397;
															break 'b105;
														}
													}
													v414 = v413;
													v415 = bic_r(v357, v414);
													v416 = lo::<2, 4>(v378);
													v421 = bsl_r(v357, bsl_r(v415, (lo::<2, 4>(shr64(v378, (32u64 as u32) % 64))), v416), v348);
													(v401, v402) = (v421, v413);
													break 'b96;
												} else {
													(v401, v402) = (v348, v350);
													break 'b96;
												}
											}
											if v358 {
												v445 = v351.wrapping_add(1u32);
												if v358 {
													if ((v445 < v72)) {
														(v347, v348, v349, v350, v351) = (v357, v401, v355, v402, v445);
														continue 'l78;
													} else {
														(v360, v361) = (v401, v402);
														break 'b73;
													}
												} else {
													(v360, v361) = (v401, v402);
													break 'b73;
												}
											} else {
												(v360, v361) = (v401, v402);
												break 'b73;
											}
										}
									} else {
										(v360, v361) = (v344, v330);
										break 'b73;
									}
								} else {
									(v360, v361) = (v344, v330);
									break 'b73;
								}
							}
							'b88: {
								v362 = bic_r(v337, v122);
								v363 = any(&v362);
								if v363 {
									v454 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v360.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v455 = and_r(v362, v454);
									v456 = f32::from_bits(2143289344u32 as u32);
									v457 = bsl_r(v455, splat(v456.to_bits()), v331);
									v458 = bsl_r(v455, splat(v456.to_bits()), v332);
									v459 = orr_r(v329, v455);
									v460 = bic_r(v362, v459);
									v461 = bic_r(v460, v122);
									v462 = any(&v461);
									if v462 {
										v474 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v360, splat((1i64 as i32) as u32)));
										v476 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v328.0[r], v461.0[r]); r += 1; } R(_o) };
										v480 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v461, v474), 8);
										v483 = ((lo::<2, 4>(v480)));
										v484 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v476.0[r], v483.0[r], v458.0[r]); r += 1; } R(_o) };
										v485 = bsl_r(v461, v484, v458);
										v489 = ((lo::<2, 4>(shr64(v480, (32u64 as u32) % 64))));
										v490 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v476.0[r], v489.0[r], v457.0[r]); r += 1; } R(_o) };
										v491 = bsl_r(v461, v490, v457);
										(v465, v466, v467) = (v459, v491, v485);
										break 'b88;
									} else {
										(v465, v466, v467) = (v459, v457, v458);
										break 'b88;
									}
								} else {
									(v465, v466, v467) = (v329, v331, v332);
									break 'b88;
								}
							}
							v468 = bic_r(v337, v465);
							v469 = bic_r(v468, v122);
							v470 = any(&v469);
							if v470 {
								v494 = add_r(v328, splat(1u32 as u32));
								(v327, v328, v329, v330, v331, v332) = (v469, v494, v465, v361, v466, v467);
								continue 'l49;
							} else {
								(v324, v325) = (v466, v467);
								break 'b50;
							}
						} else {
							(v324, v325) = (v331, v332);
							break 'b50;
						}
					} else {
						(v324, v325) = (v331, v332);
						break 'b50;
					}
				}
			} else {
				(v324, v325) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b50;
			}
		}
		'b61: {
			if v216 {
				(v502, v503, v504, v505, v506, v507) = (v201, v244, v41, splat(if v64 { u32::MAX } else { 0 }), v324, v325);
				'l60: loop {
					v508 = any(&v502);
					if v508 {
						v511 = clt_r(v503, v249);
						v512 = and_r(v502, v511);
						v513 = any(&v512);
						if v513 {
							'b91: {
								v517 = mul64(cat_w(v503, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v519 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v503.0[r], v512.0[r]); r += 1; } R(_o) };
								if v513 {
									if ((0u32 < v72)) {
										(v522, v523, v524, v525, v526) = (v512, v519, v41, v505, 0u32);
										'l99: loop {
											'b119: {
												v528 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v523.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v529 = and_r(v522, v528);
												v530 = orr_r(v524, v529);
												v531 = bic_r(v522, v530);
												v532 = bic_r(v531, v122);
												v533 = any(&v532);
												if v533 {
													'b125: {
														v546 = mul_r(v523, splat(2u32 as u32));
														v548 = mul64(cat_w(v546, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v550 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v532, v546), 8);
														v551 = v27.wrapping_add(8u64);
														v553 = ld_u64((0u64.wrapping_add((v551 as u64))) as *const u8, ix_on(v532, v546), 8);
														v554 = lo::<2, 4>(v550);
														v556 = lo::<2, 4>(shr64(v550, (32u64 as u32) % 64));
														v557 = and_r(v554, splat(65535u32 as u32));
														v558 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v554.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v128 {
															v564 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v557.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v568 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(0u32 as u32)), splat(1))), v233);
															v573 = orr_r(v568, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(1u32 as u32)), splat(1))), v234));
															v578 = orr_r(v573, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(2u32 as u32)), splat(1))), v235));
															v583 = orr_r(v578, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v564, splat(3u32 as u32)), splat(1))), v236));
															v587 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v583.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v557, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v634 = v587;
															break 'b125;
														} else {
															v589 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v557.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v593 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(0u32 as u32)), splat(1))), v233);
															v598 = orr_r(v593, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(1u32 as u32)), splat(1))), v234));
															v603 = orr_r(v598, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(2u32 as u32)), splat(1))), v235));
															v608 = orr_r(v603, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(3u32 as u32)), splat(1))), v236));
															v613 = orr_r(v608, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(4u32 as u32)), splat(1))), v237));
															v618 = orr_r(v613, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(5u32 as u32)), splat(1))), v238));
															v623 = orr_r(v618, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(6u32 as u32)), splat(1))), v239));
															v628 = orr_r(v623, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v589, splat(7u32 as u32)), splat(1))), v240));
															v632 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v628.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v557, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v634 = v632;
															break 'b125;
														}
													}
													'b137: {
														v636 = ceq_r(v558, splat(1u32 as u32));
														v637 = and_r(v532, v636);
														v638 = bic_r(v532, v636);
														v640 = bsl_r(v637, clt_r(v634, v556), v525);
														v641 = any(&v638);
														if v641 {
															v644 = ceq_r(v558, splat(0u32 as u32));
															v645 = and_r(v638, v644);
															v646 = bic_r(v638, v644);
															v648 = bsl_r(v645, ceq_r(v634, v556), v640);
															v649 = any(&v646);
															if v649 {
																v665 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v556, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v667 = and_r(v634, splat(0xffff));
																v668 = clt_r(v667, splat(512u32 as u32));
																v669 = v668;
																v670 = and_r(v646, v669);
																v675 = lda_u32(add64(v665, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v667.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v670);
																v681 = bsl_r(v646, and_r(v668, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v675.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v667, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v648);
																v652 = v681;
																break 'b137;
															} else {
																v652 = v648;
																break 'b137;
															}
														} else {
															v652 = v640;
															break 'b137;
														}
													}
													v653 = v652;
													v654 = bic_r(v532, v653);
													v655 = lo::<2, 4>(v553);
													v660 = bsl_r(v532, bsl_r(v654, (lo::<2, 4>(shr64(v553, (32u64 as u32) % 64))), v655), v523);
													(v561, v562) = (v660, v652);
													break 'b119;
												} else {
													(v561, v562) = (v523, v525);
													break 'b119;
												}
											}
											if v533 {
												v684 = v526.wrapping_add(1u32);
												if v533 {
													if ((v684 < v72)) {
														(v522, v523, v524, v525, v526) = (v532, v561, v530, v562, v684);
														continue 'l99;
													} else {
														(v535, v536) = (v561, v562);
														break 'b91;
													}
												} else {
													(v535, v536) = (v561, v562);
													break 'b91;
												}
											} else {
												(v535, v536) = (v561, v562);
												break 'b91;
											}
										}
									} else {
										(v535, v536) = (v519, v505);
										break 'b91;
									}
								} else {
									(v535, v536) = (v519, v505);
									break 'b91;
								}
							}
							'b112: {
								v537 = bic_r(v512, v122);
								v538 = any(&v537);
								if v538 {
									v693 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v535.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v694 = and_r(v537, v693);
									v695 = f32::from_bits(2143289344u32 as u32);
									v696 = bsl_r(v694, splat(v695.to_bits()), v506);
									v697 = bsl_r(v694, splat(v695.to_bits()), v507);
									v698 = orr_r(v504, v694);
									v699 = bic_r(v537, v698);
									v700 = bic_r(v699, v122);
									v701 = any(&v700);
									if v701 {
										v713 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v535, splat((1i64 as i32) as u32)));
										v715 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v503.0[r], v700.0[r]); r += 1; } R(_o) };
										v719 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v700, v713), 8);
										v722 = ((lo::<2, 4>(v719)));
										v723 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v715.0[r], v722.0[r], v697.0[r]); r += 1; } R(_o) };
										v724 = bsl_r(v700, v723, v697);
										v728 = ((lo::<2, 4>(shr64(v719, (32u64 as u32) % 64))));
										v729 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v715.0[r], v728.0[r], v696.0[r]); r += 1; } R(_o) };
										v730 = bsl_r(v700, v729, v696);
										(v704, v705, v706) = (v698, v730, v724);
										break 'b112;
									} else {
										(v704, v705, v706) = (v698, v696, v697);
										break 'b112;
									}
								} else {
									(v704, v705, v706) = (v504, v506, v507);
									break 'b112;
								}
							}
							v707 = bic_r(v512, v704);
							v708 = bic_r(v707, v122);
							v709 = any(&v708);
							if v709 {
								v733 = add_r(v503, splat(1u32 as u32));
								(v502, v503, v504, v505, v506, v507) = (v708, v733, v704, v536, v705, v706);
								continue 'l60;
							} else {
								(v499, v500) = (v706, v705);
								break 'b61;
							}
						} else {
							(v499, v500) = (v507, v506);
							break 'b61;
						}
					} else {
						(v499, v500) = (v507, v506);
						break 'b61;
					}
				}
			} else {
				(v499, v500) = (v325, v324);
				break 'b61;
			}
		}
		if v124 {
			v736 = mul_r(splat(2u32 as u32), v127);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v499, v736, v123); for r in 0..2 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v741 = add_r(v736, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v500, v741, v123); for r in 0..2 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `packBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5edfb64ac82cc2c(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<2>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v78: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v104: u32;
	'b5: {
		v3 = k;
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = and_r(v3, v52);
	v54 = bic_r(v3, v53);
	v55 = any(&v54);
	if v55 {
		'b15: {
			v57 = mul_r(splat(32u32 as u32), v50);
			v58 = bsl_r(v54, { let w0 = words2(v57); let w1 = words2(splat(v17 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			if v55 {
				(v61, v62, v63, v64) = (v54, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v65 = add_r(v58, splat(v62 as u32));
						v66 = cge_r(v65, splat(v15 as u32));
						v67 = mul_r(v65, splat(v17 as u32));
						v71 = orr_r(v66, cge_r(v67, add_r(v57, splat(32u32 as u32))));
						v72 = and_r(v61, v71);
						v73 = orr_r(v63, v72);
						v74 = bic_r(v61, v73);
						v75 = bic_r(v74, v53);
						v76 = any(&v75);
						if v76 {
							v82 = v67;
							v84 = sub_r(v82, v57);
							v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v65.0[r], v75.0[r]); r += 1; } R(_o) };
							v90 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v84.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
							v91 = bic_r(v75, v90);
							v93 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v88.0[r], vreinterpretq_s32_u32(vandq_u32(v84.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
							v99 = bsl_r(v75, orr_r(v64, bsl_r(v91, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v88.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v84).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v93)), v64);
							v102 = v99;
							break 'b20;
						} else {
							v102 = v64;
							break 'b20;
						}
					}
					if v76 {
						v104 = v62.wrapping_add(1u32);
						if v76 {
							if ((v104 < 34u32)) {
								(v61, v62, v63, v64) = (v75, v104, v73, v102);
								continue 'l14;
							} else {
								v78 = v102;
								break 'b15;
							}
						} else {
							v78 = v102;
							break 'b15;
						}
					} else {
						v78 = v102;
						break 'b15;
					}
				}
			} else {
				v78 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v55 {
			{ let v: R<2> = v78; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v54.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if5f86bc595b3d0ba(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v106 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v108 = clt_r(v89, splat(v106 as u32));
					v109 = and_r(v88, v108);
					v110 = any(&v109);
					if v110 {
						v115 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
						v117 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v109, v89), 12);
						v119 = bsl_r(v109, add_r(v90, v117), v90);
						v121 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v109, v89), 12);
						v123 = bsl_r(v109, add_r(v91, v121), v91);
						v125 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v109, v89), 12);
						v127 = bsl_r(v109, add_r(v92, v125), v92);
						if v110 {
							v130 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v109, v130, v119, v123, v127);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v119, v123, v127);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = any(&v99);
				if v100 {
					{ let mut b = bits(&v99); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words2(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let mut b = bits(&v138); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words2(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let mut b = bits(&v146); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words2(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(64) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7f0161ed01a6c9d(cx: Cx, k: R<2>) {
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v150: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v234: u32;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = and_r(v1, v104);
					v106 = bic_r(v1, v105);
					v107 = any(&v106);
					if v107 {
						v109 = v77.wrapping_mul(v30);
						v113 = v8.wrapping_add((((v109.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v114 = (v109 as u64);
						v116 = v9.wrapping_add(v114.wrapping_mul(12u64));
						v120 = v10.wrapping_add((((v109.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v121 = v114.wrapping_mul(2u64);
						v122 = v5.wrapping_add(v121);
						v123 = v6.wrapping_add(v121);
						v124 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						v125 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
						v127 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
						if v107 {
							if ((v64 < v96)) {
								v130 = v64;
								'l27: loop {
									'b30: {
										v132 = ((v130 as u64)).wrapping_mul(2u64);
										v134 = (((v122.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v135 = (v134 as u32);
										v137 = (((v123.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v138 = (v137 as u32);
										v140 = ceq_r(v63, splat(0u32 as u32));
										v141 = and_r(v106, v140);
										v142 = any(&v141);
										if v142 {
											v150 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 8], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v175 = (((v171 as u64)) as *const i32).read_unaligned();
											(((v171 as u64)) as *mut i32).write_unaligned(v175.wrapping_sub(v174));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v180 = v135.wrapping_mul(v32);
										v181 = add_r(splat(v180 as u32), v125);
										v185 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v120 as u64))) as *const u32, v181.0[r], v106.0[r]); r += 1; } R(_o) };
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v229 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v229, v228), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v107 {
										v234 = v130.wrapping_add(v76);
										if v107 {
											if ((v234 < v96)) {
												v130 = v234;
												continue 'l27;
											} else {
												return;
											}
										} else {
											return;
										}
									} else {
										return;
									}
								}
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `predictForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if92b55e1832378be(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v17: R<2>;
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
	let mut v29: u32;
	let mut v35: R<2>;
	let mut v59: bool;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v90: u32;
	let mut v95: u32;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v122: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v170: u64;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v449: bool;
	let mut v441: bool;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v458: R<4>;
	let mut v460: R<2>;
	let mut v624: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v863: R<2>;
	let mut v868: R<2>;
	let mut v198: u64;
	let mut v200: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: u32;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v633: R<4>;
	let mut v635: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: f32;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v491: R<4>;
	let mut v492: u64;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v596: R<4>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: u32;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v529: R<2>;
	let mut v610: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: f32;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v542: R<4>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v552: R<2>;
	let mut v558: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v537: R<2>;
	let mut v561: u32;
	let mut v662: R<2>;
	let mut v664: R<4>;
	let mut v666: R<4>;
	let mut v667: u64;
	let mut v669: R<4>;
	let mut v670: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v840: R<2>;
	let mut v842: R<2>;
	let mut v846: R<4>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v680: R<2>;
	let mut v684: R<2>;
	let mut v689: R<2>;
	let mut v694: R<2>;
	let mut v699: R<2>;
	let mut v703: R<2>;
	let mut v706: R<2>;
	let mut v860: R<2>;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v713: bool;
	let mut v715: R<2>;
	let mut v719: R<2>;
	let mut v724: R<2>;
	let mut v729: R<2>;
	let mut v734: R<2>;
	let mut v739: R<2>;
	let mut v744: R<2>;
	let mut v749: R<2>;
	let mut v754: R<2>;
	let mut v758: R<2>;
	let mut v763: R<4>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v811: u32;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v779: R<2>;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v792: R<4>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v802: R<2>;
	let mut v808: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v787: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v317: u64;
	let mut v319: u32;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v345: u64;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v359: u64;
	let mut v361: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v367: R<2>;
	let mut v373: u64;
	let mut v375: u32;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v401: u64;
	let mut v403: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v415: u64;
	let mut v417: u32;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	'b5: {
		v17 = k;
		v18 = (*cx.argv.add(0) as u64);
		v19 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v35 = R([vdupq_n_u32(0); 2]);
		v59 = false;
		v61 = (((v18 as u64)) as *const u32).read_unaligned();
		v63 = (((v18.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v18.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v28.wrapping_add((((v29 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v28.wrapping_add((((v29.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v28.wrapping_add((((v29.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = and_r(v101, splat(0xffff));
	v106 = v100.wrapping_mul(((((v102 as u16)) as u32)));
	v108 = add_r(splat(v106 as u32), v103);
	v110 = cge_r(v108, splat(v61 as u32));
	v111 = and_r(v17, v110);
	v112 = bic_r(v17, v111);
	v113 = any(&v112);
	if v113 {
		'b16: {
			v115 = v61.checked_div(v63).unwrap_or(0);
			v116 = bsl_r(v112, { let w0 = words2(v108); let w1 = words2(splat(v115 as u32)); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v118 = sub_r(v108, mul_r(v116, splat(v115 as u32)));
			v120 = add_r(mul_r(v118, splat(v63 as u32)), v116);
			v121 = (v65 <= 8u32);
			v122 = (v65 <= 16u32);
			if v122 {
				'b17: {
					if ((0u32 < v65)) {
						v156 = v19.wrapping_add((((0u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v158 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v160 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v156, ((v158 as u16)), v118);
						v161 = v160;
						v164 = v161;
						break 'b17;
					} else {
						v164 = splat(0u32 as u32);
						break 'b17;
					}
				}
				'b24: {
					if ((1u32 < v65)) {
						v170 = v19.wrapping_add((((1u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v172 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v174 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v170, ((v172 as u16)), v118);
						v175 = v174;
						v178 = v175;
						break 'b24;
					} else {
						v178 = splat(0u32 as u32);
						break 'b24;
					}
				}
				'b35: {
					if ((2u32 < v65)) {
						v184 = v19.wrapping_add((((2u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v186 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v188 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v184, ((v186 as u16)), v118);
						v189 = v188;
						v192 = v189;
						break 'b35;
					} else {
						v192 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b49: {
					if ((3u32 < v65)) {
						v198 = v19.wrapping_add((((3u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v200 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v202 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v198, ((v200 as u16)), v118);
						v203 = v202;
						v206 = v203;
						break 'b49;
					} else {
						v206 = splat(0u32 as u32);
						break 'b49;
					}
				}
				'b65: {
					if ((4u32 < v65)) {
						v212 = v19.wrapping_add((((4u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v214 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v216 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v212, ((v214 as u16)), v118);
						v217 = v216;
						v220 = v217;
						break 'b65;
					} else {
						v220 = splat(0u32 as u32);
						break 'b65;
					}
				}
				'b86: {
					if ((5u32 < v65)) {
						v226 = v19.wrapping_add((((5u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v228 = (((v20.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v230 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v226, ((v228 as u16)), v118);
						v231 = v230;
						v234 = v231;
						break 'b86;
					} else {
						v234 = splat(0u32 as u32);
						break 'b86;
					}
				}
				'b103: {
					if ((6u32 < v65)) {
						v240 = v19.wrapping_add((((6u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v242 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v244 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v240, ((v242 as u16)), v118);
						v245 = v244;
						v248 = v245;
						break 'b103;
					} else {
						v248 = splat(0u32 as u32);
						break 'b103;
					}
				}
				'b115: {
					if ((7u32 < v65)) {
						v254 = v19.wrapping_add((((7u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
						v256 = (((v20.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v258 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v112, v254, ((v256 as u16)), v118);
						v259 = v258;
						v262 = v259;
						break 'b115;
					} else {
						v262 = splat(0u32 as u32);
						break 'b115;
					}
				}
				'b118: {
					if v121 {
						v272 = bsl_r(v112, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v164, v178), v192), v206), v220), v234), v248), v262), splat(256u32 as u32)), splat(if v121 { u32::MAX } else { 0 }));
						v275 = v272;
						break 'b118;
					} else {
						v275 = splat(if v121 { u32::MAX } else { 0 });
						break 'b118;
					}
				}
				v276 = v275;
				v277 = and_r(v112, v276);
				v278 = bic_r(v112, v276);
				v279 = bsl_r(v277, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v281 = orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v283 = orr_r(v281, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v286 = bsl_r(v277, orr_r(v283, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v288 = orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v290 = orr_r(v288, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v293 = bsl_r(v277, orr_r(v290, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
				v294 = any(&v278);
				if v294 {
					v298 = bsl_r(v278, orr_r(v164, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v301 = bsl_r(v278, orr_r(v192, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v206.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v304 = bsl_r(v278, orr_r(v220, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v234.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					v307 = bsl_r(v278, orr_r(v248, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
					if ((!v121)) {
						'b125: {
							if ((8u32 < v65)) {
								v317 = v19.wrapping_add((((8u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v319 = (((v20.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v321 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v317, ((v319 as u16)), v118);
								v322 = v321;
								v325 = v322;
								break 'b125;
							} else {
								v325 = splat(0u32 as u32);
								break 'b125;
							}
						}
						'b128: {
							if ((9u32 < v65)) {
								v331 = v19.wrapping_add((((9u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v333 = (((v20.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v335 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v331, ((v333 as u16)), v118);
								v336 = v335;
								v339 = v336;
								break 'b128;
							} else {
								v339 = splat(0u32 as u32);
								break 'b128;
							}
						}
						'b131: {
							if ((10u32 < v65)) {
								v345 = v19.wrapping_add((((10u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v347 = (((v20.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v349 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v345, ((v347 as u16)), v118);
								v350 = v349;
								v353 = v350;
								break 'b131;
							} else {
								v353 = splat(0u32 as u32);
								break 'b131;
							}
						}
						'b134: {
							if ((11u32 < v65)) {
								v359 = v19.wrapping_add((((11u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v361 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v363 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v359, ((v361 as u16)), v118);
								v364 = v363;
								v367 = v364;
								break 'b134;
							} else {
								v367 = splat(0u32 as u32);
								break 'b134;
							}
						}
						'b137: {
							if ((12u32 < v65)) {
								v373 = v19.wrapping_add((((12u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v375 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v377 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v373, ((v375 as u16)), v118);
								v378 = v377;
								v381 = v378;
								break 'b137;
							} else {
								v381 = splat(0u32 as u32);
								break 'b137;
							}
						}
						'b140: {
							if ((13u32 < v65)) {
								v387 = v19.wrapping_add((((13u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v389 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v391 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v387, ((v389 as u16)), v118);
								v392 = v391;
								v395 = v392;
								break 'b140;
							} else {
								v395 = splat(0u32 as u32);
								break 'b140;
							}
						}
						'b143: {
							if ((14u32 < v65)) {
								v401 = v19.wrapping_add((((14u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v403 = (((v20.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v405 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v401, ((v403 as u16)), v118);
								v406 = v405;
								v409 = v406;
								break 'b143;
							} else {
								v409 = splat(0u32 as u32);
								break 'b143;
							}
						}
						'b146: {
							if ((15u32 < v65)) {
								v415 = v19.wrapping_add((((15u32.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
								v417 = (((v20.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v419 = i701a6fdf991dc019(cx, fp.wrapping_add(27136), v278, v415, ((v417 as u16)), v118);
								v420 = v419;
								v423 = v420;
								break 'b146;
							} else {
								v423 = splat(0u32 as u32);
								break 'b146;
							}
						}
						v426 = bsl_r(v278, orr_r(v325, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v429 = bsl_r(v278, orr_r(v353, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v367.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v432 = bsl_r(v278, orr_r(v381, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v395.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						v435 = bsl_r(v278, orr_r(v409, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v423.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(0u32 as u32));
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, v426, v429, v432, v435);
						break 'b16;
					} else {
						(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, v298, v301, v304, v307, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b16;
					}
				} else {
					(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (v279, v286, v293, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b16;
				}
			} else {
				(v128, v129, v130, v131, v132, v133, v134, v135, v136, v137, v138) = (splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b16;
			}
		}
		'b23: {
			v142 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v116.0[r], v112.0[r]); r += 1; } R(_o) };
			v143 = add_r(v116, splat(1u32 as u32));
			v147 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v23 as u64))) as *const u32, v143.0[r], v112.0[r]); r += 1; } R(_o) };
			v148 = v128;
			v149 = and_r(v112, v148);
			v150 = bic_r(v112, v148);
			v151 = any(&v149);
			if v151 {
				(v443, v444, v445, v446, v447, v448) = (v149, v142, v35, splat(if v59 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l22: loop {
					v449 = any(&v443);
					if v449 {
						v452 = clt_r(v444, v147);
						v453 = and_r(v443, v452);
						v454 = any(&v453);
						if v454 {
							'b46: {
								v458 = mul64(cat_w(v444, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v460 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v444.0[r], v453.0[r]); r += 1; } R(_o) };
								if v454 {
									if ((0u32 < v67)) {
										(v463, v464, v465, v466, v467) = (v453, v460, v35, v446, 0u32);
										'l50: loop {
											'b68: {
												v469 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v470 = and_r(v463, v469);
												v471 = orr_r(v465, v470);
												v472 = bic_r(v463, v471);
												v473 = bic_r(v472, v111);
												v474 = any(&v473);
												if v474 {
													'b78: {
														v487 = mul_r(v464, splat(2u32 as u32));
														v489 = mul64(cat_w(v487, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v491 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v473, v487), 8);
														v492 = v21.wrapping_add(8u64);
														v494 = ld_u64((0u64.wrapping_add((v492 as u64))) as *const u8, ix_on(v473, v487), 8);
														v495 = lo::<2, 4>(v491);
														v497 = lo::<2, 4>(shr64(v491, (32u64 as u32) % 64));
														v498 = and_r(v495, splat(65535u32 as u32));
														v499 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v495.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														v501 = clt_r(v498, splat(4u32 as u32));
														v502 = bic_r(v473, v501);
														v503 = bsl_r(v502, v130, v129);
														v507 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v503.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v498, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(255u32 as u32));
														v509 = ceq_r(v499, splat(1u32 as u32));
														v510 = and_r(v473, v509);
														v511 = bic_r(v473, v509);
														v513 = bsl_r(v510, clt_r(v507, v497), v466);
														v514 = any(&v511);
														if v514 {
															v521 = ceq_r(v499, splat(0u32 as u32));
															v522 = and_r(v511, v521);
															v523 = bic_r(v511, v521);
															v525 = bsl_r(v522, ceq_r(v507, v497), v513);
															v526 = any(&v523);
															if v526 {
																v542 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v497, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v544 = and_r(v507, splat(0xffff));
																v545 = clt_r(v544, splat(512u32 as u32));
																v546 = v545;
																v547 = and_r(v523, v546);
																v552 = lda_u32(add64(v542, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v544.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v547);
																v558 = bsl_r(v523, and_r(v545, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v552.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v544, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v525);
																v529 = v558;
																break 'b78;
															} else {
																v529 = v525;
																break 'b78;
															}
														} else {
															v529 = v513;
															break 'b78;
														}
													}
													v530 = v529;
													v531 = bic_r(v473, v530);
													v532 = lo::<2, 4>(v494);
													v537 = bsl_r(v473, bsl_r(v531, (lo::<2, 4>(shr64(v494, (32u64 as u32) % 64))), v532), v464);
													(v517, v518) = (v537, v529);
													break 'b68;
												} else {
													(v517, v518) = (v464, v466);
													break 'b68;
												}
											}
											if v474 {
												v561 = v467.wrapping_add(1u32);
												if v474 {
													if ((v561 < v67)) {
														(v463, v464, v465, v466, v467) = (v473, v517, v471, v518, v561);
														continue 'l50;
													} else {
														(v476, v477) = (v517, v518);
														break 'b46;
													}
												} else {
													(v476, v477) = (v517, v518);
													break 'b46;
												}
											} else {
												(v476, v477) = (v517, v518);
												break 'b46;
											}
										}
									} else {
										(v476, v477) = (v460, v446);
										break 'b46;
									}
								} else {
									(v476, v477) = (v460, v446);
									break 'b46;
								}
							}
							'b61: {
								v478 = bic_r(v453, v111);
								v479 = any(&v478);
								if v479 {
									v570 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v476.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v571 = and_r(v478, v570);
									v572 = f32::from_bits(2143289344u32 as u32);
									v573 = bsl_r(v571, splat(v572.to_bits()), v447);
									v574 = bsl_r(v571, splat(v572.to_bits()), v448);
									v575 = orr_r(v445, v571);
									v576 = bic_r(v478, v575);
									v577 = bic_r(v576, v111);
									v578 = any(&v577);
									if v578 {
										v590 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v476, splat((1i64 as i32) as u32)));
										v592 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v444.0[r], v577.0[r]); r += 1; } R(_o) };
										v596 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v577, v590), 8);
										v599 = ((lo::<2, 4>(v596)));
										v600 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v592.0[r], v599.0[r], v574.0[r]); r += 1; } R(_o) };
										v601 = bsl_r(v577, v600, v574);
										v605 = ((lo::<2, 4>(shr64(v596, (32u64 as u32) % 64))));
										v606 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v592.0[r], v605.0[r], v573.0[r]); r += 1; } R(_o) };
										v607 = bsl_r(v577, v606, v573);
										(v581, v582, v583) = (v575, v607, v601);
										break 'b61;
									} else {
										(v581, v582, v583) = (v575, v573, v574);
										break 'b61;
									}
								} else {
									(v581, v582, v583) = (v445, v447, v448);
									break 'b61;
								}
							}
							v584 = bic_r(v453, v581);
							v585 = bic_r(v584, v111);
							v586 = any(&v585);
							if v586 {
								v610 = add_r(v444, splat(1u32 as u32));
								(v443, v444, v445, v446, v447, v448) = (v585, v610, v581, v477, v582, v583);
								continue 'l22;
							} else {
								(v439, v440) = (v582, v583);
								break 'b23;
							}
						} else {
							(v439, v440) = (v447, v448);
							break 'b23;
						}
					} else {
						(v439, v440) = (v447, v448);
						break 'b23;
					}
				}
			} else {
				(v439, v440) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b23;
			}
		}
		'b34: {
			v441 = any(&v150);
			if v441 {
				(v618, v619, v620, v621, v622, v623) = (v150, v142, v35, splat(if v59 { u32::MAX } else { 0 }), v439, v440);
				'l33: loop {
					v624 = any(&v618);
					if v624 {
						v627 = clt_r(v619, v147);
						v628 = and_r(v618, v627);
						v629 = any(&v628);
						if v629 {
							'b64: {
								v633 = mul64(cat_w(v619, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v635 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v619.0[r], v628.0[r]); r += 1; } R(_o) };
								if v629 {
									if ((0u32 < v67)) {
										(v638, v639, v640, v641, v642) = (v628, v635, v35, v621, 0u32);
										'l71: loop {
											'b91: {
												v644 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v645 = and_r(v638, v644);
												v646 = orr_r(v640, v645);
												v647 = bic_r(v638, v646);
												v648 = bic_r(v647, v111);
												v649 = any(&v648);
												if v649 {
													'b98: {
														v662 = mul_r(v639, splat(2u32 as u32));
														v664 = mul64(cat_w(v662, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
														v666 = ld_u64((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v648, v662), 8);
														v667 = v21.wrapping_add(8u64);
														v669 = ld_u64((0u64.wrapping_add((v667 as u64))) as *const u8, ix_on(v648, v662), 8);
														v670 = lo::<2, 4>(v666);
														v672 = lo::<2, 4>(shr64(v666, (32u64 as u32) % 64));
														v673 = and_r(v670, splat(65535u32 as u32));
														v674 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v670.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
														if v121 {
															v680 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v673.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
															v684 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(0u32 as u32)), splat(1))), v131);
															v689 = orr_r(v684, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(1u32 as u32)), splat(1))), v132));
															v694 = orr_r(v689, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(2u32 as u32)), splat(1))), v133));
															v699 = orr_r(v694, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v680, splat(3u32 as u32)), splat(1))), v134));
															v703 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v699.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v673, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
															v706 = v703;
															break 'b98;
														} else {
															if v122 {
																v715 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v673.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																v719 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(0u32 as u32)), splat(1))), v131);
																v724 = orr_r(v719, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(1u32 as u32)), splat(1))), v132));
																v729 = orr_r(v724, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(2u32 as u32)), splat(1))), v133));
																v734 = orr_r(v729, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(3u32 as u32)), splat(1))), v134));
																v739 = orr_r(v734, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(4u32 as u32)), splat(1))), v135));
																v744 = orr_r(v739, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(5u32 as u32)), splat(1))), v136));
																v749 = orr_r(v744, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(6u32 as u32)), splat(1))), v137));
																v754 = orr_r(v749, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v715, splat(7u32 as u32)), splat(1))), v138));
																v758 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v754.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v673, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
																v706 = v758;
																break 'b98;
															} else {
																v763 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v673, splat(v69 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v767 = ifca963d18bbb8363(cx, fp.wrapping_add(27136), v648, v763, and_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v670.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)), v118);
																v768 = v767;
																v706 = v768;
																break 'b98;
															}
														}
													}
													'b112: {
														v708 = ceq_r(v674, splat(1u32 as u32));
														v709 = and_r(v648, v708);
														v710 = bic_r(v648, v708);
														v712 = bsl_r(v709, clt_r(v706, v672), v641);
														v713 = any(&v710);
														if v713 {
															v771 = ceq_r(v674, splat(0u32 as u32));
															v772 = and_r(v710, v771);
															v773 = bic_r(v710, v771);
															v775 = bsl_r(v772, ceq_r(v706, v672), v712);
															v776 = any(&v773);
															if v776 {
																v792 = add64(splat64(v22 as u64), mul64(cat_w(mul_r(v672, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v794 = and_r(v706, splat(0xffff));
																v795 = clt_r(v794, splat(512u32 as u32));
																v796 = v795;
																v797 = and_r(v773, v796);
																v802 = lda_u32(add64(v792, mul64(cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v794.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v797);
																v808 = bsl_r(v773, and_r(v795, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v802.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v794, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v775);
																v779 = v808;
																break 'b112;
															} else {
																v779 = v775;
																break 'b112;
															}
														} else {
															v779 = v712;
															break 'b112;
														}
													}
													v780 = v779;
													v781 = bic_r(v648, v780);
													v782 = lo::<2, 4>(v669);
													v787 = bsl_r(v648, bsl_r(v781, (lo::<2, 4>(shr64(v669, (32u64 as u32) % 64))), v782), v639);
													(v677, v678) = (v787, v779);
													break 'b91;
												} else {
													(v677, v678) = (v639, v641);
													break 'b91;
												}
											}
											if v649 {
												v811 = v642.wrapping_add(1u32);
												if v649 {
													if ((v811 < v67)) {
														(v638, v639, v640, v641, v642) = (v648, v677, v646, v678, v811);
														continue 'l71;
													} else {
														(v651, v652) = (v677, v678);
														break 'b64;
													}
												} else {
													(v651, v652) = (v677, v678);
													break 'b64;
												}
											} else {
												(v651, v652) = (v677, v678);
												break 'b64;
											}
										}
									} else {
										(v651, v652) = (v635, v621);
										break 'b64;
									}
								} else {
									(v651, v652) = (v635, v621);
									break 'b64;
								}
							}
							'b85: {
								v653 = bic_r(v628, v111);
								v654 = any(&v653);
								if v654 {
									v820 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v651.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v821 = and_r(v653, v820);
									v822 = f32::from_bits(2143289344u32 as u32);
									v823 = bsl_r(v821, splat(v822.to_bits()), v622);
									v824 = bsl_r(v821, splat(v822.to_bits()), v623);
									v825 = orr_r(v620, v821);
									v826 = bic_r(v653, v825);
									v827 = bic_r(v826, v111);
									v828 = any(&v827);
									if v828 {
										v840 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v651, splat((1i64 as i32) as u32)));
										v842 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v25 as u64))) as *const u32, v619.0[r], v827.0[r]); r += 1; } R(_o) };
										v846 = ld_u64((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v827, v840), 8);
										v849 = ((lo::<2, 4>(v846)));
										v850 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v842.0[r], v849.0[r], v824.0[r]); r += 1; } R(_o) };
										v851 = bsl_r(v827, v850, v824);
										v855 = ((lo::<2, 4>(shr64(v846, (32u64 as u32) % 64))));
										v856 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vfmaq_f32_bits(v842.0[r], v855.0[r], v823.0[r]); r += 1; } R(_o) };
										v857 = bsl_r(v827, v856, v823);
										(v831, v832, v833) = (v825, v857, v851);
										break 'b85;
									} else {
										(v831, v832, v833) = (v825, v823, v824);
										break 'b85;
									}
								} else {
									(v831, v832, v833) = (v620, v622, v623);
									break 'b85;
								}
							}
							v834 = bic_r(v628, v831);
							v835 = bic_r(v834, v111);
							v836 = any(&v835);
							if v836 {
								v860 = add_r(v619, splat(1u32 as u32));
								(v618, v619, v620, v621, v622, v623) = (v835, v860, v831, v652, v832, v833);
								continue 'l33;
							} else {
								(v615, v616) = (v833, v832);
								break 'b34;
							}
						} else {
							(v615, v616) = (v623, v622);
							break 'b34;
						}
					} else {
						(v615, v616) = (v623, v622);
						break 'b34;
					}
				}
			} else {
				(v615, v616) = (v440, v439);
				break 'b34;
			}
		}
		if v113 {
			v863 = mul_r(splat(2u32 as u32), v120);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v615, v863, v112); for r in 0..2 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v868 = add_r(v863, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v616, v868, v112); for r in 0..2 { scatter_u32((0u64.wrapping_add((v27 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifca963d18bbb8363(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u16;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v97: R<2>;
	'b5: {
		v1 = k;
		v11 = 0u16;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = mul_r(a1, a2);
				v20 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
				v22 = and_r(and_r(v19, splat(31)), splat(0xffff));
				v23 = a1;
				v28 = { let (_a, _b) = (v23, and_r(sub_r(splat((32i64 as i32) as u32), v22), splat(0xffff))); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
				v29 = and_r(v28, splat(0xffff));
				v32 = and_r(sub_r(v23, v29), splat(0xffff));
				v35 = ceq_r(v32, splat((0i64 as i32) as u32));
				v36 = and_r(v1, v35);
				v37 = bic_r(v1, v35);
				v38 = any(&v36);
				if v38 {
					v47 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v36);
					v48 = v29;
					v50 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v47.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
					v52 = cge_r(v48, splat(32u32 as u32));
					v53 = bic_r(v36, v52);
					v58 = and_r(and_r(v50, bsl_r(v53, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v48.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
					v61 = v58;
					break 'b6;
				} else {
					v61 = splat(v11 as u32);
					break 'b6;
				}
			}
			v62 = any(&v37);
			if v62 {
				v67 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v37);
				v68 = v29;
				v70 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
				v72 = cge_r(v68, splat(32u32 as u32));
				v73 = bic_r(v37, v72);
				v79 = and_r(and_r(v70, bsl_r(v73, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
				v84 = lda_u32(add64(a0, mul64(cat_w(add_r(v20, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v37);
				v85 = v32;
				v86 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v84.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v88 = cge_r(v85, splat(32u32 as u32));
				v89 = bic_r(v37, v88);
				v97 = bsl_r(v37, and_r(orr_r(v79, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v86, bsl_r(v89, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v85.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), splat(0xffff)), v61);
				v42 = v97;
				break 'b5;
			} else {
				v42 = v61;
				break 'b5;
			}
		} else {
			v40 = i02eee2fe1a3e80ab(cx, fp.wrapping_add(0), v1, v12, a1, a2);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

