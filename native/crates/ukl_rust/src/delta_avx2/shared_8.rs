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
pub(super) unsafe fn i147da96fff5f0efa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v9: R<1>;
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
	let mut v112: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v122: u64;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v108: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v140: R<1>;
	let mut v151: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v169: R<1>;
	let mut v160: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v164: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u32;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v340: bool;
	let mut v203: u32;
	let mut v206: bool;
	let mut v345: bool;
	let mut v528: u64;
	let mut v532: u64;
	let mut v530: u64;
	let mut v210: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v233: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v347: R<1>;
	let mut v220: u64;
	let mut v223: u64;
	let mut v225: i64;
	let mut v227: i64;
	let mut v228: i64;
	let mut v231: u64;
	let mut v356: u64;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v348: u32;
	let mut v536: u32;
	let mut v241: u32;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v237: u32;
	let mut v238: u64;
	let mut v243: i64;
	let mut v244: u64;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v541: bool;
	let mut v239: u32;
	let mut v263: u32;
	let mut v297: R<1>;
	let mut v388: R<1>;
	let mut v390: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v543: R<1>;
	let mut v251: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v265: u32;
	let mut v300: R<1>;
	let mut v334: R<1>;
	let mut v393: u64;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v561: R<1>;
	let mut v544: u32;
	let mut v261: u32;
	let mut v280: u32;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v400: u32;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v272: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v309: i64;
	let mut v311: i64;
	let mut v312: i64;
	let mut v316: R<1>;
	let mut v318: i64;
	let mut v320: R<1>;
	let mut v398: u32;
	let mut v401: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v326: u32;
	let mut v406: u64;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: u64;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v585: i64;
	let mut v587: i64;
	let mut v588: i64;
	let mut v592: R<1>;
	let mut v581: u64;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v446: R<1>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u32;
	let mut v456: bool;
	let mut v447: R<1>;
	let mut v448: R<2>;
	let mut v597: u32;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v458: R<1>;
	let mut v500: R<1>;
	let mut v603: u64;
	let mut v612: i64;
	let mut v614: i64;
	let mut v615: i64;
	let mut v618: u64;
	let mut v622: u32;
	let mut v469: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v476: R<1>;
	let mut v477: R<2>;
	let mut v478: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v628: u32;
	let mut v629: u64;
	let mut v625: u32;
	let mut v626: R<1>;
	let mut v473: R<2>;
	let mut v479: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v513: R<1>;
	let mut v630: u32;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v481: R<1>;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v634: u64;
	let mut v491: R<1>;
	let mut v482: R<1>;
	let mut v520: u32;
	let mut v495: R<2>;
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
	(v111, v112) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v113 = add_r(splat(v111 as u32), a3);
			v114 = clt_r(v113, splat(256u32 as u32));
			v115 = v114;
			v116 = and_r(v9, v115);
			v117 = bic_r(v9, v115);
			v118 = any(&v116);
			if v118 {
				v122 = a0.wrapping_add(336u64);
				v126 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v116, v113), 4);
				v127 = sx64(v126);
				v128 = shl64(v127, ((1i64 as i64) as u32) % 64);
				v131 = eor_r(v128, sar64(v127, ((63i64 as i64) as u32) % 64));
				v134 = v131;
				break 'b30;
			} else {
				v134 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v135 = bsl_w(v117, splat64(0u64 as u64), v134);
			v136 = fla((cx.fp as u64).wrapping_add(2816), 8);
			if v118 {
				(v148, v149, v150) = (v116, v135, splat(1u32 as u32));
				'l33: loop {
					v151 = any(&v148);
					if v151 {
						v154 = ge64(v149, splat64(128u64 as u64));
						v155 = and_r(v148, v154);
						v156 = any(&v155);
						if v156 {
							v160 = bsl_r(v155, add_r(v150, splat(1u32 as u32)), v150);
							if v156 {
								v164 = bsl_w(v155, shr64(v149, (7u64 as u32) % 64), v149);
								(v148, v149, v150) = (v155, v164, v160);
								continue 'l33;
							} else {
								v140 = v160;
								break 'b34;
							}
						} else {
							v140 = v150;
							break 'b34;
						}
					} else {
						v140 = v150;
						break 'b34;
					}
				}
			} else {
				v140 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v141 = bsl_r(v117, splat(0u32 as u32), v140);
			v142 = fla((cx.fp as u64).wrapping_add(3072), 8);
			icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v141, a3, a4, a5);
			v144 = fla((cx.fp as u64).wrapping_add(7680), 8);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v169 = v114;
				break 'b41;
			} else {
				v169 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v170 = v169;
			v171 = and_r(v9, v170);
			v172 = any(&v171);
			if v172 {
				v174 = add_r(splat(a2 as u32), v112);
				v175 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v177 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v171, a1, add_r(v174, v175), v135);
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v180 = fla((cx.fp as u64).wrapping_add(2820), 8);
			v181 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v182 = add_r(v112, v181);
			v183 = any(&v9);
			if v183 {
				v185 = v111.wrapping_add(a4);
				if v183 {
					if ((v185 < 256u32)) {
						(v111, v112) = (v185, v182);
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
					v194 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v195 = (v194 as u32);
					v196 = (v195 as u64);
					if ((v196 >= 128u64)) {
						(v201, v202) = (1u32, v196);
						'l60: loop {
							v203 = v201.wrapping_add(1u32);
							if v183 {
								v210 = v202.wrapping_shr(7u64 as u32);
								if v183 {
									if ((v210 >= 128u64)) {
										(v201, v202) = (v203, v210);
										continue 'l60;
									} else {
										v205 = v203;
										break 'b61;
									}
								} else {
									v205 = v203;
									break 'b61;
								}
							} else {
								v205 = v203;
								break 'b61;
							}
						}
					} else {
						v205 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v206 = (0u32 < v195);
					if v206 {
						(v218, v219) = (0u32, v205);
						'l74: loop {
							'b94: {
								v220 = a0.wrapping_add(1360u64);
								v223 = v220.wrapping_add((((v218 as u64)).wrapping_mul(16u64)));
								v225 = (((v223.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v227 = (((v225 as u64)) as i64);
								v228 = v227.wrapping_shl((1i64 as i64) as u32);
								v231 = (((v228 ^ v227.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v183 {
									if ((v231 >= 128u64)) {
										(v237, v238) = (1u32, v231);
										'l98: loop {
											v239 = v237.wrapping_add(1u32);
											if v183 {
												v251 = v238.wrapping_shr(7u64 as u32);
												if v183 {
													if ((v251 >= 128u64)) {
														(v237, v238) = (v239, v251);
														continue 'l98;
													} else {
														v241 = v239;
														break 'b94;
													}
												} else {
													v241 = v239;
													break 'b94;
												}
											} else {
												v241 = v239;
												break 'b94;
											}
										}
									} else {
										v241 = 1u32;
										break 'b94;
									}
								} else {
									v241 = 1u32;
									break 'b94;
								}
							}
							'b111: {
								v243 = (((v223.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v244 = (v243 as u64);
								if v183 {
									if ((v244 >= 128u64)) {
										(v259, v260) = (1u32, v244);
										'l121: loop {
											v261 = v259.wrapping_add(1u32);
											if v183 {
												v272 = v260.wrapping_shr(7u64 as u32);
												if v183 {
													if ((v272 >= 128u64)) {
														(v259, v260) = (v261, v272);
														continue 'l121;
													} else {
														v263 = v261;
														break 'b111;
													}
												} else {
													v263 = v261;
													break 'b111;
												}
											} else {
												v263 = v261;
												break 'b111;
											}
										}
									} else {
										v263 = 1u32;
										break 'b111;
									}
								} else {
									v263 = 1u32;
									break 'b111;
								}
							}
							v265 = v219.wrapping_add(v241.wrapping_add(v263));
							if v183 {
								v280 = v218.wrapping_add(1u32);
								if v183 {
									if ((v280 < v195)) {
										(v218, v219) = (v280, v265);
										continue 'l74;
									} else {
										v233 = v265;
										break 'b75;
									}
								} else {
									v233 = v265;
									break 'b75;
								}
							} else {
								v233 = v265;
								break 'b75;
							}
						}
					} else {
						v233 = v205;
						break 'b75;
					}
				}
				'b95: {
					if v48 {
						v288 = ceq_r(a3, splat(0u32 as u32));
						v291 = v288;
						break 'b95;
					} else {
						v291 = splat(if v48 { u32::MAX } else { 0 });
						break 'b95;
					}
				}
				'b114: {
					v292 = v291;
					v293 = and_r(v9, v292);
					v294 = any(&v293);
					if v294 {
						v297 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, add_r(splat(a2 as u32), v182), v196);
						if v294 {
							if v206 {
								(v302, v303) = (v297, 0u32);
								'l139: loop {
									v304 = a0.wrapping_add(1360u64);
									v307 = v304.wrapping_add((((v303 as u64)).wrapping_mul(16u64)));
									v309 = (((v307.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v311 = (((v309 as u64)) as i64);
									v312 = v311.wrapping_shl((1i64 as i64) as u32);
									v316 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, v302, ((((v312 ^ v311.wrapping_shr((63i64 as i64) as u32))) as u64)));
									v318 = (((v307.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v320 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a1, v316, ((v318 as u64)));
									if v294 {
										v326 = v303.wrapping_add(1u32);
										if v294 {
											if ((v326 < v195)) {
												(v302, v303) = (v320, v326);
												continue 'l139;
											} else {
												break 'b114;
											}
										} else {
											break 'b114;
										}
									} else {
										break 'b114;
									}
								}
							} else {
								break 'b114;
							}
						} else {
							break 'b114;
						}
					} else {
						break 'b114;
					}
				}
				v300 = add_r(v182, splat(v233 as u32));
				v334 = v300;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v337 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v338 = (v337 as u32);
					(v342, v343, v344) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v345 = any(&v342);
							if v345 {
								v351 = clt_r(v343, splat(v338 as u32));
								v352 = and_r(v342, v351);
								v353 = any(&v352);
								if v353 {
									v356 = a0.wrapping_add(18768u64);
									v359 = add64(splat64(v356 as u64), mul64(cat_w(v343, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v361 = ld_u64((0u64.wrapping_add((v356 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v352, v343), 16);
									v362 = ne64(v361, splat64((-1i64 as i64) as u64));
									v363 = v362;
									v364 = and_r(v352, v363);
									v366 = ld_u64(base_on(&v364, 0u64.wrapping_add((v356 as u64)).wrapping_add(8u64)), ix_on(v364, v343), 16);
									v369 = and_r(v362, lt64s(splat64((0i64 as i64) as u64), v366));
									v370 = bic_r(v352, v369);
									v373 = bsl_r(v352, add_r(v344, bsl_r(v370, splat(0u32 as u32), splat(1u32 as u32))), v344);
									if v353 {
										v377 = bsl_r(v352, add_r(v343, splat(a4 as u32)), v343);
										(v342, v343, v344) = (v352, v377, v373);
										continue 'l62;
									} else {
										v347 = v373;
										break 'b78;
									}
								} else {
									v347 = v344;
									break 'b78;
								}
							} else {
								v347 = v344;
								break 'b78;
							}
						}
						'b96: {
							v348 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v347, a3, a4, a5);
							if v48 {
								v380 = ceq_r(a3, splat(0u32 as u32));
								v383 = v380;
								break 'b96;
							} else {
								v383 = splat(if v48 { u32::MAX } else { 0 });
								break 'b96;
							}
						}
						'b115: {
							v384 = v383;
							v385 = and_r(v9, v384);
							v386 = any(&v385);
							if v386 {
								v388 = add_r(splat(a2 as u32), v182);
								v390 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v385, a1, v388, ((v348 as u64)));
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b141: {
							v393 = (v348 as u64);
							if ((v393 >= 128u64)) {
								(v396, v397) = (1u32, v393);
								'l140: loop {
									v398 = v396.wrapping_add(1u32);
									if v183 {
										v406 = v397.wrapping_shr(7u64 as u32);
										if v183 {
											if ((v406 >= 128u64)) {
												(v396, v397) = (v398, v406);
												continue 'l140;
											} else {
												v400 = v398;
												break 'b141;
											}
										} else {
											v400 = v398;
											break 'b141;
										}
									} else {
										v400 = v398;
										break 'b141;
									}
								}
							} else {
								v400 = 1u32;
								break 'b141;
							}
						}
						v401 = add_r(v182, splat(v400 as u32));
						if ((0u32 < v338)) {
							(v414, v415) = (0u32, v401);
							'l161: loop {
								'b174: {
									v416 = add_r(splat(v414 as u32), a3);
									v417 = clt_r(v416, splat(v338 as u32));
									v418 = v417;
									v419 = and_r(v9, v418);
									v420 = a0.wrapping_add(18768u64);
									v423 = add64(splat64(v420 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v424 = add64(v423, splat64(0u64 as u64));
									v425 = ld_u64(base_on(&v419, 0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)), ix_on(v419, v416), 16);
									v427 = and_r(v417, ne64(v425, splat64((-1i64 as i64) as u64)));
									v428 = v427;
									v429 = and_r(v9, v428);
									v430 = add64(v423, splat64(8u64 as u64));
									v431 = ld_u64(base_on(&v429, 0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)), ix_on(v429, v416), 16);
									v433 = and_r(v427, lt64s(splat64((0i64 as i64) as u64), v431));
									v434 = fla((cx.fp as u64).wrapping_add(3328), 8);
									v435 = v433;
									v436 = and_r(v9, v435);
									v437 = bic_r(v9, v435);
									v438 = any(&v436);
									if v438 {
										v442 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v436, v416), 16);
										v443 = v442;
										(v453, v454, v455) = (v436, v443, splat(1u32 as u32));
										'l173: loop {
											'b187: {
												v456 = any(&v453);
												if v456 {
													v463 = ge64(v454, splat64(128u64 as u64));
													v464 = and_r(v453, v463);
													v465 = any(&v464);
													if v465 {
														v469 = bsl_r(v464, add_r(v455, splat(1u32 as u32)), v455);
														if v465 {
															v473 = bsl_w(v464, shr64(v454, (7u64 as u32) % 64), v454);
															(v453, v454, v455) = (v464, v473, v469);
															continue 'l173;
														} else {
															v458 = v469;
															break 'b187;
														}
													} else {
														v458 = v455;
														break 'b187;
													}
												} else {
													v458 = v455;
													break 'b187;
												}
											}
											v459 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v436, v416), 16);
											v460 = v459;
											(v476, v477, v478) = (v436, v460, splat(1u32 as u32));
											'l196: loop {
												'b209: {
													v479 = any(&v476);
													if v479 {
														v485 = ge64(v477, splat64(128u64 as u64));
														v486 = and_r(v476, v485);
														v487 = any(&v486);
														if v487 {
															v491 = bsl_r(v486, add_r(v478, splat(1u32 as u32)), v478);
															if v487 {
																v495 = bsl_w(v486, shr64(v477, (7u64 as u32) % 64), v477);
																(v476, v477, v478) = (v486, v495, v491);
																continue 'l196;
															} else {
																v481 = v491;
																break 'b209;
															}
														} else {
															v481 = v478;
															break 'b209;
														}
													} else {
														v481 = v478;
														break 'b209;
													}
												}
												v482 = add_r(v458, v481);
												v446 = v482;
												break 'b174;
											}
										}
									} else {
										v446 = splat(v25 as u32);
										break 'b174;
									}
								}
								'b188: {
									v447 = bsl_r(v437, splat(0u32 as u32), v446);
									v448 = fla((cx.fp as u64).wrapping_add(3584), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v447, a3, a4, a5);
									cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v500 = v433;
										break 'b188;
									} else {
										v500 = splat(if v48 { u32::MAX } else { 0 });
										break 'b188;
									}
								}
								'b204: {
									v501 = v500;
									v502 = and_r(v9, v501);
									v503 = any(&v502);
									if v503 {
										v505 = add_r(splat(a2 as u32), v415);
										v506 = ld_u32(((cx.fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v507 = add_r(v505, v506);
										v508 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v502, v416), 16);
										v510 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v502, a1, v507, v508);
										v511 = ld_u64((0u64.wrapping_add((v420 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v502, v416), 16);
										v513 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v502, a1, v510, v511);
										break 'b204;
									} else {
										break 'b204;
									}
								}
								v516 = fla((cx.fp as u64).wrapping_add(3332), 8);
								v517 = ld_u32(((cx.fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v518 = add_r(v415, v517);
								if v183 {
									v520 = v414.wrapping_add(a4);
									if v183 {
										if ((v520 < v338)) {
											(v414, v415) = (v520, v518);
											continue 'l161;
										} else {
											v334 = v518;
											break 'b126;
										}
									} else {
										v334 = v518;
										break 'b126;
									}
								} else {
									v334 = v518;
									break 'b126;
								}
							}
						} else {
							v334 = v401;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v340 = (v37 == 1u32);
						if v340 {
							v528 = a0.wrapping_add(2384u64);
							v532 = v528;
							break 'b71;
						} else {
							v530 = a0.wrapping_add(51536u64);
							v532 = v530;
							break 'b71;
						}
					}
					'b91: {
						if v340 {
							v536 = 4096u32;
							break 'b91;
						} else {
							v536 = 8192u32;
							break 'b91;
						}
					}
					(v538, v539, v540) = (v9, a3, splat(0u32 as u32));
					'l97: loop {
						'b118: {
							v541 = any(&v538);
							if v541 {
								v547 = clt_r(v539, splat(v536 as u32));
								v548 = and_r(v538, v547);
								v549 = any(&v548);
								if v549 {
									v555 = ld_u32((0u64.wrapping_add((v532 as u64))) as *const u8, ix_on(v548, v539), 4);
									v557 = cne_r(v555, splat(0u32 as u32));
									v558 = bic_r(v548, v557);
									v561 = bsl_r(v548, add_r(v540, bsl_r(v558, splat(0u32 as u32), splat(1u32 as u32))), v540);
									if v549 {
										v565 = bsl_r(v548, add_r(v539, splat(a4 as u32)), v539);
										(v538, v539, v540) = (v548, v565, v561);
										continue 'l97;
									} else {
										v543 = v561;
										break 'b118;
									}
								} else {
									v543 = v540;
									break 'b118;
								}
							} else {
								v543 = v540;
								break 'b118;
							}
						}
						'b142: {
							v544 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v543, a3, a4, a5);
							if v48 {
								v568 = ceq_r(a3, splat(0u32 as u32));
								v571 = v568;
								break 'b142;
							} else {
								v571 = splat(if v48 { u32::MAX } else { 0 });
								break 'b142;
							}
						}
						'b164: {
							v572 = v571;
							v573 = and_r(v9, v572);
							v574 = any(&v573);
							if v574 {
								v576 = add_r(splat(a2 as u32), v182);
								v578 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v573, a1, v576, ((v544 as u64)));
								if v340 {
									v585 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v587 = (((v585 as u64)) as i64);
									v588 = v587.wrapping_shl((1i64 as i64) as u32);
									v592 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v573, a1, v578, ((((v588 ^ v587.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b164;
								} else {
									break 'b164;
								}
							} else {
								break 'b164;
							}
						}
						'b176: {
							v581 = (v544 as u64);
							if ((v581 >= 128u64)) {
								(v595, v596) = (1u32, v581);
								'l175: loop {
									v597 = v595.wrapping_add(1u32);
									if v183 {
										v603 = v596.wrapping_shr(7u64 as u32);
										if v183 {
											if ((v603 >= 128u64)) {
												(v595, v596) = (v597, v603);
												continue 'l175;
											} else {
												v599 = v597;
												break 'b176;
											}
										} else {
											v599 = v597;
											break 'b176;
										}
									} else {
										v599 = v597;
										break 'b176;
									}
								}
							} else {
								v599 = 1u32;
								break 'b176;
							}
						}
						'b193: {
							if v340 {
								v612 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v614 = (((v612 as u64)) as i64);
								v615 = v614.wrapping_shl((1i64 as i64) as u32);
								v618 = (((v615 ^ v614.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v618 >= 128u64)) {
									(v628, v629) = (1u32, v618);
									'l201: loop {
										v630 = v628.wrapping_add(1u32);
										if v183 {
											v634 = v629.wrapping_shr(7u64 as u32);
											if v183 {
												if ((v634 >= 128u64)) {
													(v628, v629) = (v630, v634);
													continue 'l201;
												} else {
													v622 = v630;
													break 'b193;
												}
											} else {
												v622 = v630;
												break 'b193;
											}
										} else {
											v622 = v630;
											break 'b193;
										}
									}
								} else {
									v622 = 1u32;
									break 'b193;
								}
							} else {
								v622 = 0u32;
								break 'b193;
							}
						}
						v625 = (words1(add_r(v182, splat(v599.wrapping_add(v622) as u32)))[first(&v9) & 7] as u32);
						v626 = ia29450cea0d9b1e0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v532, v536, a1, a2, v625, a3, a4, a5);
						v334 = v626;
						break 'b126;
					}
				}
			}
		}
		return v334;
	}
}

/// `ch_fn_swap`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i14a7a20937bf9c8b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32(add64(a0, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i42d5b0e12887cf68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i150b2b54ec85362d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v107: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 1]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<1, 2>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 1]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i276eaca265eb4c4f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v107 = bsl_r(v91, and_r(add_r(v56, splat(1u32 as u32)), v37), v56);
			if v92 {
				(v55, v56, v57, v58) = (v91, v107, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `wv_run_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i152bd6604241a37b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	v1 = k;
	v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v13 = i91d3d634c8e5dfaf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v15, v22), 1);
				v28 = and_r(clt_r(v16, v25), v17);
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v37 = and_r(v29, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, a2, a3, v16);
							v46 = iae91369ef1d1560d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v16)))));
							v48 = bsl_r(v37, eq64(v41, v46), v17);
							v51 = v48;
							break 'b9;
						} else {
							v51 = v17;
							break 'b9;
						}
					}
					if v30 {
						v54 = bsl_r(v29, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17) = (v29, v54, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i153bdae4b9c9d3f8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla((cx.fp as u64).wrapping_add(3328), 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3336), 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(3328), &v0, 16);
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `po_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i156f11405f04a4eb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: i64;
	let mut v46: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v108: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v99: R<1>;
	let mut v134: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v146: bool;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v176: R<1>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v172: R<1>;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v19 = (l64(a0)[first(&v4) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = (l64(a1)[first(&v4) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v31 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v33 = cne_r(v31, splat(0u32 as u32));
				v34 = and_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v41 = add64(a1, splat64(24u64 as u64));
					v42 = lda_u64(v41, v34);
					v43 = add64(a1, splat64(32u64 as u64));
					v44 = lda_u64(v43, v34);
					v45 = ((-1i64 as i32) as i64);
					v46 = i1cd429b3901c7056(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, v42, v44, splat64(v45 as u64), splat64(v45 as u64));
					(v54, v55, v56, v57) = (v34, splat(0u32 as u32), splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v58 = any(&v54);
						if v58 {
							v61 = clt_r(v55, v46);
							v62 = and_r(v54, v61);
							v63 = any(&v62);
							if v63 {
								'b19: {
									v66 = lda_u64(v41, v62);
									v67 = lda_u64(v43, v62);
									v69 = i6ede2f8397bdbe9f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v62, a0, v66, v67, splat64(v45 as u64), splat64(v45 as u64), cat_w(v55, R([vdupq_n_u32(0); 1])));
									v70 = cne_r(v69, splat(4294967295u32 as u32));
									v71 = v70;
									v72 = and_r(v62, v71);
									v73 = any(&v72);
									if v73 {
										v76 = lda_u64(v41, v72);
										v77 = cat_w(v69, R([vdupq_n_u32(0); 1]));
										v78 = fla((cx.fp as u64).wrapping_add(10240), 8);
										v79 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v72, a0, v76, v77, v78);
										v81 = bsl_r(v72, ceq_r(v79, splat(1u32 as u32)), v70);
										v84 = v81;
										break 'b19;
									} else {
										v84 = v70;
										break 'b19;
									}
								}
								v85 = v84;
								v86 = and_r(v62, v85);
								v87 = fla((cx.fp as u64).wrapping_add(10240), 8);
								v88 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
								v91 = and_r(v84, eq64(v88, a2));
								v92 = and_r(v62, v91);
								v93 = bsl_r(v92, splat(if true { u32::MAX } else { 0 }), v56);
								v94 = orr_r(v57, v92);
								v95 = bic_r(v62, v94);
								v96 = any(&v95);
								if v96 {
									v99 = bsl_r(v95, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v95, v99, v93, v94);
									continue 'l6;
								} else {
									(v49, v50) = (v94, v93);
									break 'b7;
								}
							} else {
								(v49, v50) = (v57, v56);
								break 'b7;
							}
						} else {
							(v49, v50) = (v57, v56);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v51 = bic_r(v4, v49);
			v52 = any(&v51);
			if v52 {
				(v104, v105, v106, v107) = (v51, splat(0u32 as u32), v49, v50);
				'l14: loop {
					'b22: {
						v108 = any(&v104);
						if v108 {
							v116 = lda_u32(add64(a1, splat64(52u64 as u64)), v104);
							v118 = clt_r(v105, v116);
							v119 = and_r(v104, v118);
							v120 = any(&v119);
							if v120 {
								'b28: {
									v127 = eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v105, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
									v128 = and_r(v119, v127);
									v129 = bic_r(v119, v128);
									v130 = bic_r(v129, v106);
									v131 = any(&v130);
									if v131 {
										v134 = i25053082972f322e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v130, a0, a1, v105);
										(v142, v143, v144, v145) = (v130, splat(0u32 as u32), v107, v106);
										'l27: loop {
											v146 = any(&v142);
											if v146 {
												v149 = clt_r(v143, v134);
												v150 = and_r(v142, v149);
												v151 = any(&v150);
												if v151 {
													v154 = fla((cx.fp as u64).wrapping_add(10240), 8);
													v155 = (words1(v143)[first(&v150) & 7] as u32);
													v156 = i32a4f5c809e6dc9d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v150, a0, a1, v105, v155, v154);
													v157 = ceq_r(v156, splat(1u32 as u32));
													v158 = v157;
													v159 = and_r(v150, v158);
													v160 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
													v163 = and_r(v157, eq64(v160, a2));
													v164 = and_r(v150, v163);
													v165 = bsl_r(v164, splat(if true { u32::MAX } else { 0 }), v144);
													v166 = orr_r(v145, v164);
													v167 = bic_r(v150, v166);
													v168 = any(&v167);
													if v168 {
														v172 = bsl_r(v167, add_r(v143, splat(1u32 as u32)), v143);
														(v142, v143, v144, v145) = (v167, v172, v165, v166);
														continue 'l27;
													} else {
														(v137, v138) = (v166, v165);
														break 'b28;
													}
												} else {
													(v137, v138) = (v145, v144);
													break 'b28;
												}
											} else {
												(v137, v138) = (v145, v144);
												break 'b28;
											}
										}
									} else {
										(v137, v138) = (v106, v107);
										break 'b28;
									}
								}
								v139 = bic_r(v119, v137);
								v140 = any(&v139);
								if v140 {
									v176 = bsl_r(v139, add_r(v105, splat(1u32 as u32)), v105);
									(v104, v105, v106, v107) = (v139, v176, v137, v138);
									continue 'l14;
								} else {
									(v110, v111) = (v137, v138);
									break 'b22;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b22;
							}
						} else {
							(v110, v111) = (v106, v107);
							break 'b22;
						}
					}
					v112 = bic_r(v51, v110);
					v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v111);
					v39 = v113;
					break 'b5;
				}
			} else {
				v39 = v50;
				break 'b5;
			}
		} else {
			v37 = ibadee85e2823eb6c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v19, v23, a2, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i157cf40358434b9a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: i64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v24: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, splat(0u32 as u32), splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, splat(a3 as u32));
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = i2773ee41aeafed2e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a1, a2, and_r((lo::<1, 2>(shrv64(splat64(v34 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v17), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)));
					v41 = (words1(v17)[first(&v29) & 7] as u32);
					v42 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a0, v41);
					v44 = ne64(v40, splat64(v42 as u64));
					v45 = and_r(v29, v44);
					v47 = lt64s(v40, splat64(v42 as u64));
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v51 = orr_r(v19, v45);
					v52 = bic_r(v29, v51);
					v53 = any(&v52);
					if v53 {
						v57 = bsl_r(v52, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v52, v57, v50, v51);
						continue 'l1;
					} else {
						(v22, v23) = (v51, v50);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15a284f35f84622d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
					v36 = i62f7bebf671c5782(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = iae91369ef1d1560d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15e19ed72c65fbfb(cx: Cx) {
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
	iec3a2e946289f420(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1620152a71caccf2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
	v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i898f5127b822d8c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v51 = fla((cx.fp as u64).wrapping_add(25696), 104);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(25696)) as *const u8, iota(0), 104);
	return bsl_r(v48, mul_r(mul_r(v50, v52), splat(6u32 as u32)), splat(0u32 as u32));
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16907b8bb346692d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v161: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v202: u32;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v213: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v198: R<1>;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u32;
	let mut v219: u32;
	let mut v224: u64;
	let mut v225: bool;
	let mut v234: u64;
	let mut v235: bool;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v345: u64;
	let mut v300: u32;
	let mut v304: R<1>;
	let mut v306: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v315: bool;
	let mut v332: R<1>;
	let mut v317: u32;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v328: R<1>;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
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
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = clt_r(v144, splat(v136 as u32));
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b23: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v144), splat(3u32 as u32))));
									v168 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v156, v165), 1);
									v171 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v168.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										v179 = v178;
										v180 = and_r(v174, v179);
										v181 = bic_r(v174, v179);
										v182 = and_r(v168, splat(268435455u32 as u32));
										v184 = bsl_r(v180, add_r(v145, v182), v145);
										v186 = bsl_r(v181, add_r(v146, v182), v146);
										v188 = bsl_r(v181, add_r(v147, splat(1u32 as u32)), v147);
										(v191, v192, v193) = (v184, v186, v188);
										break 'b23;
									} else {
										(v191, v192, v193) = (v145, v146, v147);
										break 'b23;
									}
								}
								v194 = bic_r(v156, v124);
								v195 = any(&v194);
								if v195 {
									v198 = bsl_r(v194, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147) = (v194, v198, v191, v192, v193);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v192, v191, v193);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v202 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v202 != 0u32)) {
								v213 = 0u32;
								break 'b28;
							} else {
								v208 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v208);
								v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v213 = v211;
								break 'b28;
							}
						}
						v214 = v76.wrapping_add(28u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v215);
						v218 = (((v216.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v219 = 4u32.wrapping_mul(v139);
						v224 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v213 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
						v225 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v224);
						if ((!v225)) {
							return ;
						} else {
							if v126 {
								v234 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v219 as u32), add_r(splat(v218 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v125) & 7] as u64);
								v235 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v234);
								if ((!v235)) {
									return ;
								} else {
									if v126 {
										v242 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v242);
										i8022ca29781da97b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v243, v136, v140, 3u32);
										v246 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										v248 = (((v214 as u64)) as *const u32).read_unaligned();
										v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v248);
										v251 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v251);
										(v255, v256, v257, v258) = (v125, splat(0u32 as u32), splat(v218 as u32), splat(v213 as u32));
										'l37: loop {
											'b42: {
												v259 = any(&v255);
												if v259 {
													v265 = clt_r(v256, splat(v136 as u32));
													v266 = and_r(v255, v265);
													v267 = any(&v266);
													if v267 {
														'b49: {
															v270 = v134.wrapping_add(324u64);
															v271 = (((v270 as u64)) as *const u32).read_unaligned();
															v275 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v271 as u32), v256), splat(3u32 as u32))));
															v278 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v266, v275), 1);
															v281 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v278.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
															v282 = and_r(v266, v281);
															v283 = bic_r(v266, v282);
															v284 = bic_r(v283, v124);
															v285 = any(&v284);
															if v285 {
																'b50: {
																	v288 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v284, v131, v134, v256, v140);
																	v289 = v288;
																	v290 = and_r(v284, v289);
																	v291 = bic_r(v284, v289);
																	v292 = any(&v290);
																	if v292 {
																		v300 = (((v270 as u64)) as *const u32).read_unaligned();
																		v304 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v300 as u32), v256), splat(3u32 as u32))));
																		v306 = add64(splat64(v134 as u64), cat_w(v304, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v304); stj_u32(v290, orr_r(splat(805306368u32 as u32), v257), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v311 = bsl_r(v290, add_r(v257, and_r(v278, splat(268435455u32 as u32))), v257);
																		v314 = v311;
																		break 'b50;
																	} else {
																		v314 = v257;
																		break 'b50;
																	}
																}
																v315 = any(&v291);
																if v315 {
																	v317 = (((v270 as u64)) as *const u32).read_unaligned();
																	v321 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v317 as u32), v256), splat(3u32 as u32))));
																	v323 = add64(splat64(v134 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
																	{ let i = words1(v321); stj_u32(v291, orr_r(splat(805306368u32 as u32), v258), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v328 = bsl_r(v291, add_r(v258, and_r(v278, splat(268435455u32 as u32))), v258);
																	(v295, v296) = (v314, v328);
																	break 'b49;
																} else {
																	(v295, v296) = (v314, v258);
																	break 'b49;
																}
															} else {
																(v295, v296) = (v257, v258);
																break 'b49;
															}
														}
														v297 = bic_r(v266, v124);
														v298 = any(&v297);
														if v298 {
															v332 = bsl_r(v297, add_r(v256, splat(1u32 as u32)), v256);
															(v255, v256, v257, v258) = (v297, v332, v295, v296);
															continue 'l37;
														} else {
															(v261, v262) = (v296, v295);
															break 'b42;
														}
													} else {
														(v261, v262) = (v258, v257);
														break 'b42;
													}
												} else {
													(v261, v262) = (v258, v257);
													break 'b42;
												}
											}
											if v126 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v261)[last(&v125)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v262)[last(&v125)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v343 = v252.wrapping_add(336u64);
												v344 = cat_w(v152, R([vdupq_n_u32(0); 1]));
												v345 = (((v343 as u64)) as *const u64).read_unaligned();
												(((v343 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v345 as u64), v344))[last(&v125)] as u64));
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

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16a5691501469292(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = lda_u64(a0, v1);
	{ let i = words1(iota(0)); stj_u64(v1, v8, |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v1);
	v15 = ia407fd122ba3e7b6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = lda_u64(v11, v1);
	v19 = lda_u64(v11, v1);
	v20 = i2a806cc7cd8d984c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words1(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16b15e76791a261e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, false);
		v13 = fla((cx.fp as u64).wrapping_add(46080), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46080), &v3, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(29184), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29184), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v27);
		v29 = ld_u64(((cx.fp as u64).wrapping_add(21248)) as *const u8, iota(0), 64);
		v30 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v31 = add64(v29, splat64(12u64 as u64));
		v32 = lda_u32(v31, v3);
		v34 = cge_r(v32, v30);
		v35 = and_r(v3, v34);
		v36 = bic_r(v3, v35);
		v37 = any(&v36);
		if v37 {
			v39 = mul_r(splat(16u32 as u32), v32);
			sta_u32(v31, v36, v39);
			v41 = add64(v29, splat64(16u64 as u64));
			v42 = lda_u32(v41, v36);
			sta_u32(v41, v36, eor_r(v42, splat(1u32 as u32)));
			v46 = bsl_r(v36, clt_r(v39, v30), splat(if false { u32::MAX } else { 0 }));
			v49 = v46;
			break 'b3;
		} else {
			v49 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v49;
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i175d3a475b5ea721(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v9: R<1>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: u64;
	let mut v54: i64;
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
	let mut v80: bool;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: i64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: i64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v110: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: i64;
	let mut v122: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v131: i64;
	let mut v132: bool;
	let mut v136: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v179: u64;
	let mut v180: bool;
	let mut v182: u64;
	let mut v192: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v206: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v204: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v224: u64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v244: u64;
	let mut v245: u64;
	let mut v246: u64;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: u64;
	let mut v255: u64;
	let mut v256: u64;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: u64;
	let mut v264: u64;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: u64;
	let mut v271: u64;
	let mut v273: u64;
	let mut v274: u64;
	let mut v276: u64;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 88);
		v42 = (cx.fp as u64).wrapping_add(3160);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		(((v42 as u64)) as *mut u8).write_unaligned((v48 as u8));
		v50 = v40.wrapping_add(96u64);
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64).wrapping_add(24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64).wrapping_add(24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64).wrapping_add(24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64).wrapping_add(24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64).wrapping_add(24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64).wrapping_add(24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64).wrapping_add(24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64).wrapping_add(24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64).wrapping_add(24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64).wrapping_add(24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v55 as u64) as *const u8, (v75 as u64) as *mut u8, 64);
	v77 = (cx.fp as u64).wrapping_add(11008);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 64);
	core::ptr::copy((v77 as u64) as *const u8, (v50 as u64) as *mut u8, 64);
	v80 = ((((v42 as u64)) as *const u8).read_unaligned() != 0);
	if v80 {
		v82 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v82 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v85 = (cx.fp as u64).wrapping_add(13312);
			v86 = a0.wrapping_add(56u64);
			v87 = (cx.fp as u64).wrapping_add(23552);
			core::ptr::copy((v86 as u64) as *const u8, (v87 as u64) as *mut u8, 16);
			v89 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v30 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
			v91 = (cx.fp as u64).wrapping_add(24576);
			v92 = (((v87 as u64)) as *const u64).read_unaligned();
			v93 = (((v89 as u64)) as *const u64).read_unaligned();
			(((v91 as u64)) as *mut u64).write_unaligned(v92.wrapping_sub(v93));
			v96 = (cx.fp as u64).wrapping_add(24584);
			v97 = (cx.fp as u64).wrapping_add(23560);
			v98 = (((v97 as u64)) as *const i64).read_unaligned();
			v99 = (v98 as u64);
			v100 = (cx.fp as u64).wrapping_add(24072);
			v101 = (((v100 as u64)) as *const i64).read_unaligned();
			v103 = v99.wrapping_sub(((v101 as u64)));
			v104 = (((v87 as u64)) as *const u64).read_unaligned();
			v105 = (((v89 as u64)) as *const u64).read_unaligned();
			if ((v104 < v105)) {
				v110 = 1u32;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v96 as u64)) as *mut i64).write_unaligned(((v103.wrapping_sub(((v110 as u64))) as i64)));
			v115 = (cx.fp as u64).wrapping_add(25088);
			core::ptr::copy((v91 as u64) as *const u8, (v115 as u64) as *mut u8, 16);
			v117 = (cx.fp as u64).wrapping_add(13824);
			core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 16);
			core::ptr::copy((v117 as u64) as *const u8, (v85 as u64) as *mut u8, 16);
			v120 = (v31 as i64);
			v122 = (v120.wrapping_shr((63i64 as i64) as u32) == v33);
			v123 = (cx.fp as u64).wrapping_add(3304);
			v124 = (!0u64);
			(((v123 as u64)) as *mut u64).write_unaligned(v124);
			v126 = (cx.fp as u64).wrapping_add(3248);
			(((v126 as u64)) as *mut u32).write_unaligned(64u32);
			v128 = (cx.fp as u64).wrapping_add(3256);
			(((v128 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v130 = (cx.fp as u64).wrapping_add(13320);
			v131 = (((v130 as u64)) as *const i64).read_unaligned();
			v132 = (v131 == (0i64 as i64));
			if v132 {
				v136 = v122;
				break 'b14;
			} else {
				v136 = v132;
				break 'b14;
			}
		}
		'b17: {
			v137 = splat(if v136 { u32::MAX } else { 0 });
			v138 = and_r(v9, v137);
			v139 = any(&v138);
			if v139 {
				v141 = (((v85 as u64)) as *const u64).read_unaligned();
				v142 = (v141.leading_zeros() as u64);
				(((v126 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v142 as u32))));
				v146 = (v26 as u64);
				v147 = (((v126 as u64)) as *const u32).read_unaligned();
				(((v123 as u64)) as *mut u64).write_unaligned(v146.wrapping_mul(((v147 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
				(((v128 as u64)) as *mut i64).write_unaligned(v120);
				break 'b17;
			} else {
				break 'b17;
			}
		}
		'b20: {
			v157 = (cx.fp as u64).wrapping_add(3232);
			v158 = (v29 as u64);
			v159 = (v27 as u64);
			v161 = (v158.wrapping_sub(v159).leading_zeros() as u64);
			(((v157 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v161 as u32))));
			v165 = (cx.fp as u64).wrapping_add(3264);
			v166 = (v26 as u64);
			v167 = (((v157 as u64)) as *const u32).read_unaligned();
			(((v165 as u64)) as *mut u64).write_unaligned(v166.wrapping_mul(((v167 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v174 = (cx.fp as u64).wrapping_add(3236);
			v175 = (v166.leading_zeros() as u64);
			(((v174 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v175 as u32))));
			v179 = (cx.fp as u64).wrapping_add(3272);
			v180 = (v35 > a1);
			if v180 {
				v182 = v124.checked_div(4u64).unwrap_or(0);
				v192 = v182;
				break 'b20;
			} else {
				v184 = (v35 as u64);
				v185 = (((v157 as u64)) as *const u32).read_unaligned();
				v190 = v184.wrapping_mul(((v185 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v192 = v190;
				break 'b20;
			}
		}
		'b23: {
			(((v179 as u64)) as *mut u64).write_unaligned(v192);
			v194 = (cx.fp as u64).wrapping_add(3280);
			if v180 {
				v196 = v124.checked_div(4u64).unwrap_or(0);
				v206 = v196;
				break 'b23;
			} else {
				v198 = (v35 as u64);
				v199 = (((v174 as u64)) as *const u32).read_unaligned();
				v204 = v198.wrapping_mul(((v199 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v206 = v204;
				break 'b23;
			}
		}
		'b26: {
			(((v194 as u64)) as *mut u64).write_unaligned(v206);
			v210 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v211 = (cx.fp as u64).wrapping_add(3240);
			v214 = ((((v37 as u64)).wrapping_sub(v159)).leading_zeros() as u64);
			(((v211 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v214 as u32))));
			v218 = (cx.fp as u64).wrapping_add(3244);
			v219 = (v39.leading_zeros() as u64);
			(((v218 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v219 as u32)))));
			v224 = (cx.fp as u64).wrapping_add(3288);
			(((v224 as u64)) as *mut u64).write_unaligned(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v228 = (cx.fp as u64).wrapping_add(3296);
			v229 = (v210 as u64);
			v230 = (((v211 as u64)) as *const u32).read_unaligned();
			v235 = v229.wrapping_mul(((v230 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v236 = (((v218 as u64)) as *const u32).read_unaligned();
			(((v228 as u64)) as *mut u64).write_unaligned(v235.wrapping_add(v229.wrapping_mul(((v236 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v244 = (((v165 as u64)) as *const u64).read_unaligned();
			v245 = (((v179 as u64)) as *const u64).read_unaligned();
			v246 = (((v194 as u64)) as *const u64).read_unaligned();
			if ((v245.wrapping_add(v246) < v244)) {
				v250 = (((v179 as u64)) as *const u64).read_unaligned();
				v251 = (((v194 as u64)) as *const u64).read_unaligned();
				v252 = v250.wrapping_add(v251);
				v255 = v252;
				break 'b26;
			} else {
				v255 = v244;
				break 'b26;
			}
		}
		v256 = (((v123 as u64)) as *const u64).read_unaligned();
		v258 = splat(if ((v256 < v255)) { u32::MAX } else { 0 });
		v259 = and_r(v9, v258);
		v260 = bic_r(v9, v258);
		v261 = (((base_on(&v259, (v123 as u64)) as u64)) as *const u64).read_unaligned();
		v262 = if any(&v260) { v255 } else { v261 };
		v263 = (((v224 as u64)) as *const u64).read_unaligned();
		v264 = (((v228 as u64)) as *const u64).read_unaligned();
		v267 = splat(if ((v263.wrapping_add(v264) < v262)) { u32::MAX } else { 0 });
		v268 = and_r(v9, v267);
		v269 = bic_r(v9, v267);
		v270 = (((base_on(&v268, (v224 as u64)) as u64)) as *const u64).read_unaligned();
		v271 = (((base_on(&v268, (v228 as u64)) as u64)) as *const u64).read_unaligned();
		v273 = if any(&v269) { v262 } else { v270.wrapping_add(v271) };
		v274 = (cx.fp as u64).wrapping_add(3312);
		(((v274 as u64)) as *mut u64).write_unaligned(v273);
		v276 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v276 as u64) as *mut u8, 248);
		return ;
	}
}

/// `wave_retract_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17d70da32f6195ed(cx: Cx) {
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
	ic6fe05b590cd5c9e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1853cc8236dbc792(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a3;
				v21 = and_r(v1, v20);
				v22 = lda_u32(a1, v21);
				v25 = and_r(a3, ceq_r(v22, splat(0u32 as u32)));
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v35 = lda_u32(add64(a1, splat64(16u64 as u64)), v26);
					v37 = ie6a3059b97ea9a05(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = bsl_w(v27, splat64((0i64 as i64) as u64), v40);
			v32 = v41;
			break 'b5;
		} else {
			v30 = ia924fd78b72f0c03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `rx_class`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18673946309031a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v70: bool;
	v3 = k;
	v13 = (l64(a0)[first(&v3) & 7] as u64);
	v15 = eq64(a0, splat64(v13 as u64));
	v16 = bic_r(v3, v15);
	v17 = any(&v16);
	if v17 {
		'b5: {
			v20 = ceq_r(a1, splat(92u32 as u32));
			v21 = and_r(v3, v20);
			v22 = bic_r(v3, v20);
			v23 = any(&v21);
			if v23 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v21, splat(10u32 as u32));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v31 = any(&v22);
		if v31 {
			'b10: {
				v34 = ceq_r(a1, splat(91u32 as u32));
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v40 = add64(a0, splat64(44u64 as u64));
					v41 = lda_u32(v40, v35);
					sta_u32(v40, v35, add_r(v41, splat(1u32 as u32)));
					sta_u32(add64(a0, splat64(40u64 as u64)), v35, splat(7u32 as u32));
					break 'b10;
				} else {
					break 'b10;
				}
			}
			v48 = any(&v36);
			if v48 {
				'b15: {
					v51 = ceq_r(a1, splat(93u32 as u32));
					v52 = and_r(v36, v51);
					v53 = bic_r(v36, v51);
					v54 = any(&v52);
					if v54 {
						v57 = add64(a0, splat64(44u64 as u64));
						v58 = lda_u32(v57, v52);
						sta_u32(v57, v52, sub_r(v58, splat(1u32 as u32)));
						v61 = add64(a0, splat64(40u64 as u64));
						v62 = lda_u32(v57, v52);
						v64 = ceq_r(v62, splat(0u32 as u32));
						v65 = bic_r(v52, v64);
						sta_u32(v61, v52, bsl_r(v65, splat(9u32 as u32), splat(0u32 as u32)));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v70 = any(&v53);
				if v70 {
					sta_u32(add64(a0, splat64(40u64 as u64)), v53, splat(9u32 as u32));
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
		i5df5af6b4f37087c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1);
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1875e4bf43c75ef1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v14: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, a1, splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v24 = fla((cx.fp as u64).wrapping_add(8960), 80);
					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v19, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v19, 80);
					v29 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v30 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v32 = cge_r(a2, v30);
					v33 = and_r(v19, v32);
					v34 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v35 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v37 = clt_r(a2, v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v44 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `refs_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18d9c0e5e35b8ad2(cx: Cx) {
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
	i575332e970d4e46a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18edf1f437dfcc6c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v161: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v162: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u64;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v23 = (l64(a0)[first(&v2) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a3)[first(&v2) & 7] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = add64(a0, splat64(184u64 as u64));
				v35 = lda_u64(v34, v2);
				v36 = add64(a0, splat64(176u64 as u64));
				v37 = lda_u64(v36, v2);
				v41 = lda_u32(add64(v37, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v42 = i12db7c124e0f3a5f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v35, v41);
				v43 = lda_u64(v36, v2);
				v47 = lda_u32(add64(v43, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v49 = and_r(R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v50 = fla((cx.fp as u64).wrapping_add(11008), 288);
				v51 = lda_u64(v36, v2);
				v52 = lda_u64(v34, v2);
				v53 = add64(a0, splat64(192u64 as u64));
				v54 = lda_u64(v53, v2);
				v55 = add64(a0, splat64(200u64 as u64));
				v56 = lda_u32(v55, v2);
				v57 = add64(a0, splat64(208u64 as u64));
				v58 = lda_u64(v36, v2);
				v60 = cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]));
				v62 = lda_u32(add64(v58, v60), v2);
				v63 = fla((cx.fp as u64).wrapping_add(20224), 288);
				v64 = (l64(v51)[first(&v2) & 7] as u64);
				v66 = eq64(v51, splat64(v64 as u64));
				v67 = bic_r(v2, v66);
				v68 = orr_r(v26, v67);
				v69 = (l64(v52)[first(&v2) & 7] as u64);
				v71 = eq64(v52, splat64(v69 as u64));
				v72 = bic_r(v2, v71);
				v73 = orr_r(v68, v72);
				v74 = (l64(v54)[first(&v2) & 7] as u64);
				v76 = eq64(v54, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = orr_r(v73, v77);
				v79 = (l64(v57)[first(&v2) & 7] as u64);
				v81 = eq64(v57, splat64(v79 as u64));
				v82 = bic_r(v2, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					i94da69377466ab79(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, a0, v51, v52, v54, v56, v57, v62, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v91 = fla((cx.fp as u64).wrapping_add(83456), 288);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(83456), &v2, 288);
					break 'b6;
				} else {
					i552d255f7013982a(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v23, v64, v69, v74, v56, v79, v62, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v95 = fla((cx.fp as u64).wrapping_add(83456), 288);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(83456), &v2, 288);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(20224), &v2, 288);
			v99 = lda_u64(v53, v2);
			v100 = lda_u64(v53, v2);
			v101 = lda_u32(v55, v2);
			v103 = lda_u32(add64(v100, splat64(324u64 as u64)), v2);
			v110 = lda_u32(add64(v99, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v103, v101), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v112 = i5ad7be2a598208ee(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v50, v42, v49, v110);
			v114 = ceq_r(v112, splat(4294967295u32 as u32));
			v115 = and_r(v2, v114);
			v116 = bic_r(v2, v115);
			v117 = any(&v116);
			if v117 {
				v119 = ceq_r(v49, splat(4u32 as u32));
				v120 = lda_u64(v34, v116);
				v127 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v116);
				v130 = and_r(v119, ceq_r(v127, splat(4294967295u32 as u32)));
				v131 = and_r(v116, v130);
				v132 = orr_r(v115, v131);
				v133 = bic_r(v116, v132);
				v134 = any(&v133);
				if v134 {
					'b13: {
						v137 = v119;
						v138 = and_r(v133, v137);
						v139 = bic_r(v133, v137);
						v140 = any(&v138);
						if v140 {
							v143 = i3bb8809bbe597561(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v138, a0, v127);
							v146 = v143;
							break 'b13;
						} else {
							v146 = splat(v22 as u32);
							break 'b13;
						}
					}
					v147 = bsl_r(v139, splat(0u32 as u32), v146);
					v148 = fla((cx.fp as u64).wrapping_add(30464), 368);
					v149 = fla((cx.fp as u64).wrapping_add(42240), 368);
					ibeba08aba06e23ae(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v133, v50, a2, v42, v112);
					v151 = fla((cx.fp as u64).wrapping_add(98816), 368);
					cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(98816), &v133, 368);
					cpyb((cx.fp as u64).wrapping_add(30464), (cx.fp as u64).wrapping_add(42240), &v133, 368);
					v154 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v133, v148);
					(v156, v157, v158) = (v133, v154, splat(0u32 as u32));
					'l14: loop {
						'b19: {
							v159 = any(&v156);
							if v159 {
								v165 = cne_r(v157, splat(4294967295u32 as u32));
								v166 = and_r(v156, v165);
								v167 = any(&v166);
								if v167 {
									'b24: {
										v170 = and_r(v166, v137);
										v171 = any(&v170);
										if v171 {
											'b25: {
												v174 = cge_r(v157, v147);
												v175 = v174;
												v176 = bic_r(v170, v175);
												v177 = any(&v176);
												if v177 {
													v187 = id8542f160ffc7613(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v176, a0, v127, v157);
													v189 = bsl_r(v176, ceq_r(v187, R([vdupq_n_u32(0); 1])), v174);
													v192 = v189;
													break 'b25;
												} else {
													v192 = v174;
													break 'b25;
												}
											}
											v193 = bsl_r(v170, v192, v119);
											v180 = v193;
											break 'b24;
										} else {
											v180 = v119;
											break 'b24;
										}
									}
									'b30: {
										v181 = v180;
										v182 = and_r(v166, v181);
										v183 = bic_r(v166, v182);
										v184 = bic_r(v183, v132);
										v185 = any(&v184);
										if v185 {
											v195 = ib5354c84961fa4f2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v184, v50, a2, v42, v112, v157);
											v197 = ceq_r(v195, R([vdupq_n_u32(0); 1]));
											v198 = and_r(v184, v197);
											v199 = orr_r(v182, v198);
											v200 = bic_r(v184, v199);
											v201 = bic_r(v200, v132);
											v202 = any(&v201);
											if v202 {
												'b35: {
													v209 = lda_u64(v36, v201);
													v210 = lda_u64(v34, v201);
													v211 = lda_u64(v53, v201);
													v212 = lda_u32(v55, v201);
													v213 = lda_u64(v36, v201);
													v215 = lda_u32(add64(v213, v60), v201);
													v216 = fla((cx.fp as u64).wrapping_add(54272), 288);
													v217 = (l64(a0)[first(&v201) & 7] as u64);
													v219 = eq64(a0, splat64(v217 as u64));
													v220 = bic_r(v201, v219);
													v221 = (l64(v209)[first(&v201) & 7] as u64);
													v223 = eq64(v209, splat64(v221 as u64));
													v224 = bic_r(v201, v223);
													v225 = orr_r(v220, v224);
													v226 = (l64(v210)[first(&v201) & 7] as u64);
													v228 = eq64(v210, splat64(v226 as u64));
													v229 = bic_r(v201, v228);
													v230 = orr_r(v225, v229);
													v231 = (l64(v211)[first(&v201) & 7] as u64);
													v233 = eq64(v211, splat64(v231 as u64));
													v234 = bic_r(v201, v233);
													v235 = orr_r(v230, v234);
													v236 = (l64(v57)[first(&v201) & 7] as u64);
													v238 = eq64(v57, splat64(v236 as u64));
													v239 = bic_r(v201, v238);
													v240 = orr_r(v235, v239);
													v241 = any(&v240);
													if v241 {
														i94da69377466ab79(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v201, a0, v209, v210, v211, v212, v57, splat(4294967295u32 as u32), a2, v42, v112, v157, v215);
														v245 = fla((cx.fp as u64).wrapping_add(83456), 288);
														cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(83456), &v201, 288);
														break 'b35;
													} else {
														ia3b243b5f7b707b4(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v201, v217, v221, v226, v231, v212, v236, 4294967295u32, a2, v42, v112, v157, v215);
														v249 = fla((cx.fp as u64).wrapping_add(83456), 288);
														cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(83456), &v201, 288);
														break 'b35;
													}
												}
												v253 = icb85680431429d3a(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v201, v216, a1, false, a3, add_r(a4, v158));
												v255 = bsl_r(v201, add_r(v158, v253), v158);
												v205 = v255;
												break 'b30;
											} else {
												v205 = v158;
												break 'b30;
											}
										} else {
											v205 = v158;
											break 'b30;
										}
									}
									v206 = bic_r(v166, v132);
									v207 = any(&v206);
									if v207 {
										v257 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v206, v148);
										v258 = bsl_r(v206, v257, v157);
										(v156, v157, v158) = (v206, v258, v205);
										continue 'l14;
									} else {
										v161 = v205;
										break 'b19;
									}
								} else {
									v161 = v158;
									break 'b19;
								}
							} else {
								v161 = v158;
								break 'b19;
							}
						}
						v162 = bsl_r(v133, v161, splat(0u32 as u32));
						v88 = v162;
						break 'b5;
					}
				} else {
					v88 = splat(0u32 as u32);
					break 'b5;
				}
			} else {
				v88 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v86 = i0560010ad1bc1778(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, a1, a2, v27, a4);
			v88 = v86;
			break 'b5;
		}
	}
	return v88;
}

