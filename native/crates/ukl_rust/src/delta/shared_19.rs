//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_group_emit`, called.
pub(super) unsafe fn i589c2fa1655f8887(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v9: R<2>;
	let mut v17: u32;
	let mut v25: u64;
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
	let mut v111: u32;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v124: u64;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v134: R<4>;
	let mut v137: R<4>;
	let mut v108: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v143: R<2>;
	let mut v154: bool;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v156: R<2>;
	let mut v175: R<2>;
	let mut v166: R<2>;
	let mut v157: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v170: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v191: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v345: u64;
	let mut v346: u32;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v348: bool;
	let mut v209: u32;
	let mut v212: bool;
	let mut v354: bool;
	let mut v547: u64;
	let mut v551: u64;
	let mut v549: u64;
	let mut v216: u64;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v239: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v356: R<2>;
	let mut v226: u64;
	let mut v229: u64;
	let mut v231: i64;
	let mut v233: i64;
	let mut v234: i64;
	let mut v237: u64;
	let mut v365: u64;
	let mut v368: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v357: u32;
	let mut v555: u32;
	let mut v247: u32;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v243: u32;
	let mut v244: u64;
	let mut v249: i64;
	let mut v250: u64;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v561: bool;
	let mut v245: u32;
	let mut v269: u32;
	let mut v303: R<2>;
	let mut v399: R<2>;
	let mut v401: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v563: R<2>;
	let mut v257: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v271: R<2>;
	let mut v306: R<2>;
	let mut v342: R<2>;
	let mut v404: u64;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v564: u32;
	let mut v267: u32;
	let mut v286: u32;
	let mut v308: R<2>;
	let mut v309: u32;
	let mut v310: R<4>;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v593: R<2>;
	let mut v278: u64;
	let mut v311: u64;
	let mut v314: u64;
	let mut v316: i64;
	let mut v318: i64;
	let mut v319: i64;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: i64;
	let mut v328: R<2>;
	let mut v409: u32;
	let mut v412: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: bool;
	let mut v334: u32;
	let mut v417: u64;
	let mut v425: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: u64;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v439: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v447: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v607: i64;
	let mut v609: i64;
	let mut v610: i64;
	let mut v614: R<2>;
	let mut v603: u64;
	let mut v456: R<4>;
	let mut v457: R<4>;
	let mut v469: R<2>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v617: u32;
	let mut v618: u64;
	let mut v621: u32;
	let mut v472: bool;
	let mut v463: R<2>;
	let mut v464: R<4>;
	let mut v619: u32;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v474: R<2>;
	let mut v519: R<2>;
	let mut v625: u64;
	let mut v634: i64;
	let mut v636: i64;
	let mut v637: i64;
	let mut v640: u64;
	let mut v644: u32;
	let mut v486: R<2>;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v477: R<4>;
	let mut v493: R<2>;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v650: u32;
	let mut v651: u64;
	let mut v647: u32;
	let mut v648: R<2>;
	let mut v490: R<4>;
	let mut v496: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<4>;
	let mut v529: R<2>;
	let mut v530: R<4>;
	let mut v532: R<2>;
	let mut v652: u32;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v498: R<2>;
	let mut v535: R<4>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v656: u64;
	let mut v510: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v539: u32;
	let mut v514: R<4>;
	'b4: {
		v9 = k;
		v17 = 0u32;
		v25 = 0u64;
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
			v78 = i1e58a7a20921dce2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v65, a1, v76, v77);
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
							v108 = bsl_r(v92, add_r(v87, splat(a4 as u32)), v87);
							(v86, v87) = (v92, v108);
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
	(v111, v112, v113, v114) = (0u32, splat64(v25 as u64), splat(v17 as u32), splat(v84 as u32));
	'l23: loop {
		'b30: {
			v115 = add_r(splat(v111 as u32), a3);
			v116 = clt_r(v115, splat(256u32 as u32));
			v117 = v116;
			v118 = and_r(v9, v117);
			v119 = bic_r(v9, v117);
			v120 = any(&v118);
			if v120 {
				v124 = a0.wrapping_add(336u64);
				v128 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v118, v115), 4);
				v129 = sx64(v128);
				v130 = shl64(v129, ((1i64 as i64) as u32) % 64);
				v134 = bsl_w(v118, eor_r(v130, sar64(v129, ((63i64 as i64) as u32) % 64)), v112);
				v137 = v134;
				break 'b30;
			} else {
				v137 = v112;
				break 'b30;
			}
		}
		'b34: {
			v138 = bsl_w(v119, splat64(0u64 as u64), v137);
			v139 = fla((cx.fp as u64).wrapping_add(2816), 8);
			if v120 {
				(v151, v152, v153) = (v118, v138, splat(1u32 as u32));
				'l33: loop {
					'b41: {
						v154 = any(&v151);
						if v154 {
							v160 = ge64(v152, splat64(128u64 as u64));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = bsl_r(v161, add_r(v153, splat(1u32 as u32)), v153);
								if v162 {
									v170 = bsl_w(v161, shr64(v152, (7u64 as u32) % 64), v152);
									(v151, v152, v153) = (v161, v170, v166);
									continue 'l33;
								} else {
									v156 = v166;
									break 'b41;
								}
							} else {
								v156 = v153;
								break 'b41;
							}
						} else {
							v156 = v153;
							break 'b41;
						}
					}
					v157 = bsl_r(v118, v156, v113);
					v143 = v157;
					break 'b34;
				}
			} else {
				v143 = v113;
				break 'b34;
			}
		}
		'b42: {
			v144 = bsl_r(v119, splat(0u32 as u32), v143);
			v145 = fla((cx.fp as u64).wrapping_add(3072), 8);
			i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v144, a3, a4, a5);
			v147 = fla((cx.fp as u64).wrapping_add(7680), 8);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v175 = v116;
				break 'b42;
			} else {
				v175 = splat(if v48 { u32::MAX } else { 0 });
				break 'b42;
			}
		}
		'b47: {
			v176 = v175;
			v177 = and_r(v9, v176);
			v178 = any(&v177);
			if v178 {
				v180 = add_r(splat(a2 as u32), v114);
				v181 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v183 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v177, a1, add_r(v180, v181), v138);
				break 'b47;
			} else {
				break 'b47;
			}
		}
		'b52: {
			v186 = fla((cx.fp as u64).wrapping_add(2820), 8);
			v187 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v188 = add_r(v114, v187);
			v189 = any(&v9);
			if v189 {
				v191 = v111.wrapping_add(a4);
				if v189 {
					if ((v191 < 256u32)) {
						(v111, v112, v113, v114) = (v191, v138, v144, v188);
						continue 'l23;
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
		'b127: {
			if ((v37 == 0u32)) {
				'b62: {
					v200 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v201 = (v200 as u32);
					v202 = (v201 as u64);
					if ((v202 >= 128u64)) {
						(v207, v208) = (1u32, v202);
						'l61: loop {
							v209 = v207.wrapping_add(1u32);
							if v189 {
								v216 = v208.wrapping_shr(7u64 as u32);
								if v189 {
									if ((v216 >= 128u64)) {
										(v207, v208) = (v209, v216);
										continue 'l61;
									} else {
										v211 = v209;
										break 'b62;
									}
								} else {
									v211 = v209;
									break 'b62;
								}
							} else {
								v211 = v209;
								break 'b62;
							}
						}
					} else {
						v211 = 1u32;
						break 'b62;
					}
				}
				'b76: {
					v212 = (0u32 < v201);
					if v212 {
						(v224, v225) = (0u32, splat(v211 as u32));
						'l75: loop {
							'b95: {
								v226 = a0.wrapping_add(1360u64);
								v229 = v226.wrapping_add((((v224 as u64)).wrapping_mul(16u64)));
								v231 = (((v229.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v233 = (((v231 as u64)) as i64);
								v234 = v233.wrapping_shl((1i64 as i64) as u32);
								v237 = (((v234 ^ v233.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v189 {
									if ((v237 >= 128u64)) {
										(v243, v244) = (1u32, v237);
										'l99: loop {
											v245 = v243.wrapping_add(1u32);
											if v189 {
												v257 = v244.wrapping_shr(7u64 as u32);
												if v189 {
													if ((v257 >= 128u64)) {
														(v243, v244) = (v245, v257);
														continue 'l99;
													} else {
														v247 = v245;
														break 'b95;
													}
												} else {
													v247 = v245;
													break 'b95;
												}
											} else {
												v247 = v245;
												break 'b95;
											}
										}
									} else {
										v247 = 1u32;
										break 'b95;
									}
								} else {
									v247 = 1u32;
									break 'b95;
								}
							}
							'b112: {
								v249 = (((v229.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v250 = (v249 as u64);
								if v189 {
									if ((v250 >= 128u64)) {
										(v265, v266) = (1u32, v250);
										'l122: loop {
											v267 = v265.wrapping_add(1u32);
											if v189 {
												v278 = v266.wrapping_shr(7u64 as u32);
												if v189 {
													if ((v278 >= 128u64)) {
														(v265, v266) = (v267, v278);
														continue 'l122;
													} else {
														v269 = v267;
														break 'b112;
													}
												} else {
													v269 = v267;
													break 'b112;
												}
											} else {
												v269 = v267;
												break 'b112;
											}
										}
									} else {
										v269 = 1u32;
										break 'b112;
									}
								} else {
									v269 = 1u32;
									break 'b112;
								}
							}
							v271 = add_r(v225, splat(v247.wrapping_add(v269) as u32));
							if v189 {
								v286 = v224.wrapping_add(1u32);
								if v189 {
									if ((v286 < v201)) {
										(v224, v225) = (v286, v271);
										continue 'l75;
									} else {
										v239 = v271;
										break 'b76;
									}
								} else {
									v239 = v271;
									break 'b76;
								}
							} else {
								v239 = v271;
								break 'b76;
							}
						}
					} else {
						v239 = splat(v211 as u32);
						break 'b76;
					}
				}
				'b96: {
					if v48 {
						v294 = ceq_r(a3, splat(0u32 as u32));
						v297 = v294;
						break 'b96;
					} else {
						v297 = splat(if v48 { u32::MAX } else { 0 });
						break 'b96;
					}
				}
				'b115: {
					v298 = v297;
					v299 = and_r(v9, v298);
					v300 = any(&v299);
					if v300 {
						v303 = i3f7f4498723846ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v299, a1, add_r(splat(a2 as u32), v188), v202);
						if v300 {
							if v212 {
								(v308, v309, v310) = (v303, 0u32, splat64(v25 as u64));
								'l140: loop {
									v311 = a0.wrapping_add(1360u64);
									v314 = v311.wrapping_add((((v309 as u64)).wrapping_mul(16u64)));
									v316 = (((v314.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v318 = (((v316 as u64)) as i64);
									v319 = v318.wrapping_shl((1i64 as i64) as u32);
									v323 = bsl_w(v299, splat64(((((v319 ^ v318.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64), v310);
									v324 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v299, a1, v308, v323);
									v326 = (((v314.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v328 = i3f7f4498723846ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v299, a1, v324, ((v326 as u64)));
									if v300 {
										v334 = v309.wrapping_add(1u32);
										if v300 {
											if ((v334 < v201)) {
												(v308, v309, v310) = (v328, v334, v323);
												continue 'l140;
											} else {
												break 'b115;
											}
										} else {
											break 'b115;
										}
									} else {
										break 'b115;
									}
								}
							} else {
								break 'b115;
							}
						} else {
							break 'b115;
						}
					} else {
						break 'b115;
					}
				}
				v306 = add_r(v188, v239);
				v342 = v306;
				break 'b127;
			} else {
				if ((v37 == 2u32)) {
					v345 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v346 = (v345 as u32);
					(v350, v351, v352, v353) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l63: loop {
						'b79: {
							v354 = any(&v350);
							if v354 {
								v360 = clt_r(v351, splat(v346 as u32));
								v361 = and_r(v350, v360);
								v362 = any(&v361);
								if v362 {
									v365 = a0.wrapping_add(18768u64);
									v368 = add64(splat64(v365 as u64), mul64(cat_w(v351, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v370 = ld_u64((0u64.wrapping_add((v365 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v361, v351), 16);
									v371 = ne64(v370, splat64((-1i64 as i64) as u64));
									v372 = v371;
									v373 = and_r(v361, v372);
									v375 = ld_u64(base_on(&v373, 0u64.wrapping_add((v365 as u64)).wrapping_add(8u64)), ix_on(v373, v351), 16);
									v378 = and_r(v371, lt64s(splat64((0i64 as i64) as u64), v375));
									v379 = and_r(v361, v378);
									v380 = bic_r(v361, v378);
									v382 = bsl_r(v380, splat(0u32 as u32), bsl_r(v379, splat(1u32 as u32), v352));
									v384 = bsl_r(v361, add_r(v353, v382), v353);
									if v362 {
										v388 = bsl_r(v361, add_r(v351, splat(a4 as u32)), v351);
										(v350, v351, v352, v353) = (v361, v388, v382, v384);
										continue 'l63;
									} else {
										v356 = v384;
										break 'b79;
									}
								} else {
									v356 = v353;
									break 'b79;
								}
							} else {
								v356 = v353;
								break 'b79;
							}
						}
						'b97: {
							v357 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v356, a3, a4, a5);
							if v48 {
								v391 = ceq_r(a3, splat(0u32 as u32));
								v394 = v391;
								break 'b97;
							} else {
								v394 = splat(if v48 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b116: {
							v395 = v394;
							v396 = and_r(v9, v395);
							v397 = any(&v396);
							if v397 {
								v399 = add_r(splat(a2 as u32), v188);
								v401 = i3f7f4498723846ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v396, a1, v399, ((v357 as u64)));
								break 'b116;
							} else {
								break 'b116;
							}
						}
						'b142: {
							v404 = (v357 as u64);
							if ((v404 >= 128u64)) {
								(v407, v408) = (1u32, v404);
								'l141: loop {
									v409 = v407.wrapping_add(1u32);
									if v189 {
										v417 = v408.wrapping_shr(7u64 as u32);
										if v189 {
											if ((v417 >= 128u64)) {
												(v407, v408) = (v409, v417);
												continue 'l141;
											} else {
												v411 = v409;
												break 'b142;
											}
										} else {
											v411 = v409;
											break 'b142;
										}
									} else {
										v411 = v409;
										break 'b142;
									}
								}
							} else {
								v411 = 1u32;
								break 'b142;
							}
						}
						v412 = add_r(v188, splat(v411 as u32));
						if ((0u32 < v346)) {
							(v425, v426, v427, v428, v429) = (0u32, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), v412);
							'l162: loop {
								'b175: {
									v430 = add_r(splat(v425 as u32), a3);
									v431 = clt_r(v430, splat(v346 as u32));
									v432 = v431;
									v433 = and_r(v9, v432);
									v434 = a0.wrapping_add(18768u64);
									v437 = add64(splat64(v434 as u64), mul64(cat_w(v430, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v438 = add64(v437, splat64(0u64 as u64));
									v439 = ld_u64(base_on(&v433, 0u64.wrapping_add((v434 as u64)).wrapping_add(0u64)), ix_on(v433, v430), 16);
									v441 = and_r(v431, ne64(v439, splat64((-1i64 as i64) as u64)));
									v442 = v441;
									v443 = and_r(v9, v442);
									v444 = add64(v437, splat64(8u64 as u64));
									v445 = ld_u64(base_on(&v443, 0u64.wrapping_add((v434 as u64)).wrapping_add(8u64)), ix_on(v443, v430), 16);
									v447 = and_r(v441, lt64s(splat64((0i64 as i64) as u64), v445));
									v448 = fla((cx.fp as u64).wrapping_add(3328), 8);
									v449 = v447;
									v450 = and_r(v9, v449);
									v451 = bic_r(v9, v449);
									v452 = any(&v450);
									if v452 {
										v456 = ld_u64((0u64.wrapping_add((v434 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v450, v430), 16);
										v457 = v456;
										(v469, v470, v471) = (v450, v457, splat(1u32 as u32));
										'l174: loop {
											'b188: {
												v472 = any(&v469);
												if v472 {
													v480 = ge64(v470, splat64(128u64 as u64));
													v481 = and_r(v469, v480);
													v482 = any(&v481);
													if v482 {
														v486 = bsl_r(v481, add_r(v471, splat(1u32 as u32)), v471);
														if v482 {
															v490 = bsl_w(v481, shr64(v470, (7u64 as u32) % 64), v470);
															(v469, v470, v471) = (v481, v490, v486);
															continue 'l174;
														} else {
															v474 = v486;
															break 'b188;
														}
													} else {
														v474 = v471;
														break 'b188;
													}
												} else {
													v474 = v471;
													break 'b188;
												}
											}
											v475 = bsl_r(v450, v474, v426);
											v476 = ld_u64((0u64.wrapping_add((v434 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v450, v430), 16);
											v477 = v476;
											(v493, v494, v495) = (v450, v477, splat(1u32 as u32));
											'l197: loop {
												'b210: {
													v496 = any(&v493);
													if v496 {
														v504 = ge64(v494, splat64(128u64 as u64));
														v505 = and_r(v493, v504);
														v506 = any(&v505);
														if v506 {
															v510 = bsl_r(v505, add_r(v495, splat(1u32 as u32)), v495);
															if v506 {
																v514 = bsl_w(v505, shr64(v494, (7u64 as u32) % 64), v494);
																(v493, v494, v495) = (v505, v514, v510);
																continue 'l197;
															} else {
																v498 = v510;
																break 'b210;
															}
														} else {
															v498 = v495;
															break 'b210;
														}
													} else {
														v498 = v495;
														break 'b210;
													}
												}
												v499 = bsl_r(v450, v498, v427);
												v501 = bsl_r(v450, add_r(v475, v499), v428);
												(v460, v461, v462) = (v501, v475, v499);
												break 'b175;
											}
										}
									} else {
										(v460, v461, v462) = (v428, v426, v427);
										break 'b175;
									}
								}
								'b189: {
									v463 = bsl_r(v451, splat(0u32 as u32), v460);
									v464 = fla((cx.fp as u64).wrapping_add(3584), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v463, a3, a4, a5);
									cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v519 = v447;
										break 'b189;
									} else {
										v519 = splat(if v48 { u32::MAX } else { 0 });
										break 'b189;
									}
								}
								'b205: {
									v520 = v519;
									v521 = and_r(v9, v520);
									v522 = any(&v521);
									if v522 {
										v524 = add_r(splat(a2 as u32), v429);
										v525 = ld_u32(((cx.fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v526 = add_r(v524, v525);
										v527 = ld_u64((0u64.wrapping_add((v434 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v521, v430), 16);
										v529 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v521, a1, v526, v527);
										v530 = ld_u64((0u64.wrapping_add((v434 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v521, v430), 16);
										v532 = icb40a9030cd3c6f8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v521, a1, v529, v530);
										break 'b205;
									} else {
										break 'b205;
									}
								}
								v535 = fla((cx.fp as u64).wrapping_add(3332), 8);
								v536 = ld_u32(((cx.fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v537 = add_r(v429, v536);
								if v189 {
									v539 = v425.wrapping_add(a4);
									if v189 {
										if ((v539 < v346)) {
											(v425, v426, v427, v428, v429) = (v539, v461, v462, v463, v537);
											continue 'l162;
										} else {
											v342 = v537;
											break 'b127;
										}
									} else {
										v342 = v537;
										break 'b127;
									}
								} else {
									v342 = v537;
									break 'b127;
								}
							}
						} else {
							v342 = v412;
							break 'b127;
						}
					}
				} else {
					'b72: {
						v348 = (v37 == 1u32);
						if v348 {
							v547 = a0.wrapping_add(2384u64);
							v551 = v547;
							break 'b72;
						} else {
							v549 = a0.wrapping_add(51536u64);
							v551 = v549;
							break 'b72;
						}
					}
					'b92: {
						if v348 {
							v555 = 4096u32;
							break 'b92;
						} else {
							v555 = 8192u32;
							break 'b92;
						}
					}
					(v557, v558, v559, v560) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l98: loop {
						'b119: {
							v561 = any(&v557);
							if v561 {
								v567 = clt_r(v558, splat(v555 as u32));
								v568 = and_r(v557, v567);
								v569 = any(&v568);
								if v569 {
									v575 = ld_u32((0u64.wrapping_add((v551 as u64))) as *const u8, ix_on(v568, v558), 4);
									v577 = cne_r(v575, splat(0u32 as u32));
									v578 = and_r(v568, v577);
									v579 = bic_r(v568, v577);
									v581 = bsl_r(v579, splat(0u32 as u32), bsl_r(v578, splat(1u32 as u32), v559));
									v583 = bsl_r(v568, add_r(v560, v581), v560);
									if v569 {
										v587 = bsl_r(v568, add_r(v558, splat(a4 as u32)), v558);
										(v557, v558, v559, v560) = (v568, v587, v581, v583);
										continue 'l98;
									} else {
										v563 = v583;
										break 'b119;
									}
								} else {
									v563 = v560;
									break 'b119;
								}
							} else {
								v563 = v560;
								break 'b119;
							}
						}
						'b143: {
							v564 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v563, a3, a4, a5);
							if v48 {
								v590 = ceq_r(a3, splat(0u32 as u32));
								v593 = v590;
								break 'b143;
							} else {
								v593 = splat(if v48 { u32::MAX } else { 0 });
								break 'b143;
							}
						}
						'b165: {
							v594 = v593;
							v595 = and_r(v9, v594);
							v596 = any(&v595);
							if v596 {
								v598 = add_r(splat(a2 as u32), v188);
								v600 = i3f7f4498723846ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v595, a1, v598, ((v564 as u64)));
								if v348 {
									v607 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v609 = (((v607 as u64)) as i64);
									v610 = v609.wrapping_shl((1i64 as i64) as u32);
									v614 = i3f7f4498723846ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v595, a1, v600, ((((v610 ^ v609.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b165;
								} else {
									break 'b165;
								}
							} else {
								break 'b165;
							}
						}
						'b177: {
							v603 = (v564 as u64);
							if ((v603 >= 128u64)) {
								(v617, v618) = (1u32, v603);
								'l176: loop {
									v619 = v617.wrapping_add(1u32);
									if v189 {
										v625 = v618.wrapping_shr(7u64 as u32);
										if v189 {
											if ((v625 >= 128u64)) {
												(v617, v618) = (v619, v625);
												continue 'l176;
											} else {
												v621 = v619;
												break 'b177;
											}
										} else {
											v621 = v619;
											break 'b177;
										}
									} else {
										v621 = v619;
										break 'b177;
									}
								}
							} else {
								v621 = 1u32;
								break 'b177;
							}
						}
						'b194: {
							if v348 {
								v634 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v636 = (((v634 as u64)) as i64);
								v637 = v636.wrapping_shl((1i64 as i64) as u32);
								v640 = (((v637 ^ v636.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v640 >= 128u64)) {
									(v650, v651) = (1u32, v640);
									'l202: loop {
										v652 = v650.wrapping_add(1u32);
										if v189 {
											v656 = v651.wrapping_shr(7u64 as u32);
											if v189 {
												if ((v656 >= 128u64)) {
													(v650, v651) = (v652, v656);
													continue 'l202;
												} else {
													v644 = v652;
													break 'b194;
												}
											} else {
												v644 = v652;
												break 'b194;
											}
										} else {
											v644 = v652;
											break 'b194;
										}
									}
								} else {
									v644 = 1u32;
									break 'b194;
								}
							} else {
								v644 = 0u32;
								break 'b194;
							}
						}
						v647 = (words2(add_r(v188, splat(v621.wrapping_add(v644) as u32)))[first(&v9) & 7] as u32);
						v648 = i4f8864dedff7ff44(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v551, v555, a1, a2, v647, a3, a4, a5);
						v342 = v648;
						break 'b127;
					}
				}
			}
		}
		return v342;
	}
}

/// `merge_segments`'s chunk of every lane.
pub(super) unsafe fn i58de6291fa54bcd4(cx: Cx) {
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
	id639153bb800d6ac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn i58e4ef9f800a0463(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v3: u32;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v3 = 0u32;
	v6 = (l64(a0)[first(&v0) & 7] as u64);
	v8 = eq64(a0, splat64(v6 as u64));
	v9 = bic_r(v0, v8);
	v10 = any(&v9);
	if v10 {
		v12 = lda_u32(a0, v0);
		(v16, v17, v18, v19) = (v0, v12, splat(v3 as u32), v2);
		'l3: loop {
			v20 = any(&v16);
			if v20 {
				v23 = cne_r(v17, splat(0u32 as u32));
				v24 = and_r(v16, v23);
				v25 = any(&v24);
				if v25 {
					v29 = { let a = l64(a0); let xs = words2(v17); let ys = words2(sub_r(v17, splat(1u32 as u32))); let b = bits(&v24); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v30 = bsl_r(v24, v29, v18);
					v32 = ceq_r(v30, v17);
					v33 = and_r(v24, v32);
					v34 = orr_r(v19, v33);
					v35 = bic_r(v24, v34);
					v36 = bsl_r(v35, v30, v17);
					(v16, v17, v18, v19) = (v35, v36, v30, v34);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		i5567cc9354c38ff7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
		return ;
	}
}

/// `k0_pass_keep_inner`, called.
pub(super) unsafe fn i590fc41800d110fb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v17: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v66: i64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<2>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v141: R<2>;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v230: bool;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v189: u32;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v232: R<2>;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u64;
	let mut v256: u32;
	let mut v259: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: u32;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v224: R<2>;
	let mut v279: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v281: u32;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v301: R<2>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v334: u32;
	let mut v327: u32;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v349: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v361: u32;
	let mut v359: u32;
	let mut v365: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v373: u64;
	let mut v374: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<2>;
	let mut v405: u32;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v433: R<2>;
	let mut v436: R<4>;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<4>;
	let mut v644: u64;
	let mut v645: u64;
	let mut v456: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v500: u32;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v507: u64;
	let mut v508: u64;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v518: u32;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v575: bool;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v526: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v641: u32;
	let mut v596: R<4>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v586: bool;
	let mut v606: R<2>;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v611: u32;
	let mut v612: R<2>;
	let mut v614: R<4>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v629: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 2]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words2(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b19: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						(v164, v165, v166, v167, v168) = (v105, splat(0u32 as u32), splat(v50 as u32), splat64(v66 as u64), splat(v50 as u32));
						'l18: loop {
							v169 = any(&v164);
							if v169 {
								v172 = (((v158.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v173 = (v172 as u32);
								v174 = bsl_r(v164, splat(v173 as u32), v166);
								v175 = v173;
								v177 = clt_r(v165, splat(v175 as u32));
								v178 = and_r(v164, v177);
								v179 = any(&v178);
								if v179 {
									'b32: {
										v183 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v165));
										v186 = ld_u64((0u64.wrapping_add((v158 as u64))) as *const u8, ix_on(v178, v183), 1);
										v187 = bsl_w(v178, v186, v167);
										v189 = (words2((lo::<2, 4>(v187)))[first(&v178) & 7] as u32);
										v190 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v178, 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v193 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v195 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v197 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v199 = (l64(v190)[first(&v178) & 7] as u64);
										v200 = iff99ea645e63c1c8(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v178, v155, v189, 0u32, v199);
										v201 = bsl_r(v178, splat(v200 as u32), v168);
										v202 = v200;
										if ((v202 == 4294967295u32)) {
											break 'b32;
										} else {
											if v179 {
												(((v155.wrapping_add(((v202 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v214 = v155.wrapping_add(((v202.wrapping_add(8u32) as u64)));
												v215 = v155.wrapping_add(376u64);
												v216 = (((v215 as u64)) as *const u64).read_unaligned();
												(((v214 as u64)) as *mut u32).write_unaligned(((v216 as u32)));
												(((v215 as u64)) as *mut u64).write_unaligned(((v202 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v179 {
										v224 = bsl_r(v178, add_r(v165, splat(1u32 as u32)), v165);
										(v164, v165, v166, v167, v168) = (v178, v224, v174, v187, v201);
										continue 'l18;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						}
					} else {
						break 'b19;
					}
				}
				(v227, v228, v229) = (v17, 0u32, v52);
				'l22: loop {
					'b31: {
						v230 = any(&v227);
						if v230 {
							v237 = splat(if ((v228 < 8u32)) { u32::MAX } else { 0 });
							v238 = and_r(v227, v237);
							v239 = any(&v238);
							if v239 {
								v246 = (((v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v228)) as u64))) as u64)) as *const u32).read_unaligned();
								v248 = splat(if ((v246 == 4294967295u32)) { u32::MAX } else { 0 });
								v249 = and_r(v238, v248);
								v250 = orr_r(v229, v249);
								v251 = bic_r(v238, v250);
								v252 = any(&v251);
								if v252 {
									v256 = if any(&v251) { v228.wrapping_add(1u32) } else { v228 };
									(v227, v228, v229) = (v251, v256, v250);
									continue 'l22;
								} else {
									v232 = v250;
									break 'b31;
								}
							} else {
								v232 = v229;
								break 'b31;
							}
						} else {
							v232 = v229;
							break 'b31;
						}
					}
					v233 = bic_r(v17, v232);
					v234 = any(&v233);
					if v234 {
						v259 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v76 as u64) as *const u8, (v259 as u64) as *mut u8, 176);
						v261 = (((v93 as u64)) as *const u64).read_unaligned();
						v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v233, v259, ((v261 as u32)));
						v265 = (((v263.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v266 = (v265 as u32);
						v271 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v266)) as u64))) as u64)) as *const u32).read_unaligned();
						(v274, v275, v276, v277, v278) = (v233, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
						'l41: loop {
							'b46: {
								v279 = any(&v274);
								if v279 {
									v286 = splat(if ((v275 < v266)) { u32::MAX } else { 0 });
									v287 = and_r(v274, v286);
									v288 = any(&v287);
									if v288 {
										'b51: {
											v291 = add_r(splat(v275 as u32), a30);
											v292 = clt_r(v291, splat(v266 as u32));
											v293 = v292;
											v294 = and_r(v287, v293);
											v295 = any(&v294);
											if v295 {
												v301 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v291), splat(0u32 as u32))));
												v304 = ld_u64((0u64.wrapping_add((v263 as u64))) as *const u8, ix_on(v294, v301), 1);
												v306 = bsl_w(v294, v304, v276);
												v308 = i9f17e24a206568ad(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v294, v155, (lo::<2, 4>(v306)));
												v310 = bsl_r(v294, ceq_r(v308, splat(4294967295u32 as u32)), v292);
												(v313, v314) = (v310, v306);
												break 'b51;
											} else {
												(v313, v314) = (v292, v276);
												break 'b51;
											}
										}
										v315 = v313;
										v316 = and_r(v287, v315);
										v317 = bic_r(v287, v315);
										v319 = bsl_r(v317, splat(0u32 as u32), bsl_r(v316, splat(1u32 as u32), v277));
										v320 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v287, v319, a30, a31, a27);
										v322 = if any(&v287) { v278.wrapping_add(v320) } else { v278 };
										v323 = bic_r(v287, v232);
										v324 = any(&v323);
										if v324 {
											v327 = if any(&v323) { v275.wrapping_add(a31) } else { v275 };
											(v274, v275, v276, v277, v278) = (v323, v327, v314, v319, v322);
											continue 'l41;
										} else {
											v281 = v322;
											break 'b46;
										}
									} else {
										v281 = v278;
										break 'b46;
									}
								} else {
									v281 = v278;
									break 'b46;
								}
							}
							'b52: {
								v282 = and_r(v233, v104);
								v283 = any(&v282);
								if v283 {
									(((v118 as u64)) as *mut u32).write_unaligned(v281);
									break 'b52;
								} else {
									break 'b52;
								}
							}
							'b57: {
								v334 = (((v118 as u64)) as *const u32).read_unaligned();
								if v283 {
									v337 = i172eeef90af05400(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v282, v155, v334);
									v338 = bsl_r(v282, splat(v337 as u32), splat(0u32 as u32));
									v341 = v338;
									break 'b57;
								} else {
									v341 = splat(0u32 as u32);
									break 'b57;
								}
							}
							'b60: {
								if v283 {
									(((v118 as u64)) as *mut u32).write_unaligned((words2(v341)[last(&v282)] as u32));
									break 'b60;
								} else {
									break 'b60;
								}
							}
							'b63: {
								v347 = (((v118 as u64)) as *const u32).read_unaligned();
								v349 = i05663a14b073f05b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, v155, v334);
								v351 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
								v352 = (v351 as u32);
								if ((v352 == 0u32)) {
									v361 = 0u32;
									break 'b63;
								} else {
									v359 = (((v155.wrapping_add(((v352.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
									v361 = v359;
									break 'b63;
								}
							}
							'b66: {
								if ((v349 != v361)) {
									v365 = 32u32.wrapping_add(4u32.wrapping_mul(v349));
									v368 = v365;
									break 'b66;
								} else {
									v368 = 0u32;
									break 'b66;
								}
							}
							'b69: {
								v369 = v155.wrapping_add(352u64);
								v370 = (((v369 as u64)) as *const u64).read_unaligned();
								v371 = 384u64.wrapping_add(v370);
								v373 = v371.wrapping_add(((v368 as u64)));
								v374 = v334.wrapping_sub(v347);
								v378 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, v101, 12u32, splat64(v373.wrapping_add((((v374 as u64)).wrapping_mul(64u64))) as u64));
								v379 = v378;
								v380 = bic_r(v233, v379);
								v382 = ifeadf9330d32d62f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, bsl_r(v380, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
								if v283 {
									(((v118 as u64)) as *mut u32).write_unaligned(v382);
									break 'b69;
								} else {
									break 'b69;
								}
							}
							v388 = (((v118 as u64)) as *const u32).read_unaligned();
							if ((v388 == 0u32)) {
								return ;
							} else {
								if v234 {
									'b76: {
										if ((v368 != 0u32)) {
											i4ca11fedebfd1382(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, v155, v349, a30, a31);
											break 'b76;
										} else {
											break 'b76;
										}
									}
									v400 = (((v369 as u64)) as *const u64).read_unaligned();
									v402 = 384u32.wrapping_add(((v400 as u32)));
									(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v233, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
									'l77: loop {
										'b82: {
											v414 = any(&v404);
											if v414 {
												v418 = splat(if ((v405 < v266)) { u32::MAX } else { 0 });
												v419 = and_r(v404, v418);
												v420 = any(&v419);
												if v420 {
													'b87: {
														v423 = add_r(splat(v405 as u32), a30);
														v424 = clt_r(v423, splat(v266 as u32));
														v425 = v424;
														v426 = and_r(v419, v425);
														v427 = any(&v426);
														if v427 {
															v433 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v423), splat(0u32 as u32))));
															v436 = ld_u64((0u64.wrapping_add((v263 as u64))) as *const u8, ix_on(v426, v433), 1);
															v438 = bsl_w(v426, v436, v406);
															v440 = bsl_r(v426, (lo::<2, 4>(v438)), splat(0u32 as u32));
															v441 = i9f17e24a206568ad(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v426, v155, v440);
															v442 = bsl_r(v426, v441, splat(4294967295u32 as u32));
															v444 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v423));
															v447 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v426, v444), 1);
															v448 = bsl_r(v426, v447, splat(0u32 as u32));
															(v451, v452, v453, v454) = (v442, v448, v440, v438);
															break 'b87;
														} else {
															(v451, v452, v453, v454) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v406);
															break 'b87;
														}
													}
													'b93: {
														v456 = and_r(v424, ceq_r(v451, splat(4294967295u32 as u32)));
														v457 = fla((cx.fp as u64).wrapping_add(26624), 8);
														v458 = v456;
														v459 = and_r(v419, v458);
														v460 = bic_r(v419, v458);
														v462 = bsl_r(v460, splat(0u32 as u32), bsl_r(v459, splat(1u32 as u32), v407));
														v463 = fla((cx.fp as u64).wrapping_add(26880), 8);
														i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v462, a30, a31, a27);
														v465 = fla((cx.fp as u64).wrapping_add(32768), 8);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v419, 8);
														v468 = fla((cx.fp as u64).wrapping_add(27136), 8);
														v469 = fla((cx.fp as u64).wrapping_add(27392), 8);
														i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v452, a30, a31, a27);
														cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v419, 8);
														v474 = clt_r(v408, splat(v347 as u32));
														v475 = and_r(v419, v474);
														v476 = bic_r(v419, v474);
														v477 = sub_r(splat(v347 as u32), v408);
														v478 = fla((cx.fp as u64).wrapping_add(26628), 8);
														v479 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v481 = clt_r(v477, v479);
														v482 = and_r(v475, v481);
														v483 = bic_r(v475, v481);
														v484 = bsl_r(v482, v477, v409);
														v485 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v486 = bsl_r(v483, v485, v484);
														v488 = bsl_r(v476, splat(0u32 as u32), bsl_r(v475, v486, v410));
														v489 = and_r(v419, v104);
														v490 = any(&v489);
														if v490 {
															(v496, v497) = (v489, splat(0u32 as u32));
															'l92: loop {
																v498 = any(&v496);
																if v498 {
																	v500 = (words2(v488)[first(&v496) & 7] as u32);
																	v502 = clt_r(v497, splat(v500 as u32));
																	v503 = and_r(v496, v502);
																	v504 = any(&v503);
																	if v504 {
																		v507 = v155.wrapping_add(376u64);
																		v508 = (((v507 as u64)) as *const u64).read_unaligned();
																		v509 = (v508 as u32);
																		v510 = add_r(splat(1u32 as u32), v497);
																		{ let i = words2(v510); stj_u32(v503, splat(v509 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		v518 = (((v155.wrapping_add(((v509.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		(((v507 as u64)) as *mut u64).write_unaligned(((v518 as u64)));
																		v521 = bic_r(v503, v232);
																		v522 = any(&v521);
																		if v522 {
																			v526 = bsl_r(v521, add_r(v497, splat(1u32 as u32)), v497);
																			(v496, v497) = (v521, v526);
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
													'b101: {
														if v427 {
															v529 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v530 = add_r(v408, v529);
															v532 = cne_r(v451, splat(4294967295u32 as u32));
															v533 = and_r(v426, v532);
															v534 = bic_r(v426, v532);
															v535 = bsl_r(v533, v451, v411);
															v537 = clt_r(v530, splat(v347 as u32));
															v538 = and_r(v534, v537);
															v539 = bic_r(v534, v537);
															v540 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v541 = add_r(splat(1u32 as u32), v540);
															v545 = ld_u32(base_on(&v538, 0u64.wrapping_add((a28 as u64))), ix_on(v538, v541), 4);
															v546 = bsl_r(v538, v545, v412);
															v550 = bsl_r(v539, add_r(splat(v402 as u32), mul_r(sub_r(v530, splat(v347 as u32)), splat(64u32 as u32))), v546);
															v551 = bsl_r(v534, v550, v535);
															v552 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v553 = add_r(v413, v552);
															v554 = add_r(v551, splat(4u32 as u32));
															{ let i = words2(v554); stj_u32(v426, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v573, v574) = (v426, splat(0u32 as u32));
															'l100: loop {
																'b110: {
																	v575 = any(&v573);
																	if v575 {
																		v589 = clt_r(v574, splat(4u32 as u32));
																		v590 = and_r(v573, v589);
																		v591 = any(&v590);
																		if v591 {
																			v596 = add64(add64(splat64(v155 as u64), cat_w(v551, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																			sta_u16(add64(v596, cat_w(mul_r(splat(2u32 as u32), v574), R([vdupq_n_u32(0); 2]))), v590, splat(0u16 as u32));
																			v601 = bic_r(v590, v232);
																			v602 = any(&v601);
																			if v602 {
																				v606 = bsl_r(v601, add_r(v574, splat(1u32 as u32)), v574);
																				(v573, v574) = (v601, v606);
																				continue 'l100;
																			} else {
																				break 'b110;
																			}
																		} else {
																			break 'b110;
																		}
																	} else {
																		break 'b110;
																	}
																}
																'b116: {
																	v577 = bic_r(v426, v232);
																	v578 = add_r(v551, splat(24u32 as u32));
																	{ let i = words2(v578); stj_u32(v577, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v582 = add_r(v551, splat(28u32 as u32));
																	{ let i = words2(v582); stj_u32(v577, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v586 = any(&v577);
																	if v586 {
																		v609 = 0u32;
																		'l115: loop {
																			v610 = add_r(v551, splat(32u32 as u32));
																			v611 = 4u32.wrapping_mul(v609);
																			v612 = add_r(v610, splat(v611 as u32));
																			v614 = add64(splat64(v155 as u64), cat_w(v612, R([vdupq_n_u32(0); 2])));
																			v616 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v577, v147, v266, v271, add_r(v553, v452), v609);
																			v617 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v577, v147, v266, v271, v553, v609);
																			{ let i = words2(v612); stj_u32(v577, sub_r(v616, v617), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			if v586 {
																				v629 = v609.wrapping_add(1u32);
																				if v586 {
																					if ((v629 < 8u32)) {
																						v609 = v629;
																						continue 'l115;
																					} else {
																						break 'b116;
																					}
																				} else {
																					break 'b116;
																				}
																			} else {
																				break 'b116;
																			}
																		}
																	} else {
																		break 'b116;
																	}
																}
																{ let i = words2(v551); stj_u32(v577, v453, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v624 = and_r(v577, v458);
																v625 = any(&v624);
																if v625 {
																	ieb58935cf0f1ad77(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v624, v155, v551);
																	(v560, v561) = (v551, v550);
																	break 'b101;
																} else {
																	(v560, v561) = (v551, v550);
																	break 'b101;
																}
															}
														} else {
															(v560, v561) = (v411, v412);
															break 'b101;
														}
													}
													v562 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v564 = bsl_r(v419, add_r(v408, v562), v408);
													v565 = fla((cx.fp as u64).wrapping_add(27140), 8);
													v566 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
													v568 = bsl_r(v419, add_r(v413, v566), v413);
													v570 = bic_r(v419, v232);
													v571 = any(&v570);
													if v571 {
														v641 = if any(&v570) { v405.wrapping_add(a31) } else { v405 };
														(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v570, v641, v454, v462, v564, v486, v488, v560, v561, v568);
														continue 'l77;
													} else {
														break 'b82;
													}
												} else {
													break 'b82;
												}
											} else {
												break 'b82;
											}
										}
										if v283 {
											v644 = v155.wrapping_add(368u64);
											v645 = (((v644 as u64)) as *const u64).read_unaligned();
											(((v644 as u64)) as *mut u64).write_unaligned(v645.wrapping_add(((v334 as u64))));
											if ((v334 > v347)) {
												(((v369 as u64)) as *mut u64).write_unaligned(((v402.wrapping_add(v374.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
							}
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `order_passes`'s chunk of every lane.
pub(super) unsafe fn i5986e87d8d570d52(cx: Cx) {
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
	iff645bdd86f9cc60(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_header_items`'s chunk of every lane.
pub(super) unsafe fn i59a7dc81638f3d4c(cx: Cx) {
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
	i2ec8dbe245e020e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_doc`, called.
pub(super) unsafe fn i59bd42bd6e897cf9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = (cx.fp as u64).wrapping_add(19200);
	(((v57 as u64)) as *mut u64).write_unaligned(v22.wrapping_add(((v28 as u64))));
	v61 = (cx.fp as u64).wrapping_add(19208);
	(((v61 as u64)) as *mut u64).write_unaligned(v36.wrapping_add(((v42 as u64))));
	v65 = (cx.fp as u64).wrapping_add(19216);
	(((v65 as u64)) as *mut u64).write_unaligned(v56);
	v67 = (cx.fp as u64).wrapping_add(19224);
	(((v67 as u64)) as *mut u64).write_unaligned(a2);
	v69 = (((v61 as u64)) as *const u64).read_unaligned();
	ib18ae2316e1de6f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, v57.wrapping_add(32u64));
	v72 = (cx.fp as u64).wrapping_add(24576);
	core::ptr::copy((v57 as u64) as *const u8, (v72 as u64) as *mut u8, 168);
	v74 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v72 as u64) as *const u8, (v74 as u64) as *mut u8, 168);
	v76 = (cx.fp as u64).wrapping_add(11776);
	core::ptr::copy((v74 as u64) as *const u8, (v76 as u64) as *mut u8, 168);
	return ;
}

/// `own_get`, called.
pub(super) unsafe fn i5a2f78671b279de5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v15);
			v29 = i5a9de4303967e93e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i1a9268f4e04885d5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v16, v35, add_r(v37, splat(40u32 as u32)), a1, splat(a2 as u32));
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `merge_encruns_inner`, called.
pub(super) unsafe fn i5a6c370873bc4e6b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i1862f181968fd6ff(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i41e13724f9ecd78b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			iceb8ef0dd936344e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn i5a8bf2561054b4ce(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v39: bool;
	let mut v41: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			'b6: {
				v16 = ibfff05cf104e1626(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
				v18 = lo::<2, 4>(v16);
				v19 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, splat(a2 as u32), v18);
				v20 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v21 = (l64(a1)[first(&v1) & 7] as u64);
				v23 = eq64(a1, splat64(v21 as u64));
				v24 = bic_r(v1, v23);
				v25 = any(&v24);
				if v25 {
					i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
					v30 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				} else {
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v21, v19);
					v34 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				}
			}
			v37 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, splat(a5 as u32));
			i4d63b5aaf4d4a78b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v37, 1u64);
			v39 = any(&v1);
			if v39 {
				v41 = v14.wrapping_add(1u32);
				if v39 {
					if ((v41 < a7)) {
						v14 = v41;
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

/// `wave_head_clear_items_inner`, called.
pub(super) unsafe fn i5a949dab763adc29(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i2ce0278233f26fd5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_get`, called.
pub(super) unsafe fn i5a9de4303967e93e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v13, v16, a1, splat(a2 as u32));
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((cx.fp as u64).wrapping_add(7680), 80);
				v26 = fla((cx.fp as u64).wrapping_add(7168), 4);
				v27 = fla((cx.fp as u64).wrapping_add(7424), 1);
				v28 = fla((cx.fp as u64).wrapping_add(10240), 80);
				i8444ede387070f5c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v22, a0, a1, v26, v27);
				v30 = fla((cx.fp as u64).wrapping_add(29184), 80);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29184), &v22, 80);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v22, 80);
				v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(192u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
					v45 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v43, v44);
					v46 = fla((cx.fp as u64).wrapping_add(19712), 80);
					i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, a0, v45);
					v48 = fla((cx.fp as u64).wrapping_add(31744), 80);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v35, 80);
					v50 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v35, v46, v44, splat(a2 as u32));
					v53 = v50;
					break 'b9;
				} else {
					v53 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v54 = any(&v36);
				if v54 {
					v56 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
					v57 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v25, v56, splat(a2 as u32));
					v58 = bsl_w(v36, v57, v53);
					v61 = v58;
					break 'b12;
				} else {
					v61 = v53;
					break 'b12;
				}
			}
			v62 = bsl_w(v22, v61, v21);
			v40 = v62;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `ord_place_pass`, called.
pub(super) unsafe fn i5aad28b23251bfdc(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = ifc761f2ba14ad846(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	{ let i = words2(v31); stj_u32(v0, v38, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_source_scan_items`'s chunk of every lane.
pub(super) unsafe fn i5ab0d891f46c7e60(cx: Cx) {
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
	ieff61112472b3620(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ukl_tg_reduce64`, called.
pub(super) unsafe fn i5abf63f09df6c00e(cx: Cx, k: R<2>, a0: u32, a1: R<4>, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v37: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: u32;
	let mut v75: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v83: R<2>;
	let mut v86: R<4>;
	let mut v94: u32;
	let mut v96: u64;
	let mut v98: u32;
	let mut v100: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v120: u64;
	let mut v105: u32;
	let mut v110: u32;
	let mut v112: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v125: u64;
	let mut v132: u64;
	let mut v127: i64;
	let mut v129: bool;
	let mut v140: u32;
	v3 = k;
	v12 = 0u64;
	v15 = and_r(a2, splat(7));
	v16 = R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-3))));
	v17 = a3.checked_div(8u32).unwrap_or(0);
	(v19, v20, v21, v22) = (a1, 1u32, splat64(v12 as u64), splat64(v12 as u64));
	'l1: loop {
		'b4: {
			v23 = lo::<2, 4>(v19);
			v24 = (v20 & 7u32);
			v25 = { let v = words2(v23); let l = words2(splat(v24 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
			v28 = { let v = words2((lo::<2, 4>(shr64(v19, (32u64 as u32) % 64)))); let l = words2(splat(v24 as u32)); let b = bits(&v3); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
			v30 = shl64(cat_w(v28, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v32 = orr_r(v30, cat_w(v25, R([vdupq_n_u32(0); 2])));
			v33 = (a0 == 0u32);
			if v33 {
				v37 = add64(v19, v32);
				(v44, v45, v46) = (v37, v21, v22);
				break 'b4;
			} else {
				v39 = v19;
				v41 = lt64s(v39, v32);
				if ((a0 == 1u32)) {
					v49 = v41;
					v50 = and_r(v3, v49);
					v51 = bic_r(v3, v49);
					v53 = bsl_w(v51, v32, bsl_w(v50, v19, v21));
					(v44, v45, v46) = (v53, v53, v22);
					break 'b4;
				} else {
					v55 = v41;
					v56 = and_r(v3, v55);
					v57 = bic_r(v3, v55);
					v59 = bsl_w(v57, v19, bsl_w(v56, v32, v22));
					(v44, v45, v46) = (v59, v21, v59);
					break 'b4;
				}
			}
		}
		'b11: {
			v47 = any(&v3);
			if v47 {
				v61 = v20.wrapping_shl(1u32 as u32);
				if v47 {
					if ((v61 < 8u32)) {
						(v19, v20, v21, v22) = (v44, v61, v45, v46);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v17 <= 1u32)) {
				v75 = v44;
				break 'b16;
			} else {
				'b19: {
					v71 = ceq_r(v15, splat(0u32 as u32));
					v72 = and_r(v3, v71);
					v73 = any(&v72);
					if v73 {
						v77 = mul_r(splat(2u32 as u32), v16);
						v80 = add64(splat64(a4 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						{ let i = words2(v77); stj_u32(v72, (lo::<2, 4>(v44)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v83 = add_r(v77, splat(1u32 as u32));
						v86 = add64(splat64(a4 as u64), mul64(cat_w(v83, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						{ let i = words2(v83); stj_u32(v72, (lo::<2, 4>(shr64(v44, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v94 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v96 = ((v94 as u64)).wrapping_shl(32u64 as u32);
					v98 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v100 = (v96 | ((v98 as u64)));
					if ((1u32 < v17)) {
						(v103, v104) = (v100, 1u32);
						'l22: loop {
							'b26: {
								v105 = 2u32.wrapping_mul(v104);
								v110 = (((a4.wrapping_add((((v105.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v112 = ((v110 as u64)).wrapping_shl(32u64 as u32);
								v116 = (((a4.wrapping_add((((v105 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v118 = (v112 | ((v116 as u64)));
								if v33 {
									v125 = v103.wrapping_add(v118);
									v132 = v125;
									break 'b26;
								} else {
									v127 = (v103 as i64);
									v129 = (v127 < ((v118 as i64)));
									if ((a0 == 1u32)) {
										if v129 {
											v132 = v103;
											break 'b26;
										} else {
											v132 = v118;
											break 'b26;
										}
									} else {
										if v129 {
											v132 = v118;
											break 'b26;
										} else {
											v132 = v103;
											break 'b26;
										}
									}
								}
							}
							if v47 {
								v140 = v104.wrapping_add(1u32);
								if v47 {
									if ((v140 < v17)) {
										(v103, v104) = (v132, v140);
										continue 'l22;
									} else {
										v120 = v132;
										break 'b23;
									}
								} else {
									v120 = v132;
									break 'b23;
								}
							} else {
								v120 = v132;
								break 'b23;
							}
						}
					} else {
						v120 = v100;
						break 'b23;
					}
				}
				v75 = splat64(v120 as u64);
				break 'b16;
			}
		}
		return v75;
	}
}

/// `docs_of_docs_of_items`'s chunk of every lane.
pub(super) unsafe fn i5acadbd80328d736(cx: Cx) {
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
	i76c749d49fcd191a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_claimant`, called.
pub(super) unsafe fn i5b03fe5d7e713bc8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: u32, a10: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = add64(a6, splat64(324u64 as u64));
		v22 = lda_u32(v21, v1);
		v29 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a8), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i2c02b17d496ab9ca(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a1, a4, a6, a8, a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = lda_u32(v21, v44);
			v54 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v47, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v44);
			v55 = i207960e22f088395(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, v54, splat(a9 as u32));
			v56 = ia236eec2c7e26608(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, a4, a6, a8, a9, a10);
			v57 = i889793c1ae863899(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v67 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v60);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `refs_header_items_inner`, called.
pub(super) unsafe fn i5b10e42719940661(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

