//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_group_emit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e31668b75b399fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v9: R<1>;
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
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v124: u64;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v108: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v143: R<1>;
	let mut v154: bool;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v156: R<1>;
	let mut v175: R<1>;
	let mut v166: R<1>;
	let mut v157: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v170: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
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
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v348: bool;
	let mut v209: u32;
	let mut v212: bool;
	let mut v354: bool;
	let mut v547: u64;
	let mut v551: u64;
	let mut v549: u64;
	let mut v216: u64;
	let mut v224: u32;
	let mut v225: R<1>;
	let mut v239: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v356: R<1>;
	let mut v226: u64;
	let mut v229: u64;
	let mut v231: i64;
	let mut v233: i64;
	let mut v234: i64;
	let mut v237: u64;
	let mut v365: u64;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v375: R<2>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v357: u32;
	let mut v555: u32;
	let mut v247: u32;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v243: u32;
	let mut v244: u64;
	let mut v249: i64;
	let mut v250: u64;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v561: bool;
	let mut v245: u32;
	let mut v269: u32;
	let mut v303: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v563: R<1>;
	let mut v257: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v271: R<1>;
	let mut v306: R<1>;
	let mut v342: R<1>;
	let mut v404: u64;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v564: u32;
	let mut v267: u32;
	let mut v286: u32;
	let mut v308: R<1>;
	let mut v309: u32;
	let mut v310: R<2>;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v593: R<1>;
	let mut v278: u64;
	let mut v311: u64;
	let mut v314: u64;
	let mut v316: i64;
	let mut v318: i64;
	let mut v319: i64;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: i64;
	let mut v328: R<1>;
	let mut v409: u32;
	let mut v412: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v334: u32;
	let mut v417: u64;
	let mut v425: u32;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: u64;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v607: i64;
	let mut v609: i64;
	let mut v610: i64;
	let mut v614: R<1>;
	let mut v603: u64;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v469: R<1>;
	let mut v470: R<2>;
	let mut v471: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v617: u32;
	let mut v618: u64;
	let mut v621: u32;
	let mut v472: bool;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v619: u32;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v474: R<1>;
	let mut v519: R<1>;
	let mut v625: u64;
	let mut v634: i64;
	let mut v636: i64;
	let mut v637: i64;
	let mut v640: u64;
	let mut v644: u32;
	let mut v486: R<1>;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v493: R<1>;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v650: u32;
	let mut v651: u64;
	let mut v647: u32;
	let mut v648: R<1>;
	let mut v490: R<2>;
	let mut v496: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v529: R<1>;
	let mut v530: R<2>;
	let mut v532: R<1>;
	let mut v652: u32;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v498: R<1>;
	let mut v535: R<2>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v656: u64;
	let mut v510: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v539: u32;
	let mut v514: R<2>;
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
			v78 = i1e907207c98d5119(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v65, a1, v76, v77);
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
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 1])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words1(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v144, a3, a4, a5);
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
				v183 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v177, a1, add_r(v180, v181), v138);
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
						v303 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v299, a1, add_r(splat(a2 as u32), v188), v202);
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
									v324 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v299, a1, v308, v323);
									v326 = (((v314.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v328 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v299, a1, v324, ((v326 as u64)));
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
									v368 = add64(splat64(v365 as u64), mul64(cat_w(v351, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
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
							v357 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v356, a3, a4, a5);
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
								v401 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v396, a1, v399, ((v357 as u64)));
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
									v437 = add64(splat64(v434 as u64), mul64(cat_w(v430, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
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
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v463, a3, a4, a5);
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
										v529 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v521, a1, v526, v527);
										v530 = ld_u64((0u64.wrapping_add((v434 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v521, v430), 16);
										v532 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v521, a1, v529, v530);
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
							v564 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v563, a3, a4, a5);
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
								v600 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v595, a1, v598, ((v564 as u64)));
								if v348 {
									v607 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v609 = (((v607 as u64)) as i64);
									v610 = v609.wrapping_shl((1i64 as i64) as u32);
									v614 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v595, a1, v600, ((((v610 ^ v609.wrapping_shr((63i64 as i64) as u32))) as u64)));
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
						v647 = (words1(add_r(v188, splat(v621.wrapping_add(v644) as u32)))[first(&v9) & 7] as u32);
						v648 = ib5bb4cd7d2e072d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v551, v555, a1, a2, v647, a3, a4, a5);
						v342 = v648;
						break 'b127;
					}
				}
			}
		}
		return v342;
	}
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7c320e8af11187(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v48: R<2>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = idc47c89245ae1cbc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = ie02b4facf359568c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i6d588046934a5d80(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e9136dae95a1354(cx: Cx) {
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
	ie2a4140c23dec617(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ecdee2ab75c3aa1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i849f7b65eed44a40(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ef9c1740cb09c15(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i091d945ca3701af2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f3a9d103ccd46a7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v13: R<1>;
	let mut v46: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v126: R<1>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v139: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v232: u64;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v140: R<1>;
	let mut v257: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v746: u64;
	let mut v747: u32;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v321: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v358: R<1>;
	let mut v375: R<1>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v395: R<1>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v487: bool;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v411: R<1>;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v489: R<1>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v504: R<1>;
	let mut v490: R<1>;
	let mut v563: bool;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: u32;
	let mut v551: R<2>;
	let mut v553: R<1>;
	let mut v554: u32;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v565: R<1>;
	let mut v676: u32;
	let mut v677: u32;
	let mut v678: u32;
	let mut v679: u32;
	let mut v680: R<1>;
	let mut v681: u32;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v566: u64;
	let mut v569: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v594: R<2>;
	let mut v595: R<1>;
	let mut v600: u64;
	let mut v603: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v652: bool;
	let mut v696: R<2>;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v725: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v660: u64;
	let mut v662: R<1>;
	let mut v664: R<2>;
	let mut v665: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v742: R<2>;
	let mut v743: R<1>;
	let mut v673: R<1>;
	v13 = k;
	v46 = 0u32;
	v68 = 0u64;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(8704);
	v75 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, a29);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = a29.wrapping_sub(v84);
			v102 = ceq_r(a30, splat(0u32 as u32));
			v103 = and_r(v13, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v106 = a27.wrapping_add(0u64);
					v111 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v112 = (v100 >= v111);
					if v112 {
						v126 = splat(if v112 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v123 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 != 0u32);
							if v124 {
								v139 = splat(if v124 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v135 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v137 = bsl_r(v103, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
								v139 = v137;
								break 'b13;
							}
						}
						v140 = bsl_r(v103, v139, splat(if v112 { u32::MAX } else { 0 }));
						v126 = v140;
						break 'b8;
					}
				}
				v127 = v126;
				v128 = bic_r(v103, v127);
				v130 = (words1(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)))[first(&v103) & 7] as u32);
				(((v106 as u64)) as *mut u32).write_unaligned(v130);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v118 = (v117 != 0u32);
		if v118 {
			return ;
		} else {
			v143 = fla((cx.fp as u64).wrapping_add(20992), 168);
			v144 = fla((cx.fp as u64).wrapping_add(26368), 168);
			ibe7f38fe86c92602(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v88, v91);
			v146 = fla((cx.fp as u64).wrapping_add(58880), 168);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(58880), &v13, 168);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26368), &v13, 168);
			v149 = (cx.fp as u64).wrapping_add(31744);
			v151 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v151);
			v153 = (cx.fp as u64).wrapping_add(46336);
			core::ptr::write_bytes((v153 as u64) as *mut u8, 0, 16);
			(((v153 as u64)) as *mut u64).write_unaligned(v152);
			v156 = (cx.fp as u64).wrapping_add(46344);
			v158 = (((v152.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v156 as u64)) as *mut u32).write_unaligned(v158);
			v160 = (cx.fp as u64).wrapping_add(47104);
			core::ptr::copy((v153 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
			v162 = (cx.fp as u64).wrapping_add(32256);
			core::ptr::copy((v160 as u64) as *const u8, (v162 as u64) as *mut u8, 16);
			core::ptr::copy((v162 as u64) as *const u8, (v149 as u64) as *mut u8, 16);
			v166 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v166);
			v169 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v170 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v169);
			v171 = fla((cx.fp as u64).wrapping_add(21016), 168);
			v172 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v174 = lda_u32(add64(v172, splat64(332u64 as u64)), v13);
			v177 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v178 = fla((cx.fp as u64).wrapping_add(33792), 24);
			v179 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v180 = sub_r(v174, splat(1u32 as u32));
			v181 = fla((cx.fp as u64).wrapping_add(34560), 24);
			v182 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 168)) as *const u64).read_unaligned();
			ib1fcfb6f1104df15(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v182, v180);
			v184 = fla((cx.fp as u64).wrapping_add(48640), 24);
			cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(48640), &v13, 24);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(34560), &v13, 24);
			v187 = ie40d6187318abc93(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v178);
			v188 = i263e2ffdb41d1e5c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, splat64(v149 as u64), v178, v187);
			v190 = ceq_r(v188, splat(4294967295u32 as u32));
			v191 = bic_r(v13, v190);
			v192 = bsl_r(v191, splat(0u32 as u32), v174);
			v193 = add_r(v192, splat(2u32 as u32));
			v195 = add_r(v193, mul_r(splat(2u32 as u32), v177));
			v196 = fla((cx.fp as u64).wrapping_add(46080), 16);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v198 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v199 = fla((cx.fp as u64).wrapping_add(46088), 16);
			v200 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v204 = lda_u32(add64(v198, cat_w(add_r(v200, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v206 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v207 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v211 = lda_u32(add64(v206, cat_w(add_r(v207, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v213 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v214 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v218 = lda_u32(add64(v213, cat_w(add_r(v214, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v220 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v221 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v225 = lda_u32(add64(v220, cat_w(add_r(v221, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v13);
			v228 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v225, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v232 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v236 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256) = (v13, splat(0u32 as u32), splat(v46 as u32), splat64(v68 as u64), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32));
			'l14: loop {
				'b19: {
					v257 = any(&v238);
					if v257 {
						v261 = clt_r(v239, v195);
						v262 = and_r(v238, v261);
						v263 = any(&v262);
						if v263 {
							'b24: {
								v266 = (words1(v239)[first(&v262) & 7] as u32);
								v267 = i562edbe5debac576(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v143, v167, v192, v195, v266, v236, a30, a31, a27);
								v270 = bsl_r(v262, splat(((v267.wrapping_shr(32u64 as u32) as u32)) as u32), v239);
								v273 = clt_r(a30, splat(((v267 as u32)) as u32));
								v274 = and_r(v262, v273);
								v275 = bic_r(v262, v273);
								v277 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v279 = ld_u32(base_on(&v274, 0u64.wrapping_add((v236 as u64))), ix_on(v274, a30), 4);
								v281 = bsl_r(v275, splat(4294967295u32 as u32), bsl_r(v274, v279, v240));
								v282 = fla((cx.fp as u64).wrapping_add(38168), 32);
								{ let i = words1(iota(0)); stj_u8(v262, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38168)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v284 = fla((cx.fp as u64).wrapping_add(38169), 32);
								{ let i = words1(iota(0)); stj_u8(v262, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38169)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v286 = fla((cx.fp as u64).wrapping_add(38172), 32);
								{ let i = words1(iota(0)); stj_u32(v262, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38172)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v289 = cne_r(v281, splat(4294967295u32 as u32));
								v290 = and_r(v262, v289);
								v291 = any(&v290);
								if v291 {
									v294 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v295 = fla((cx.fp as u64).wrapping_add(39168), 32);
									idce9b28cdd0b4db2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v290, v143, v167, v170, v192, v281);
									v297 = fla((cx.fp as u64).wrapping_add(53760), 32);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(53760), &v290, 32);
									cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(39168), &v290, 32);
									break 'b24;
								} else {
									break 'b24;
								}
							}
							'b27: {
								v302 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v303 = v302;
								v304 = and_r(v262, v303);
								v305 = bic_r(v262, v303);
								v306 = any(&v304);
								if v306 {
									v308 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v309 = ie40d6187318abc93(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v304, v308);
									v310 = bsl_w(v304, v309, v241);
									v313 = v310;
									break 'b27;
								} else {
									v313 = v241;
									break 'b27;
								}
							}
							'b30: {
								v314 = bsl_w(v305, splat64(0u64 as u64), v313);
								v315 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v316 = v315;
								v317 = and_r(v262, v316);
								v318 = bic_r(v262, v316);
								v319 = any(&v317);
								if v319 {
									v321 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v322 = i263e2ffdb41d1e5c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v317, splat64(v149 as u64), v321, v314);
									v323 = bsl_r(v317, v322, v242);
									v326 = v323;
									break 'b30;
								} else {
									v326 = v242;
									break 'b30;
								}
							}
							v327 = bsl_r(v318, splat(4294967295u32 as u32), v326);
							v328 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v329 = v328;
							v330 = and_r(v262, v329);
							v331 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v332 = and_r(v328, v331);
							v333 = ceq_r(v327, splat(4294967295u32 as u32));
							v334 = and_r(v332, v333);
							v335 = mul_r(splat(2u32 as u32), a30);
							v338 = add64(splat64(a28 as u64), mul64(cat_w(v335, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v339 = v334;
							v340 = and_r(v262, v339);
							v341 = bic_r(v262, v339);
							v343 = bsl_r(v341, splat(4294967295u32 as u32), bsl_r(v340, v281, v243));
							{ let i = words1(v335); stj_u32(v262, v343, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v345 = add_r(v335, splat(1u32 as u32));
							v348 = add64(splat64(a28 as u64), mul64(cat_w(v345, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v349 = lo::<1, 2>(v314);
							{ let i = words1(v345); stj_u32(v262, v349, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v353, v354, v355) = (v262, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v356 = any(&v353);
									if v356 {
										v367 = and_r(v334, clt_r(v354, a30));
										v370 = and_r(v367, ceq_r(v355, splat(4294967295u32 as u32)));
										v371 = and_r(v353, v370);
										v372 = any(&v371);
										if v372 {
											'b41: {
												v375 = mul_r(splat(2u32 as u32), v354);
												v378 = add64(splat64(a28 as u64), mul64(cat_w(v375, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v379 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v371, v375), 4);
												v380 = cne_r(v379, splat(4294967295u32 as u32));
												v381 = v380;
												v382 = and_r(v371, v381);
												v383 = add_r(v375, splat(1u32 as u32));
												v387 = ld_u32(base_on(&v382, 0u64.wrapping_add((a28 as u64))), ix_on(v382, v383), 4);
												v389 = and_r(v380, ceq_r(v387, v349));
												v390 = v389;
												v391 = and_r(v371, v390);
												v392 = any(&v391);
												if v392 {
													v395 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v391, v375), 4);
													v396 = fla((cx.fp as u64).wrapping_add(41472), 32);
													idce9b28cdd0b4db2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v391, v143, v167, v170, v192, v395);
													v398 = fla((cx.fp as u64).wrapping_add(53760), 32);
													cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(53760), &v391, 32);
													v400 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v401 = ibb149a68cb940d82(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v391, v396, v400);
													v402 = bsl_r(v391, v401, v389);
													v405 = v402;
													break 'b41;
												} else {
													v405 = v389;
													break 'b41;
												}
											}
											v406 = v405;
											v407 = and_r(v371, v406);
											v408 = bsl_r(v407, v354, v355);
											if v372 {
												v411 = bsl_r(v371, add_r(v354, splat(1u32 as u32)), v354);
												(v353, v354, v355) = (v371, v411, v408);
												continue 'l31;
											} else {
												v358 = v408;
												break 'b36;
											}
										} else {
											v358 = v355;
											break 'b36;
										}
									} else {
										v358 = v355;
										break 'b36;
									}
								}
								'b43: {
									v360 = and_r(v334, ceq_r(v358, splat(4294967295u32 as u32)));
									v361 = v360;
									v362 = and_r(v262, v361);
									v363 = bic_r(v262, v361);
									v364 = any(&v362);
									if v364 {
										v414 = fla((cx.fp as u64).wrapping_add(38144), 32);
										v415 = fla((cx.fp as u64).wrapping_add(46080), 24);
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 24), at((cx.fp as u64).wrapping_add(38144), iota(0), 32), &v362, 24);
										v417 = fla((cx.fp as u64).wrapping_add(46848), 4);
										v418 = fla((cx.fp as u64).wrapping_add(46088), 24);
										v419 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 24);
										{ let i = words1(iota(0)); stj_u32(v362, v419, |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v484, v485, v486) = (v362, v244, splat(0u32 as u32));
										'l42: loop {
											'b52: {
												v487 = any(&v484);
												if v487 {
													v492 = fla((cx.fp as u64).wrapping_add(47104), 4);
													v493 = ie091d2e89065df31(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v484, v415, v417, v492);
													v494 = bsl_r(v484, v493, v485);
													v495 = cne_r(v493, splat(0u32 as u32));
													v498 = and_r(v495, cne_r(v494, splat(4294967295u32 as u32)));
													v499 = and_r(v484, v498);
													v500 = any(&v499);
													if v500 {
														v504 = bsl_r(v499, add_r(v486, v494), v486);
														(v484, v485, v486) = (v499, v494, v504);
														continue 'l42;
													} else {
														v489 = v494;
														break 'b52;
													}
												} else {
													v489 = v485;
													break 'b52;
												}
											}
											v490 = bsl_r(v362, v486, v245);
											(v423, v424) = (v490, v489);
											break 'b43;
										}
									} else {
										(v423, v424) = (v245, v244);
										break 'b43;
									}
								}
								'b54: {
									v425 = bsl_r(v363, splat(0u32 as u32), v423);
									v426 = fla((cx.fp as u64).wrapping_add(41728), 8);
									v428 = bsl_r(v363, splat(0u32 as u32), bsl_r(v362, splat(1u32 as u32), v246));
									v429 = fla((cx.fp as u64).wrapping_add(41984), 8);
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v428, a30, a31, a27);
									v431 = fla((cx.fp as u64).wrapping_add(49152), 8);
									cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(49152), &v262, 8);
									cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(41984), &v262, 8);
									v434 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v435 = fla((cx.fp as u64).wrapping_add(42496), 8);
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v425, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49152), &v262, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v262, 8);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v262, 16);
									v440 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v441 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v445 = lda_u32(add64(v440, cat_w(add_r(v441, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v262);
									v446 = bsl_r(v262, v445, v247);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v262, 16);
									v448 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v449 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v453 = lda_u32(add64(v448, cat_w(add_r(v449, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v262);
									v454 = bsl_r(v262, v453, v248);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v262, 16);
									v456 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v457 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v461 = lda_u32(add64(v456, cat_w(add_r(v457, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v262);
									v462 = bsl_r(v262, v461, v249);
									v463 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v466 = and_r(v360, clt_r(add_r(v446, v463), v211));
									v467 = v466;
									v468 = and_r(v262, v467);
									v469 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v473 = and_r(v466, cle_r(add_r(add_r(v454, v469), v425), v218));
									v474 = v473;
									v475 = and_r(v262, v474);
									v476 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v480 = and_r(v473, clt_r(add_r(v462, v476), v228));
									v481 = and_r(v262, v480);
									v482 = any(&v481);
									if v482 {
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v481, 16);
										v508 = fla((cx.fp as u64).wrapping_add(46848), 4);
										{ let i = words1(iota(0)); stj_u32(v481, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v510 = fla((cx.fp as u64).wrapping_add(47104), 4);
										v511 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
										{ let i = words1(iota(0)); stj_u32(v481, add_r(v511, splat(88u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v514 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(8 * r))));
										v515 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(8 * r))));
										v519 = and_r(v514, mvn_r(sub_r(v515, splat(1u32 as u32))));
										v520 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
										v521 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(8 * r))));
										v524 = lda_u32(add64(v520, cat_w(v521, R([vdupq_n_u32(0); 1]))), v481);
										v525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(8 * r))));
										v530 = bsl_r(v481, add_r(v519, mul_r(v524, v525)), v250);
										v531 = add_r(v530, v454);
										v532 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v533 = add_r(v531, v532);
										v534 = fla((cx.fp as u64).wrapping_add(44288), 4);
										v535 = fla((cx.fp as u64).wrapping_add(38152), 32);
										v536 = ld_u32(((cx.fp as u64).wrapping_add(38152)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v481, v536, |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v560, v561, v562) = (v481, v251, v533);
										'l53: loop {
											'b61: {
												v563 = any(&v560);
												if v563 {
													v635 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v636 = fla((cx.fp as u64).wrapping_add(44544), 4);
													v637 = ie091d2e89065df31(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v560, v635, v534, v636);
													v638 = bsl_r(v560, v637, v561);
													v639 = cne_r(v637, splat(0u32 as u32));
													v642 = and_r(v639, cne_r(v638, splat(4294967295u32 as u32)));
													v643 = and_r(v560, v642);
													v644 = any(&v643);
													if v644 {
														(v649, v650, v651) = (v643, splat(0u32 as u32), v562);
														'l63: loop {
															v652 = any(&v649);
															if v652 {
																v655 = clt_r(v650, v638);
																v656 = and_r(v649, v655);
																v657 = any(&v656);
																if v657 {
																	v660 = (((v149 as u64)) as *const u64).read_unaligned();
																	v662 = bsl_r(v656, add_r(v651, splat(1u32 as u32)), v651);
																	v664 = add64(splat64(v660 as u64), cat_w(v651, R([vdupq_n_u32(0); 1])));
																	v665 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(8 * r))));
																	{ let i = words1(v651); stj_u8(v656, and_r(R(core::array::from_fn(|r| vshlq_u32(v665.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v650).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v660 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v657 {
																		v673 = bsl_r(v656, add_r(v650, splat(1u32 as u32)), v650);
																		(v649, v650, v651) = (v656, v673, v662);
																		continue 'l63;
																	} else {
																		(v560, v561, v562) = (v643, v638, v662);
																		continue 'l53;
																	}
																} else {
																	(v560, v561, v562) = (v643, v638, v651);
																	continue 'l53;
																}
															} else {
																(v560, v561, v562) = (v643, v638, v651);
																continue 'l53;
															}
														}
													} else {
														v565 = v638;
														break 'b61;
													}
												} else {
													v565 = v561;
													break 'b61;
												}
											}
											v566 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v481, 16);
											{ let i = words1(iota(0)); stj_u32(v481, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v569 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u32(v481, add_r(v569, splat(64u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v572 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(8 * r))));
											v573 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(8 * r))));
											v577 = and_r(v572, mvn_r(sub_r(v573, splat(1u32 as u32))));
											v578 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v579 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(8 * r))));
											v582 = lda_u32(add64(v578, cat_w(v579, R([vdupq_n_u32(0); 1]))), v481);
											v583 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(8 * r))));
											v588 = bsl_r(v481, add_r(v577, mul_r(v582, v583)), v252);
											v589 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v592 = add_r(v588, mul_r(splat(8u32 as u32), add_r(v446, v589)));
											v594 = add64(splat64(v566 as u64), cat_w(v592, R([vdupq_n_u32(0); 1])));
											v595 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words1(v592); stj_u64(v481, cat_w(add_r(add_r(v454, v595), v425), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v566 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v600 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v481, 16);
											{ let i = words1(iota(0)); stj_u32(v481, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v603 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u32(v481, add_r(v603, splat(72u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v606 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(8 * r))));
											v607 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(8 * r))));
											v611 = and_r(v606, mvn_r(sub_r(v607, splat(1u32 as u32))));
											v612 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v613 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(8 * r))));
											v616 = lda_u32(add64(v612, cat_w(v613, R([vdupq_n_u32(0); 1]))), v481);
											v617 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(8 * r))));
											v622 = bsl_r(v481, add_r(v611, mul_r(v616, v617)), v253);
											v623 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v626 = add_r(v622, mul_r(splat(8u32 as u32), add_r(v446, v623)));
											{ let i = words1(v626); stj_u64(v481, v314, |j| ((0u64.wrapping_add((v600 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v630 = add_r(v204, v446);
											v631 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v633 = bsl_r(v481, add_r(v630, v631), splat(4294967295u32 as u32));
											(v540, v541, v542, v543, v544) = (v633, v565, v530, v588, v622);
											break 'b54;
										}
									} else {
										(v540, v541, v542, v543, v544) = (splat(4294967295u32 as u32), v251, v250, v252, v253);
										break 'b54;
									}
								}
								'b62: {
									{ let i = words1(a30); stj_u32(v262, v540, |j| ((0u64.wrapping_add((v232 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v547 = bic_r(v262, v480);
									v549 = bsl_r(v547, splat(0u32 as u32), bsl_r(v481, splat(1u32 as u32), v254));
									v550 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v549, a30, a31, a27);
									v551 = fla((cx.fp as u64).wrapping_add(44288), 4);
									v553 = bsl_r(v547, splat(0u32 as u32), bsl_r(v481, v425, v255));
									v554 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v553, a30, a31, a27);
									{ let i = words1(iota(0)); stj_u32(v262, splat(v554 as u32), |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v557 = and_r(v262, v102);
									v558 = any(&v557);
									if v558 {
										v676 = (words1(v204)[first(&v557) & 7] as u32);
										v677 = (words1(v446)[first(&v557) & 7] as u32);
										v678 = (words1(v462)[first(&v557) & 7] as u32);
										v679 = (words1(v454)[first(&v557) & 7] as u32);
										v680 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44288)) as *const u32).add(8 * r))));
										v681 = (((cx.fp as u64).wrapping_add(44288).wrapping_add(first(&v557) as u64 * 4)) as *const u32).read_unaligned();
										i579f34afdc9e7edf(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v557, v149, v676, v677, v550, v678, v679, v681);
										break 'b62;
									} else {
										break 'b62;
									}
								}
								'b70: {
									v686 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v687 = v686;
									v688 = and_r(v262, v687);
									v689 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
									v692 = and_r(v686, cne_r(v689, splat(4294967295u32 as u32)));
									v693 = and_r(v262, v692);
									v694 = any(&v693);
									if v694 {
										'b73: {
											v696 = fla((cx.fp as u64).wrapping_add(44544), 4);
											{ let i = words1(iota(0)); stj_u32(v693, v327, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v698 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
											v701 = and_r(ceq_r(v698, R([vdupq_n_u32(0); 1])), v333);
											v702 = and_r(v693, v701);
											v703 = bic_r(v693, v701);
											v704 = any(&v702);
											if v704 {
												v711 = fla((cx.fp as u64).wrapping_add(38144), 32);
												v712 = i263e2ffdb41d1e5c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v702, splat64(v149 as u64), v711, v314);
												v713 = cne_r(v712, splat(4294967295u32 as u32));
												v714 = v713;
												v715 = and_r(v702, v714);
												v716 = add_r(v204, v446);
												v717 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v721 = and_r(v713, clt_r(v712, add_r(v716, v717)));
												v722 = and_r(v702, v721);
												v723 = bic_r(v702, v721);
												v725 = bsl_r(v723, splat(0u32 as u32), bsl_r(v722, v712, v256));
												{ let i = words1(iota(0)); stj_u32(v702, v725, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v729, v730) = (v712, v725);
												break 'b73;
											} else {
												(v729, v730) = (v541, v256);
												break 'b73;
											}
										}
										v731 = and_r(v703, v361);
										v732 = bic_r(v703, v361);
										{ let i = words1(iota(0)); stj_u32(v731, v540, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v734 = and_r(v732, v339);
										v738 = ld_u32(base_on(&v734, 0u64.wrapping_add((v232 as u64))), ix_on(v734, v358), 4);
										{ let i = words1(iota(0)); stj_u32(v734, v738, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v740 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
										v742 = add64(splat64(v167 as u64), cat_w(v740, R([vdupq_n_u32(0); 1])));
										v743 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(8 * r))));
										{ let i = words1(v740); stj_u32(v693, v743, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v707, v708) = (v729, v730);
										break 'b70;
									} else {
										(v707, v708) = (v541, v256);
										break 'b70;
									}
								}
								(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256) = (v262, v270, v281, v314, v327, v343, v424, v425, v428, v446, v454, v462, v542, v707, v543, v544, v549, v553, v708);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v104 {
					v746 = v99.wrapping_add(380u64);
					v747 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v103) as u64 * 168)) as *const u32).read_unaligned();
					(((v746 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v747)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `own_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f569fe8415ca00c(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = v15;
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v16);
			v20 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v22 = lda_u32(add64(v20, splat64(4u64 as u64)), v17);
			v23 = any(&v18);
			if v23 {
				v29 = lda_u64(a0, v18);
				v31 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
				v36 = lda_u32(add64(v29, cat_w(add_r(add_r(v31, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
				v37 = bsl_r(v18, v36, v22);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6aaf1a068e6a7b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v9 = i9ceb5744e9fa177a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<1, 2>(shr64(v9, (1u64 as u32) % 64));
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

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f9a80ecfbfc48d2(cx: Cx) {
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
	i67b94cc2ef4e169a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_retract_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fd063ac14fcb506(cx: Cx) {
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
	icdfb822c52d7dec5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe43e6d8ebc1b10(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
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
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5043bbba708467a2(cx: Cx) {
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
	ibf746832317a26aa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i506841a3f62158a5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `phase_segments`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i506e449ae7c93663(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v137: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v29);
			v45 = i9bce3f8809d40894(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(204u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v94);
									v115 = i9bce3f8809d40894(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v100);
						v129 = ibee8940e5925c772(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v137 = bsl_r(v132, add_r(v72, splat(1u32 as u32)), v72);
							(v71, v72, v73) = (v132, v137, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v140 = lda_u64(a1, v81);
					{ let a = l64(add64(v140, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v145 = lda_u64(a1, v66);
			v147 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v151 = add64(v145, cat_w(add_r(v147, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
			v152 = v77;
			v153 = bic_r(v66, v152);
			v154 = v78;
			v155 = bic_r(v153, v154);
			sta_u32(v151, v66, bsl_r(v153, bsl_r(v155, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `cand_id`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i507153bfd183d618(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v29: R<1>;
	let mut v21: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	'b3: {
		v0 = k;
		v5 = 0u32;
		v11 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v13 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		if v11 {
			v29 = a2;
			break 'b3;
		} else {
			v21 = v13.wrapping_sub(v15);
			v23 = clt_r(a2, splat(v21 as u32));
			v24 = and_r(v0, v23);
			v25 = add_r(splat(v15 as u32), a2);
			v26 = bic_r(v0, v24);
			v27 = any(&v26);
			if v27 {
				v31 = sub_r(a2, splat(v21 as u32));
				(v34, v35, v36, v37, v38, v39) = (v26, splat(v17 as u32), v31, splat(v5 as u32), v25, v24);
				'l6: loop {
					'b11: {
						v40 = any(&v34);
						if v40 {
							v45 = cne_r(v35, splat(v18 as u32));
							v48 = and_r(v45, cne_r(v35, splat(4294967295u32 as u32)));
							v49 = and_r(v34, v48);
							v50 = any(&v49);
							if v50 {
								'b14: {
									v53 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v54 = fla((cx.fp as u64).wrapping_add(9472), 80);
									i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v49, a0, v35);
									v56 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v49, 80);
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v49, 80);
									v59 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v49, v53);
									v61 = clt_r(v36, v59);
									v62 = and_r(v49, v61);
									v63 = any(&v62);
									if v63 {
										v66 = ia6c15c5460fae936(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v62, splat64(a0 as u64), v53, v36);
										v68 = clt_r(v66, splat(v15 as u32));
										v69 = and_r(v62, v68);
										v70 = bic_r(v62, v68);
										v72 = bsl_r(v70, splat(4294967295u32 as u32), bsl_r(v69, v66, v37));
										v73 = bsl_r(v62, v72, v38);
										v74 = orr_r(v39, v62);
										(v77, v78, v79) = (v74, v72, v73);
										break 'b14;
									} else {
										(v77, v78, v79) = (v39, v37, v38);
										break 'b14;
									}
								}
								v80 = bic_r(v49, v77);
								v82 = bsl_r(v80, sub_r(v36, v59), v36);
								v83 = fla((cx.fp as u64).wrapping_add(6964), 80);
								v84 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
								v85 = bsl_r(v80, v84, v35);
								(v34, v35, v36, v37, v38, v39) = (v80, v85, v82, v78, v79, v77);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v42 = bic_r(v26, v39);
					v43 = bsl_r(v42, splat(4294967295u32 as u32), v38);
					v29 = v43;
					break 'b3;
				}
			} else {
				v29 = v25;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `xctx`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i507a43b4cda9d790(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v15 = fla((cx.fp as u64).wrapping_add(18688), 280);
	v16 = lda_u64(a0, v2);
	{ let i = words1(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(18696), 280);
	{ let i = words1(iota(0)); stj_u64(v2, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(18704), 280);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64).wrapping_add(18704)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(18708), 280);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64).wrapping_add(18708)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(18712), 280);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(18712)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(18716), 280);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64).wrapping_add(18716)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(18720), 280);
	v38 = lda_u32(a1, v2);
	{ let i = words1(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64).wrapping_add(18720)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(18724), 280);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v49 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v43), 1);
	{ let i = words1(iota(0)); stj_u32(v2, (lo::<1, 2>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64).wrapping_add(18724)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64).wrapping_add(18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v58 = fla((cx.fp as u64).wrapping_add(27648), 280);
	cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(18688), &v2, 280);
	return ;
}

