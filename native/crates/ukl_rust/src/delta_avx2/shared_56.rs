//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_group_emit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib98a119ea7770c7c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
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
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v121: u64;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v107: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v139: R<1>;
	let mut v150: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v168: R<1>;
	let mut v159: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v163: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v331: bool;
	let mut v202: u32;
	let mut v205: bool;
	let mut v336: bool;
	let mut v518: u64;
	let mut v522: u64;
	let mut v520: u64;
	let mut v209: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v231: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v338: R<1>;
	let mut v219: u64;
	let mut v222: u64;
	let mut v224: i64;
	let mut v225: i64;
	let mut v228: u64;
	let mut v347: u64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v339: u32;
	let mut v526: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v237: u32;
	let mut v241: i64;
	let mut v242: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v531: bool;
	let mut v247: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v290: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v533: R<1>;
	let mut v257: u32;
	let mut v261: u32;
	let mut v293: R<1>;
	let mut v325: R<1>;
	let mut v383: u64;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v534: u32;
	let mut v265: u64;
	let mut v273: u32;
	let mut v295: R<1>;
	let mut v296: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v297: u64;
	let mut v300: u64;
	let mut v302: i64;
	let mut v303: i64;
	let mut v307: R<1>;
	let mut v309: i64;
	let mut v311: R<1>;
	let mut v388: u32;
	let mut v391: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v317: u32;
	let mut v396: u64;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: u64;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v423: R<1>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v574: i64;
	let mut v575: i64;
	let mut v579: R<1>;
	let mut v570: u64;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v436: R<1>;
	let mut v582: u32;
	let mut v583: u64;
	let mut v586: u32;
	let mut v446: bool;
	let mut v437: R<1>;
	let mut v438: R<2>;
	let mut v584: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v448: R<1>;
	let mut v490: R<1>;
	let mut v590: u64;
	let mut v599: i64;
	let mut v600: i64;
	let mut v603: u64;
	let mut v607: u32;
	let mut v459: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v613: u32;
	let mut v614: u64;
	let mut v610: u32;
	let mut v611: R<1>;
	let mut v463: R<2>;
	let mut v469: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v615: u32;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v471: R<1>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v619: u64;
	let mut v481: R<1>;
	let mut v472: R<1>;
	let mut v510: u32;
	let mut v485: R<2>;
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
			v78 = i3d4a81fab1a80d0e(cx, fp.wrapping_add(5120), v65, a1, v76, v77);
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
				v125 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v121 as u64))) as *const u32, v112.0[r], v115.0[r]) }]);
				v126 = sx64(v125);
				v127 = shl64(v126, ((1i64 as i64) as u32) % 64);
				v130 = eor_r(v127, sar64(v126, ((63i64 as i64) as u32) % 64));
				v133 = v130;
				break 'b30;
			} else {
				v133 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v134 = bsl_w(v116, splat64(0u64 as u64), v133);
			v135 = fla((fp as u64).wrapping_add(2816), 8);
			if v117 {
				(v147, v148, v149) = (v115, v134, splat(1u32 as u32));
				'l33: loop {
					v150 = any(&v147);
					if v150 {
						v153 = ge64(v148, splat64(128u64 as u64));
						v154 = and_r(v147, v153);
						v155 = any(&v154);
						if v155 {
							v159 = bsl_r(v154, add_r(v149, splat(1u32 as u32)), v149);
							if v155 {
								v163 = bsl_w(v154, shr64(v148, (7u64 as u32) % 64), v148);
								(v147, v148, v149) = (v154, v163, v159);
								continue 'l33;
							} else {
								v139 = v159;
								break 'b34;
							}
						} else {
							v139 = v149;
							break 'b34;
						}
					} else {
						v139 = v149;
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
			v141 = fla((fp as u64).wrapping_add(3072), 8);
			i75b5a0e5c2315c4b(cx, fp.wrapping_add(5120), v9, v140, a3, a4, a5);
			v143 = fla((fp as u64).wrapping_add(8192), 8);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(8192), &v9, 8);
			cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v168 = v113;
				break 'b41;
			} else {
				v168 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v169 = v168;
			v170 = and_r(v9, v169);
			v171 = any(&v170);
			if v171 {
				v173 = add_r(splat(a2 as u32), v111);
				v174 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v176 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v170, a1, add_r(v173, v174), v134);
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
								v225 = v224.wrapping_shl((1i64 as i64) as u32);
								v228 = (((v225 ^ v224.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v228 >= 128u64)) {
									(v235, v236) = (1u32, v228);
									'l92: loop {
										v237 = v235.wrapping_add(1u32);
										if v182 {
											v247 = v236.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v247 >= 128u64)) {
													(v235, v236) = (v237, v247);
													continue 'l92;
												} else {
													v239 = v237;
													break 'b93;
												}
											} else {
												v239 = v237;
												break 'b93;
											}
										} else {
											v239 = v237;
											break 'b93;
										}
									}
								} else {
									v239 = 1u32;
									break 'b93;
								}
							}
							'b110: {
								v241 = (((v222.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v242 = (v241 as u64);
								if ((v242 >= 128u64)) {
									(v255, v256) = (1u32, v242);
									'l109: loop {
										v257 = v255.wrapping_add(1u32);
										if v182 {
											v265 = v256.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v265 >= 128u64)) {
													(v255, v256) = (v257, v265);
													continue 'l109;
												} else {
													v259 = v257;
													break 'b110;
												}
											} else {
												v259 = v257;
												break 'b110;
											}
										} else {
											v259 = v257;
											break 'b110;
										}
									}
								} else {
									v259 = 1u32;
									break 'b110;
								}
							}
							v261 = v218.wrapping_add(v239.wrapping_add(v259));
							if v182 {
								v273 = v217.wrapping_add(1u32);
								if v182 {
									if ((v273 < v194)) {
										(v217, v218) = (v273, v261);
										continue 'l74;
									} else {
										v231 = v261;
										break 'b75;
									}
								} else {
									v231 = v261;
									break 'b75;
								}
							} else {
								v231 = v261;
								break 'b75;
							}
						}
					} else {
						v231 = v204;
						break 'b75;
					}
				}
				'b94: {
					if v48 {
						v281 = ceq_r(a3, splat(0u32 as u32));
						v284 = v281;
						break 'b94;
					} else {
						v284 = splat(if v48 { u32::MAX } else { 0 });
						break 'b94;
					}
				}
				'b113: {
					v285 = v284;
					v286 = and_r(v9, v285);
					v287 = any(&v286);
					if v287 {
						v290 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v286, a1, add_r(splat(a2 as u32), v181), v195);
						if v287 {
							if v205 {
								(v295, v296) = (v290, 0u32);
								'l137: loop {
									v297 = a0.wrapping_add(1360u64);
									v300 = v297.wrapping_add((((v296 as u64)).wrapping_mul(16u64)));
									v302 = (((v300.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v303 = v302.wrapping_shl((1i64 as i64) as u32);
									v307 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v286, a1, v295, splat64(((((v303 ^ v302.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64));
									v309 = (((v300.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v311 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v286, a1, v307, splat64(((v309 as u64)) as u64));
									if v287 {
										v317 = v296.wrapping_add(1u32);
										if v287 {
											if ((v317 < v194)) {
												(v295, v296) = (v311, v317);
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
				v293 = add_r(v181, splat(v231 as u32));
				v325 = v293;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v328 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v329 = (v328 as u32);
					(v333, v334, v335) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v336 = any(&v333);
							if v336 {
								v342 = clt_r(v334, splat(v329 as u32));
								v343 = and_r(v333, v342);
								v344 = any(&v343);
								if v344 {
									v347 = a0.wrapping_add(18768u64);
									v350 = add64(splat64(v347 as u64), mul64(cat_w(v334, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v352 = ld_u64((0u64.wrapping_add((v347 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v343, v334), 16);
									v353 = ne64(v352, splat64((-1i64 as i64) as u64));
									v354 = v353;
									v355 = and_r(v343, v354);
									v357 = ld_u64(base_on(&v355, 0u64.wrapping_add((v347 as u64)).wrapping_add(8u64)), ix_on(v355, v334), 16);
									v360 = and_r(v353, lt64s(splat64((0i64 as i64) as u64), v357));
									v361 = bic_r(v343, v360);
									v364 = bsl_r(v343, add_r(v335, bsl_r(v361, splat(0u32 as u32), splat(1u32 as u32))), v335);
									if v344 {
										v367 = add_r(v334, splat(a4 as u32));
										(v333, v334, v335) = (v343, v367, v364);
										continue 'l62;
									} else {
										v338 = v364;
										break 'b78;
									}
								} else {
									v338 = v335;
									break 'b78;
								}
							} else {
								v338 = v335;
								break 'b78;
							}
						}
						'b95: {
							v339 = i8e40625a592b06d0(cx, fp.wrapping_add(5120), v9, v338, a3, a4, a5);
							if v48 {
								v370 = ceq_r(a3, splat(0u32 as u32));
								v373 = v370;
								break 'b95;
							} else {
								v373 = splat(if v48 { u32::MAX } else { 0 });
								break 'b95;
							}
						}
						'b114: {
							v374 = v373;
							v375 = and_r(v9, v374);
							v376 = any(&v375);
							if v376 {
								v378 = add_r(splat(a2 as u32), v181);
								v380 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v375, a1, v378, ((v339 as u64)));
								break 'b114;
							} else {
								break 'b114;
							}
						}
						'b139: {
							v383 = (v339 as u64);
							if ((v383 >= 128u64)) {
								(v386, v387) = (1u32, v383);
								'l138: loop {
									v388 = v386.wrapping_add(1u32);
									if v182 {
										v396 = v387.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v396 >= 128u64)) {
												(v386, v387) = (v388, v396);
												continue 'l138;
											} else {
												v390 = v388;
												break 'b139;
											}
										} else {
											v390 = v388;
											break 'b139;
										}
									} else {
										v390 = v388;
										break 'b139;
									}
								}
							} else {
								v390 = 1u32;
								break 'b139;
							}
						}
						v391 = add_r(v181, splat(v390 as u32));
						if ((0u32 < v329)) {
							(v404, v405) = (0u32, v391);
							'l157: loop {
								'b170: {
									v406 = add_r(splat(v404 as u32), a3);
									v407 = clt_r(v406, splat(v329 as u32));
									v408 = v407;
									v409 = and_r(v9, v408);
									v410 = a0.wrapping_add(18768u64);
									v413 = add64(splat64(v410 as u64), mul64(cat_w(v406, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v414 = add64(v413, splat64(0u64 as u64));
									v415 = ld_u64(base_on(&v409, 0u64.wrapping_add((v410 as u64)).wrapping_add(0u64)), ix_on(v409, v406), 16);
									v417 = and_r(v407, ne64(v415, splat64((-1i64 as i64) as u64)));
									v418 = v417;
									v419 = and_r(v9, v418);
									v420 = add64(v413, splat64(8u64 as u64));
									v421 = ld_u64(base_on(&v419, 0u64.wrapping_add((v410 as u64)).wrapping_add(8u64)), ix_on(v419, v406), 16);
									v423 = and_r(v417, lt64s(splat64((0i64 as i64) as u64), v421));
									v424 = fla((fp as u64).wrapping_add(3840), 8);
									v425 = v423;
									v426 = and_r(v9, v425);
									v427 = bic_r(v9, v425);
									v428 = any(&v426);
									if v428 {
										v432 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v426, v406), 16);
										v433 = v432;
										(v443, v444, v445) = (v426, v433, splat(1u32 as u32));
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
											v449 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v426, v406), 16);
											v450 = v449;
											(v466, v467, v468) = (v426, v450, splat(1u32 as u32));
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
												v436 = v472;
												break 'b170;
											}
										}
									} else {
										v436 = splat(v25 as u32);
										break 'b170;
									}
								}
								'b184: {
									v437 = bsl_r(v427, splat(0u32 as u32), v436);
									v438 = fla((fp as u64).wrapping_add(4096), 8);
									i75b5a0e5c2315c4b(cx, fp.wrapping_add(5120), v9, v437, a3, a4, a5);
									cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v9, 8);
									cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(4096), &v9, 8);
									if v48 {
										v490 = v423;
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
										v495 = add_r(splat(a2 as u32), v405);
										v496 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
										v497 = add_r(v495, v496);
										v498 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v492, v406), 16);
										v500 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v492, a1, v497, v498);
										v501 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v492, v406), 16);
										v503 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v492, a1, v500, v501);
										break 'b200;
									} else {
										break 'b200;
									}
								}
								v506 = fla((fp as u64).wrapping_add(3844), 8);
								v507 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
								v508 = add_r(v405, v507);
								if v182 {
									v510 = v404.wrapping_add(a4);
									if v182 {
										if ((v510 < v329)) {
											(v404, v405) = (v510, v508);
											continue 'l157;
										} else {
											v325 = v508;
											break 'b126;
										}
									} else {
										v325 = v508;
										break 'b126;
									}
								} else {
									v325 = v508;
									break 'b126;
								}
							}
						} else {
							v325 = v391;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v331 = (v37 == 1u32);
						if v331 {
							v518 = a0.wrapping_add(2384u64);
							v522 = v518;
							break 'b71;
						} else {
							v520 = a0.wrapping_add(51536u64);
							v522 = v520;
							break 'b71;
						}
					}
					'b91: {
						if v331 {
							v526 = 4096u32;
							break 'b91;
						} else {
							v526 = 8192u32;
							break 'b91;
						}
					}
					(v528, v529, v530) = (v9, a3, splat(0u32 as u32));
					'l96: loop {
						'b117: {
							v531 = any(&v528);
							if v531 {
								v537 = clt_r(v529, splat(v526 as u32));
								v538 = and_r(v528, v537);
								v539 = any(&v538);
								if v539 {
									v545 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v522 as u64))) as *const u32, v529.0[r], v538.0[r]) }]);
									v547 = cne_r(v545, splat(0u32 as u32));
									v548 = bic_r(v538, v547);
									v551 = bsl_r(v538, add_r(v530, bsl_r(v548, splat(0u32 as u32), splat(1u32 as u32))), v530);
									if v539 {
										v554 = add_r(v529, splat(a4 as u32));
										(v528, v529, v530) = (v538, v554, v551);
										continue 'l96;
									} else {
										v533 = v551;
										break 'b117;
									}
								} else {
									v533 = v530;
									break 'b117;
								}
							} else {
								v533 = v530;
								break 'b117;
							}
						}
						'b140: {
							v534 = i8e40625a592b06d0(cx, fp.wrapping_add(5120), v9, v533, a3, a4, a5);
							if v48 {
								v557 = ceq_r(a3, splat(0u32 as u32));
								v560 = v557;
								break 'b140;
							} else {
								v560 = splat(if v48 { u32::MAX } else { 0 });
								break 'b140;
							}
						}
						'b160: {
							v561 = v560;
							v562 = and_r(v9, v561);
							v563 = any(&v562);
							if v563 {
								v565 = add_r(splat(a2 as u32), v181);
								v567 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v562, a1, v565, ((v534 as u64)));
								if v331 {
									v574 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v575 = v574.wrapping_shl((1i64 as i64) as u32);
									v579 = i3405549dae2b05c4(cx, fp.wrapping_add(5120), v562, a1, v567, ((((v575 ^ v574.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b160;
								} else {
									break 'b160;
								}
							} else {
								break 'b160;
							}
						}
						'b172: {
							v570 = (v534 as u64);
							if ((v570 >= 128u64)) {
								(v582, v583) = (1u32, v570);
								'l171: loop {
									v584 = v582.wrapping_add(1u32);
									if v182 {
										v590 = v583.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v590 >= 128u64)) {
												(v582, v583) = (v584, v590);
												continue 'l171;
											} else {
												v586 = v584;
												break 'b172;
											}
										} else {
											v586 = v584;
											break 'b172;
										}
									} else {
										v586 = v584;
										break 'b172;
									}
								}
							} else {
								v586 = 1u32;
								break 'b172;
							}
						}
						'b189: {
							if v331 {
								v599 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v600 = v599.wrapping_shl((1i64 as i64) as u32);
								v603 = (((v600 ^ v599.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v603 >= 128u64)) {
									(v613, v614) = (1u32, v603);
									'l197: loop {
										v615 = v613.wrapping_add(1u32);
										if v182 {
											v619 = v614.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v619 >= 128u64)) {
													(v613, v614) = (v615, v619);
													continue 'l197;
												} else {
													v607 = v615;
													break 'b189;
												}
											} else {
												v607 = v615;
												break 'b189;
											}
										} else {
											v607 = v615;
											break 'b189;
										}
									}
								} else {
									v607 = 1u32;
									break 'b189;
								}
							} else {
								v607 = 0u32;
								break 'b189;
							}
						}
						v610 = (words1(add_r(v181, splat(v586.wrapping_add(v607) as u32)))[first(&v9) & 7] as u32);
						v611 = i40a254d9951a4d84(cx, fp.wrapping_add(5120), v9, v522, v526, a1, a2, v610, a3, a4, a5);
						v325 = v611;
						break 'b126;
					}
				}
			}
		}
		return v325;
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9bb908e5670916f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib9f202b4a6b5523a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v182: R<2>;
	let mut v225: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(84480), v5);
	v58 = (fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i1589d6829c219f01(cx, fp.wrapping_add(84480), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i31c96e1c255d59d3(cx, fp.wrapping_add(84480), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = fla((fp as u64).wrapping_add(26880), 216);
					i96fa3e764ea88003(cx, fp.wrapping_add(84480), v104, v55, v69, v72, true);
					v110 = fla((fp as u64).wrapping_add(104448), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(104448), &v104, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v104, 216);
					v114 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = fla((fp as u64).wrapping_add(33792), 64);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = i66e97e4abdc83e73(cx, fp.wrapping_add(84480), v104, v55, v117);
					v119 = fla((fp as u64).wrapping_add(35840), 64);
					id73a473afb4cb312(cx, fp.wrapping_add(84480), v104, v118, v114);
					v121 = fla((fp as u64).wrapping_add(87552), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87552), &v104, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v104, 64);
					v125 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v129 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = i66e97e4abdc83e73(cx, fp.wrapping_add(84480), v104, v55, v130);
					v132 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v135 = i66e97e4abdc83e73(cx, fp.wrapping_add(84480), v104, v55, v134);
					v136 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v138 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v140 = lda_u32_o(add64(v138, splat64(4u64 as u64)), v104);
					v141 = fla((fp as u64).wrapping_add(41472), 104);
					i5b67f83f3d4474b5(cx, fp.wrapping_add(84480), v104, splat64(v135 as u64), v107, v140);
					v143 = fla((fp as u64).wrapping_add(110592), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110592), &v104, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v104, 104);
					v147 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v151 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v155 = lda_u32_o(add64(v153, splat64(0u64 as u64)), v104);
					v157 = lda_u32_o(add64(v125, splat64(24u64 as u64)), v104);
					v159 = clt_r(v157, v155);
					v160 = bic_r(v104, v159);
					v161 = bsl_r(v160, splat(0u32 as u32), v155);
					v163 = clt_r(v95, v161);
					v164 = and_r(v104, v163);
					v165 = bic_r(v104, v163);
					v166 = any(&v164);
					if v166 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v170 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84504), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(84524), 64);
						v174 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v175 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<2> = v170; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v174; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v182 = fla((fp as u64).wrapping_add(45056), 4);
						v225 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v164, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v185 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v187 = lda_u32_o(add64(v185, splat64(0u64 as u64)), v164);
						v188 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v164) as u64 * 64)) as *const u32).read_unaligned();
						i38ad91823889d518(cx, fp.wrapping_add(84480), v164, v225, v125, 24u32, v125, v188, v129, v187, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v192 = any(&v165);
				if v192 {
					v194 = fla((fp as u64).wrapping_add(54784), 480);
					ieb1a9c7b20691bf6(cx, fp.wrapping_add(84480), v165, v107, splat64(v131 as u64));
					v196 = fla((fp as u64).wrapping_add(121856), 480);
					cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(121856), &v165, 480);
					v198 = fla((fp as u64).wrapping_add(45568), 288);
					i4258ba0c3a6f64cd(cx, fp.wrapping_add(84480), v165, v132, v194, splat64(v131 as u64));
					v200 = fla((fp as u64).wrapping_add(112640), 288);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(112640), &v165, 288);
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(84480), v165, v107);
					v204 = fla((fp as u64).wrapping_add(100352), 216);
					cpyb((fp as u64).wrapping_add(70144), (fp as u64).wrapping_add(100352), &v165, 216);
					v206 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v207 = fla((fp as u64).wrapping_add(77056), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(84480), v165, v107);
					cpyb((fp as u64).wrapping_add(77056), (fp as u64).wrapping_add(100352), &v165, 216);
					v211 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v212 = add_r(v206, v211);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v165, 64);
					v214 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v216 = lda_u32_o(add64(v214, splat64(4u64 as u64)), v165);
					v217 = mul_r(v212, v216);
					i58d2e2d361c8ff63(cx, fp.wrapping_add(84480), v165, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, v161));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa503088961f25d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = id8df326d953993b2(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i0328cc79837f9cd6(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibabf598b5ac42aa4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> R<1> {
	let mut v11: R<1>;
	let mut v15: R<1>;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v76: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: bool;
	let mut v71: u32;
	let mut v72: u64;
	let mut v80: R<1>;
	let mut v84: bool;
	let mut v81: bool;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v96: bool;
	let mut v194: u64;
	let mut v195: u32;
	let mut v196: bool;
	let mut v113: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v117: u32;
	let mut v124: u64;
	let mut v125: i64;
	let mut v136: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v142: bool;
	let mut v211: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v220: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v223: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v228: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v176: i64;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v191: R<1>;
	let mut v235: bool;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: u64;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v273: R<1>;
	let mut v286: bool;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v334: u64;
	let mut v336: u64;
	let mut v337: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v309: bool;
	let mut v345: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v347: R<1>;
	let mut v348: u32;
	let mut v349: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v350: bool;
	let mut v354: bool;
	let mut v352: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: u32;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v366: u64;
	let mut v368: u32;
	let mut v369: bool;
	let mut v453: u64;
	let mut v457: u64;
	let mut v459: u64;
	let mut v463: R<1>;
	let mut v373: u32;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v381: R<1>;
	let mut v467: R<2>;
	let mut v468: i64;
	let mut v469: u64;
	let mut v471: u64;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v465: bool;
	let mut v382: bool;
	let mut v486: u32;
	let mut v482: u64;
	let mut v484: u32;
	let mut v391: u32;
	let mut v392: bool;
	let mut v384: R<1>;
	let mut v488: R<1>;
	let mut v489: u32;
	let mut v490: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v491: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v425: u32;
	let mut v427: u32;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v501: bool;
	let mut v493: R<1>;
	let mut v403: u64;
	let mut v407: u16;
	let mut v408: u32;
	let mut v410: u64;
	let mut v417: R<1>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v420: u32;
	let mut v434: u32;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v513: u64;
	let mut v515: u32;
	let mut v516: bool;
	let mut v520: u32;
	let mut v521: u32;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: u32;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v538: u32;
	let mut v539: bool;
	let mut v531: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v572: R<1>;
	let mut v550: u64;
	let mut v554: u16;
	let mut v555: u32;
	let mut v557: u64;
	let mut v564: R<1>;
	let mut v585: u32;
	let mut v580: R<2>;
	let mut v567: u32;
	let mut v574: R<2>;
	let mut v575: u32;
	let mut v581: R<2>;
	let mut v583: R<1>;
	let mut v600: u32;
	let mut v576: i64;
	let mut v578: R<2>;
	let mut v591: u32;
	let mut v594: u32;
	'b4: {
		v11 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v42 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		if ((v42 != 4294967295u32)) {
			(v45, v46) = (v42, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v47 = (fp as u64).wrapping_add(768);
					v48 = (fp as u64).wrapping_add(3328);
					i22c48b6107e9efa0(cx, fp.wrapping_add(9728), v11, a0, v45);
					v50 = (fp as u64).wrapping_add(18432);
					core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 80);
					core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 80);
					v54 = (((v48.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v56 = (((v48.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v58 = (((v48.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v60 = (((v48.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v62 = (((v48.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v64 = (((v48.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v66 = (((v48.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v68 = (((v48.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v70 = ((((v48.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
					v71 = v64.wrapping_sub(v62);
					v72 = a0.wrapping_add(184u64);
					core::ptr::copy((v47 as u64) as *const u8, (v72 as u64) as *mut u8, 80);
					if ((v71 == 0u32)) {
						v80 = v46;
						break 'b7;
					} else {
						v84 = any(&v11);
						if v84 {
							'b18: {
								if v70 {
									'b19: {
										v88 = a0.wrapping_add(304u64);
										v89 = (((v88 as u64)) as *const u32).read_unaligned();
										if ((v89 != 0u32)) {
											v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v107 = (((v54.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v99.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
											v110 = v107;
											break 'b19;
										} else {
											v110 = 0u64;
											break 'b19;
										}
									}
									if ((v110 == 0u64)) {
										v113 = add_r(v46, splat(v71 as u32));
										v80 = v113;
										break 'b7;
									} else {
										if v84 {
											v117 = (((v54.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
											v124 = v110.wrapping_add(4u64.wrapping_mul((((v117 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											v125 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9728), v11, a0, 0u32);
											v136 = (((v54.wrapping_add(((v110.wrapping_add(((4u32.wrapping_mul(((((((((v125 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v117))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
											(v139, v140, v141) = (v11, splat(v136 as u32), v46);
											'l29: loop {
												v142 = any(&v139);
												if v142 {
													v145 = cne_r(v140, splat(0u32 as u32));
													v146 = and_r(v139, v145);
													v147 = any(&v146);
													if v147 {
														'b46: {
															v151 = sub_r(add_r(splat(v62 as u32), v140), splat(1u32 as u32));
															v152 = (((v88 as u64)) as *const u32).read_unaligned();
															v153 = i55caef92b5de5ff5(cx, fp.wrapping_add(9728), v146, a0, v47, v151, splat(v152 as u32));
															v154 = ceq_r(v153, splat((0i64 as i32) as u32));
															v155 = v154;
															v156 = and_r(v146, v155);
															v157 = any(&v156);
															if v157 {
																'b49: {
																	v160 = (fp as u64).wrapping_add(9984);
																	core::ptr::copy((v47 as u64) as *const u8, (v160 as u64) as *mut u8, 80);
																	v162 = a0.wrapping_add(352u64);
																	v163 = (((v162 as u64)) as *const u32).read_unaligned();
																	v164 = (v163 != 4294967295u32);
																	if v164 {
																		v173 = (((v162 as u64)) as *const u32).read_unaligned();
																		v174 = icc8520fa5afc6844(cx, fp.wrapping_add(13312), v156, v160, v151, splat(v173 as u32));
																		v176 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																		v178 = bsl_r(v156, ge64s(v174, splat64(v176 as u64)), splat(if v164 { u32::MAX } else { 0 }));
																		v181 = v178;
																		break 'b49;
																	} else {
																		v181 = splat(if v164 { u32::MAX } else { 0 });
																		break 'b49;
																	}
																}
																v183 = bsl_r(v156, ceq_r(v181, R([vdupq_n_u32(0); 1])), v154);
																v167 = v183;
																break 'b46;
															} else {
																v167 = v154;
																break 'b46;
															}
														}
														v168 = v167;
														v169 = and_r(v146, v168);
														v171 = bsl_r(v169, add_r(v141, splat(1u32 as u32)), v141);
														if v147 {
															v186 = mul_r(splat(4u32 as u32), sub_r(v140, splat(1u32 as u32)));
															v191 = ld_u32((0u64.wrapping_add((v124 as u64)).wrapping_add((v54 as u64))) as *const u8, ix_on(v146, v186), 1);
															(v139, v140, v141) = (v146, v191, v171);
															continue 'l29;
														} else {
															(v93, v94, v95) = (v15, v11, v171);
															break 'b18;
														}
													} else {
														(v93, v94, v95) = (v15, v11, v141);
														break 'b18;
													}
												} else {
													(v93, v94, v95) = (v15, v11, v141);
													break 'b18;
												}
											}
										} else {
											(v93, v94, v95) = (v11, v15, v46);
											break 'b18;
										}
									}
								} else {
									(v93, v94, v95) = (v11, v15, v46);
									break 'b18;
								}
							}
							v96 = any(&v93);
							if v96 {
								'b28: {
									v194 = a0.wrapping_add(304u64);
									v195 = (((v194 as u64)) as *const u32).read_unaligned();
									v196 = (v195 != 0u32);
									if v196 {
										v199 = if4d90b83e2fbb59a(cx, fp.wrapping_add(9728), v93, a0, v45);
										v201 = bsl_r(v93, ceq_r(v199, R([vdupq_n_u32(0); 1])), splat(if v196 { u32::MAX } else { 0 }));
										v204 = v201;
										break 'b28;
									} else {
										v204 = splat(if v196 { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v205 = v204;
								v206 = and_r(v93, v205);
								v207 = orr_r(v94, v206);
								v208 = bic_r(v93, v207);
								v209 = any(&v208);
								if v209 {
									v211 = i2cbbba6571ed8652(cx, fp.wrapping_add(9728), v208, a0, v47);
									if v211 {
										v215 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v217 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v220 = bsl_r(v208, add_r(v95, splat(v215.wrapping_sub(v217) as u32)), v95);
										v80 = v220;
										break 'b7;
									} else {
										if v209 {
											v223 = (((v194 as u64)) as *const u32).read_unaligned();
											if ((v223 == 0u32)) {
												v228 = bsl_r(v208, add_r(v95, splat(v71 as u32)), v95);
												v80 = v228;
												break 'b7;
											} else {
												if v209 {
													(v233, v234) = (v208, splat(0u32 as u32));
													'l52: loop {
														'b57: {
															v235 = any(&v233);
															if v235 {
																'b58: {
																	v243 = (((v194 as u64)) as *const u32).read_unaligned();
																	v244 = clt_r(v234, splat(v243 as u32));
																	v246 = and_r(v244, clt_r(v234, splat(v68 as u32)));
																	v247 = v246;
																	v248 = and_r(v233, v247);
																	v249 = any(&v248);
																	if v249 {
																		v254 = ld_u8((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v248, v234), 1);
																		v255 = v254;
																		v257 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v264 = bsl_r(v248, ceq_r(v255, and_r((lo::<1, 2>(shrv64(splat64(v257 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v234), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v246);
																		v267 = v264;
																		break 'b58;
																	} else {
																		v267 = v246;
																		break 'b58;
																	}
																}
																v268 = v267;
																v269 = and_r(v233, v268);
																v270 = any(&v269);
																if v270 {
																	v273 = bsl_r(v269, add_r(v234, splat(1u32 as u32)), v234);
																	(v233, v234) = (v269, v273);
																	continue 'l52;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														}
														'b64: {
															v237 = (((v194 as u64)) as *const u32).read_unaligned();
															v239 = ceq_r(v234, splat(v237 as u32));
															v240 = and_r(v208, v239);
															v241 = any(&v240);
															if v241 {
																(v283, v284, v285) = (v240, splat(v62 as u32), splat(v64 as u32));
																'l63: loop {
																	'b71: {
																		v286 = any(&v283);
																		if v286 {
																			v289 = clt_r(v284, v285);
																			v290 = and_r(v283, v289);
																			v291 = any(&v290);
																			if v291 {
																				v295 = R([{ let r = 0usize; vshlq_u32(add_r(v284, v285).0[r], vdupq_n_s32(-1)) }]);
																				v296 = i847a46cf9b2b65fd(cx, fp.wrapping_add(9728), v290, splat64(a0 as u64), splat64(v47 as u64), v295, v234);
																				v298 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v296.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																				v299 = and_r(v290, v298);
																				v300 = bic_r(v290, v298);
																				v302 = bsl_r(v299, add_r(v295, splat(1u32 as u32)), v284);
																				v303 = bsl_r(v300, v295, v285);
																				(v283, v284, v285) = (v290, v302, v303);
																				continue 'l63;
																			} else {
																				(v306, v307, v308) = (v240, v284, splat(v64 as u32));
																				break 'b71;
																			}
																		} else {
																			(v306, v307, v308) = (v240, v284, splat(v64 as u32));
																			break 'b71;
																		}
																	}
																	'l71: loop {
																		'b79: {
																			v309 = any(&v306);
																			if v309 {
																				v317 = clt_r(v307, v308);
																				v318 = and_r(v306, v317);
																				v319 = any(&v318);
																				if v319 {
																					v323 = R([{ let r = 0usize; vshlq_u32(add_r(v307, v308).0[r], vdupq_n_s32(-1)) }]);
																					v324 = i847a46cf9b2b65fd(cx, fp.wrapping_add(9728), v318, splat64(a0 as u64), splat64(v47 as u64), v323, v234);
																					v326 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v324.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																					v327 = and_r(v318, v326);
																					v328 = bic_r(v318, v326);
																					v330 = bsl_r(v327, add_r(v323, splat(1u32 as u32)), v307);
																					v331 = bsl_r(v328, v323, v308);
																					(v306, v307, v308) = (v318, v330, v331);
																					continue 'l71;
																				} else {
																					break 'b79;
																				}
																			} else {
																				break 'b79;
																			}
																		}
																		v313 = bsl_r(v240, add_r(v95, sub_r(v307, v284)), v95);
																		v314 = orr_r(v207, v240);
																		(v278, v279) = (v314, v313);
																		break 'b64;
																	}
																}
															} else {
																(v278, v279) = (v207, v95);
																break 'b64;
															}
														}
														v280 = bic_r(v208, v278);
														v281 = any(&v280);
														if v281 {
															'b76: {
																v334 = (fp as u64).wrapping_add(9728);
																core::ptr::copy((v47 as u64) as *const u8, (v334 as u64) as *mut u8, 80);
																v336 = (fp as u64).wrapping_add(9792);
																v337 = ((((v336 as u64)) as *const u8).read_unaligned() != 0);
																if v337 {
																	v345 = 0u32;
																	break 'b76;
																} else {
																	v341 = (((v334 as u64)) as *const u64).read_unaligned();
																	v343 = (((v341.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v345 = v343;
																	break 'b76;
																}
															}
															(v347, v348, v349) = (v280, 0u32, splat(4294967295u32 as u32));
															'l80: loop {
																'b85: {
																	v350 = any(&v347);
																	if v350 {
																		'b86: {
																			v354 = (v348 < v345);
																			if v354 {
																				v358 = bsl_r(v347, ceq_r(v349, splat(4294967295u32 as u32)), splat(if v354 { u32::MAX } else { 0 }));
																				v361 = v358;
																				break 'b86;
																			} else {
																				v361 = splat(if v354 { u32::MAX } else { 0 });
																				break 'b86;
																			}
																		}
																		v362 = v361;
																		v363 = and_r(v347, v362);
																		v364 = any(&v363);
																		if v364 {
																			'b98: {
																				v366 = i5a998ee151fdff86(cx, fp.wrapping_add(9728), v363, v47, v348);
																				v368 = (((v366.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																				v369 = (v368 == 2u32);
																				if v369 {
																					v373 = (((v366.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																					v374 = (((v194 as u64)) as *const u32).read_unaligned();
																					v376 = bsl_r(v363, splat(if ((v373 >= v374)) { u32::MAX } else { 0 }), splat(if v369 { u32::MAX } else { 0 }));
																					(v379, v380, v381) = (v363, 0u32, v376);
																					break 'b98;
																				} else {
																					(v379, v380, v381) = (v363, 0u32, splat(if v369 { u32::MAX } else { 0 }));
																					break 'b98;
																				}
																			}
																			'l98: loop {
																				'b106: {
																					v382 = any(&v379);
																					if v382 {
																						'b108: {
																							v391 = (((v194 as u64)) as *const u32).read_unaligned();
																							v392 = (v380 < v391);
																							if v392 {
																								v395 = bsl_r(v379, v381, splat(if v392 { u32::MAX } else { 0 }));
																								v398 = v395;
																								break 'b108;
																							} else {
																								v398 = splat(if v392 { u32::MAX } else { 0 });
																								break 'b108;
																							}
																						}
																						v399 = v398;
																						v400 = and_r(v379, v399);
																						v401 = any(&v400);
																						if v401 {
																							v403 = v366.wrapping_add(8u64);
																							v407 = (((v403.wrapping_add(((2u32.wrapping_mul(v380) as u64))) as u64)) as *const u16).read_unaligned();
																							v408 = (v407 as u32);
																							v410 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																							v417 = bsl_r(v400, splat(if ((v408 == ((((v410.wrapping_shr(((4u32.wrapping_mul(v380) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v381);
																							if v401 {
																								v420 = v380.wrapping_add(1u32);
																								(v379, v380, v381) = (v400, v420, v417);
																								continue 'l98;
																							} else {
																								v384 = v417;
																								break 'b106;
																							}
																						} else {
																							v384 = v381;
																							break 'b106;
																						}
																					} else {
																						v384 = v381;
																						break 'b106;
																					}
																				}
																				'b115: {
																					v386 = ceq_r(v384, R([vdupq_n_u32(0); 1]));
																					v387 = and_r(v363, v386);
																					v388 = bic_r(v363, v387);
																					v389 = any(&v388);
																					if v389 {
																						ie579f13ca0f96a58(cx, fp.wrapping_add(9728), v388, a0, v366);
																						v425 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																						v427 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																						v429 = bsl_r(v388, splat(v425.wrapping_sub(v427) as u32), v349);
																						v432 = v429;
																						break 'b115;
																					} else {
																						v432 = v349;
																						break 'b115;
																					}
																				}
																				if v364 {
																					v434 = v348.wrapping_add(1u32);
																					(v347, v348, v349) = (v363, v434, v432);
																					continue 'l80;
																				} else {
																					v352 = v432;
																					break 'b85;
																				}
																			}
																		} else {
																			v352 = v349;
																			break 'b85;
																		}
																	} else {
																		v352 = v349;
																		break 'b85;
																	}
																}
																if v281 {
																	'b97: {
																		v437 = ceq_r(v352, splat(4294967295u32 as u32));
																		v438 = v437;
																		v439 = and_r(v280, v438);
																		v440 = (((base_on(&v439, (v194 as u64)) as u64)) as *const u32).read_unaligned();
																		v442 = and_r(v437, splat(if ((v440 == 1u32)) { u32::MAX } else { 0 }));
																		v444 = and_r(v442, splat(if ((v58 != 0u64)) { u32::MAX } else { 0 }));
																		v447 = and_r(v444, splat(if ((v60 != 2u32)) { u32::MAX } else { 0 }));
																		v448 = and_r(v280, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																			v457 = i24d4a0b2da88f062(cx, fp.wrapping_add(9728), v448, v58, ((((v453.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
																			v459 = (((v457 as u64)) as u64);
																			if ((v459 != 0u64)) {
																				v467 = fla((fp as u64).wrapping_add(8192), 8);
																				v468 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9728), v448, a0, 0u32);
																				v469 = (fp as u64).wrapping_add(8448);
																				ic3818e4d71ae6ae2(cx, fp.wrapping_add(9728), v448, v459, v468);
																				v471 = (fp as u64).wrapping_add(11264);
																				core::ptr::copy((v471 as u64) as *const u8, (v469 as u64) as *mut u8, 8);
																				cpy(at((fp as u64).wrapping_add(8192), iota(0), 8), [(v469 as u64); 8], &v448, 8);
																				v474 = fla((fp as u64).wrapping_add(8196), 8);
																				v475 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 8);
																				v476 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 8);
																				v478 = bsl_r(v448, sub_r(v475, v476), v352);
																				v463 = v478;
																				break 'b97;
																			} else {
																				v463 = v352;
																				break 'b97;
																			}
																		} else {
																			v463 = v352;
																			break 'b97;
																		}
																	}
																	'b103: {
																		core::ptr::copy((v47 as u64) as *const u8, (v334 as u64) as *mut u8, 80);
																		v465 = ((((v336 as u64)) as *const u8).read_unaligned() != 0);
																		if v465 {
																			v486 = 0u32;
																			break 'b103;
																		} else {
																			v482 = (((v334 as u64)) as *const u64).read_unaligned();
																			v484 = (((v482.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																			v486 = v484;
																			break 'b103;
																		}
																	}
																	(v488, v489, v490) = (v280, 0u32, v463);
																	'l107: loop {
																		'b118: {
																			v491 = any(&v488);
																			if v491 {
																				'b123: {
																					v501 = (v489 < v486);
																					if v501 {
																						v505 = bsl_r(v488, ceq_r(v490, splat(4294967295u32 as u32)), splat(if v501 { u32::MAX } else { 0 }));
																						v508 = v505;
																						break 'b123;
																					} else {
																						v508 = splat(if v501 { u32::MAX } else { 0 });
																						break 'b123;
																					}
																				}
																				v509 = v508;
																				v510 = and_r(v488, v509);
																				v511 = any(&v510);
																				if v511 {
																					'b128: {
																						v513 = i5a998ee151fdff86(cx, fp.wrapping_add(9728), v510, v47, v489);
																						v515 = (((v513.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																						v516 = (v515 == 0u32);
																						if v516 {
																							v520 = (((v513.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
																							v521 = (((v194 as u64)) as *const u32).read_unaligned();
																							v523 = bsl_r(v510, splat(if ((v520 == v521)) { u32::MAX } else { 0 }), splat(if v516 { u32::MAX } else { 0 }));
																							(v526, v527, v528) = (v510, 0u32, v523);
																							break 'b128;
																						} else {
																							(v526, v527, v528) = (v510, 0u32, splat(if v516 { u32::MAX } else { 0 }));
																							break 'b128;
																						}
																					}
																					'l128: loop {
																						'b133: {
																							v529 = any(&v526);
																							if v529 {
																								'b134: {
																									v538 = (((v194 as u64)) as *const u32).read_unaligned();
																									v539 = (v527 < v538);
																									if v539 {
																										v542 = bsl_r(v526, v528, splat(if v539 { u32::MAX } else { 0 }));
																										v545 = v542;
																										break 'b134;
																									} else {
																										v545 = splat(if v539 { u32::MAX } else { 0 });
																										break 'b134;
																									}
																								}
																								v546 = v545;
																								v547 = and_r(v526, v546);
																								v548 = any(&v547);
																								if v548 {
																									v550 = v513.wrapping_add(8u64);
																									v554 = (((v550.wrapping_add(((2u32.wrapping_mul(v527) as u64))) as u64)) as *const u16).read_unaligned();
																									v555 = (v554 as u32);
																									v557 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																									v564 = bsl_r(v547, splat(if ((v555 == ((((v557.wrapping_shr(((4u32.wrapping_mul(v527) as u64)) as u32) as u32)) & 15u32)))) { u32::MAX } else { 0 }), v528);
																									if v548 {
																										v567 = v527.wrapping_add(1u32);
																										(v526, v527, v528) = (v547, v567, v564);
																										continue 'l128;
																									} else {
																										v531 = v564;
																										break 'b133;
																									}
																								} else {
																									v531 = v528;
																									break 'b133;
																								}
																							} else {
																								v531 = v528;
																								break 'b133;
																							}
																						}
																						'b141: {
																							v533 = ceq_r(v531, R([vdupq_n_u32(0); 1]));
																							v534 = and_r(v510, v533);
																							v535 = bic_r(v510, v534);
																							v536 = any(&v535);
																							if v536 {
																								'b146: {
																									if v536 {
																										v585 = (((v194 as u64)) as *const u32).read_unaligned();
																										if ((0u32 < v585)) {
																											(v574, v575) = (splat64(2611923443488327891u64 as u64), 0u32);
																											'l149: loop {
																												v576 = i372d1c9fcf8d8b85(cx, fp.wrapping_add(9728), v535, a0, v575);
																												v578 = i11a3743c438184c4(cx, fp.wrapping_add(9728), v535, splat64(v54 as u64), 0u32, v574, splat64(((v576 as u64)) as u64));
																												if v536 {
																													v591 = v575.wrapping_add(1u32);
																													if v536 {
																														v594 = (((v194 as u64)) as *const u32).read_unaligned();
																														if ((v591 < v594)) {
																															(v574, v575) = (v578, v591);
																															continue 'l149;
																														} else {
																															v580 = v578;
																															break 'b146;
																														}
																													} else {
																														v580 = v578;
																														break 'b146;
																													}
																												} else {
																													v580 = v578;
																													break 'b146;
																												}
																											}
																										} else {
																											v580 = splat64(2611923443488327891u64 as u64);
																											break 'b146;
																										}
																									} else {
																										v580 = splat64(2611923443488327891u64 as u64);
																										break 'b146;
																									}
																								}
																								v581 = if23ee77c1f628c2b(cx, fp.wrapping_add(9728), v535, splat64(v54 as u64), 0u32, v489, v580);
																								v583 = bsl_r(v535, (lo::<1, 2>(v581)), v490);
																								v572 = v583;
																								break 'b141;
																							} else {
																								v572 = v490;
																								break 'b141;
																							}
																						}
																						if v511 {
																							v600 = v489.wrapping_add(1u32);
																							(v488, v489, v490) = (v510, v600, v572);
																							continue 'l107;
																						} else {
																							v493 = v572;
																							break 'b118;
																						}
																					}
																				} else {
																					v493 = v490;
																					break 'b118;
																				}
																			} else {
																				v493 = v490;
																				break 'b118;
																			}
																		}
																		v495 = ceq_r(v493, splat(4294967295u32 as u32));
																		v496 = bic_r(v280, v495);
																		v499 = bsl_r(v280, add_r(v279, bsl_r(v496, v493, splat(v71 as u32))), v279);
																		v80 = v499;
																		break 'b7;
																	}
																} else {
																	v80 = v279;
																	break 'b7;
																}
															}
														} else {
															v80 = v279;
															break 'b7;
														}
													}
												} else {
													v80 = v95;
													break 'b7;
												}
											}
										} else {
											v80 = v95;
											break 'b7;
										}
									}
								} else {
									v80 = v95;
									break 'b7;
								}
							} else {
								v80 = v95;
								break 'b7;
							}
						} else {
							v80 = v46;
							break 'b7;
						}
					}
				}
				v81 = any(&v11);
				if v81 {
					if ((v66 != 4294967295u32)) {
						(v45, v46) = (v66, v80);
						continue 'l3;
					} else {
						v76 = v80;
						break 'b4;
					}
				} else {
					v76 = v80;
					break 'b4;
				}
			}
		} else {
			v76 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v76;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibac3efa6ee88d651(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i6e7dfc4ed0dd07f8(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = id5471076164b4ced(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = iaf7bd6b79040a85a(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

