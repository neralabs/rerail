//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `sk_group_emit`, called.
pub(super) unsafe extern "C" fn i9efb9199afa768ca(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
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
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v107: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v139: R<2>;
	let mut v150: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v168: R<2>;
	let mut v159: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v163: R<4>;
	let mut v173: R<2>;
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
	let mut v328: u64;
	let mut v329: u32;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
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
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v338: R<2>;
	let mut v219: u64;
	let mut v222: u64;
	let mut v224: i64;
	let mut v225: i64;
	let mut v228: u64;
	let mut v347: u64;
	let mut v350: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v339: u32;
	let mut v526: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v237: u32;
	let mut v241: i64;
	let mut v242: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v531: bool;
	let mut v247: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v290: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v533: R<2>;
	let mut v257: u32;
	let mut v261: u32;
	let mut v293: R<2>;
	let mut v325: R<2>;
	let mut v383: u64;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v534: u32;
	let mut v265: u64;
	let mut v273: u32;
	let mut v295: R<2>;
	let mut v296: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v297: u64;
	let mut v300: u64;
	let mut v302: i64;
	let mut v303: i64;
	let mut v307: R<2>;
	let mut v309: i64;
	let mut v311: R<2>;
	let mut v388: u32;
	let mut v391: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v317: u32;
	let mut v396: u64;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: u64;
	let mut v413: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<4>;
	let mut v421: R<4>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v574: i64;
	let mut v575: i64;
	let mut v579: R<2>;
	let mut v570: u64;
	let mut v432: R<4>;
	let mut v433: R<4>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v436: R<2>;
	let mut v582: u32;
	let mut v583: u64;
	let mut v586: u32;
	let mut v446: bool;
	let mut v437: R<2>;
	let mut v438: R<4>;
	let mut v584: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v448: R<2>;
	let mut v490: R<2>;
	let mut v590: u64;
	let mut v599: i64;
	let mut v600: i64;
	let mut v603: u64;
	let mut v607: u32;
	let mut v459: R<2>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v613: u32;
	let mut v614: u64;
	let mut v610: u32;
	let mut v611: R<2>;
	let mut v463: R<4>;
	let mut v469: bool;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<4>;
	let mut v500: R<2>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v615: u32;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v471: R<2>;
	let mut v506: R<4>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v619: u64;
	let mut v481: R<2>;
	let mut v472: R<2>;
	let mut v510: u32;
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
			v78 = i0815ca63a67e0b8b(cx, fp.wrapping_add(5120), v65[0], v65[1], a1, v76, v77);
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
			i3d4fd505a370fe8b(cx, fp.wrapping_add(5120), v9[0], v9[1], v140[0], v140[1], a3[0], a3[1], a4, a5);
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
				v176 = { let c0: R<2> = add_r(v173, v174); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v170[0], v170[1], a1, c0[0], c0[1], v134[0], v134[1], v134[2], v134[3]) };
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
						v290 = { let c0: R<2> = add_r(splat(a2 as u32), v181); i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v286[0], v286[1], a1, c0[0], c0[1], v195) };
						if v287 {
							if v205 {
								(v295, v296) = (v290, 0u32);
								'l137: loop {
									v297 = a0.wrapping_add(1360u64);
									v300 = v297.wrapping_add((((v296 as u64)).wrapping_mul(16u64)));
									v302 = (((v300.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v303 = v302.wrapping_shl((1i64 as i64) as u32);
									v307 = { let c0: R<4> = splat64(((((v303 ^ v302.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v286[0], v286[1], a1, v295[0], v295[1], c0[0], c0[1], c0[2], c0[3]) };
									v309 = (((v300.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v311 = { let c0: R<4> = splat64(((v309 as u64)) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v286[0], v286[1], a1, v307[0], v307[1], c0[0], c0[1], c0[2], c0[3]) };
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
									v350 = add64(splat64(v347 as u64), mul64(cat_w(v334, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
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
							v339 = ie37235c5b47f07a6(cx, fp.wrapping_add(5120), v9[0], v9[1], v338[0], v338[1], a3[0], a3[1], a4, a5);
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
								v380 = i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v375[0], v375[1], a1, v378[0], v378[1], ((v339 as u64)));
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
									v413 = add64(splat64(v410 as u64), mul64(cat_w(v406, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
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
									i3d4fd505a370fe8b(cx, fp.wrapping_add(5120), v9[0], v9[1], v437[0], v437[1], a3[0], a3[1], a4, a5);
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
										v500 = i97c8c2f78560987a(cx, fp.wrapping_add(5120), v492[0], v492[1], a1, v497[0], v497[1], v498[0], v498[1], v498[2], v498[3]);
										v501 = ld_u64((0u64.wrapping_add((v410 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v492, v406), 16);
										v503 = i97c8c2f78560987a(cx, fp.wrapping_add(5120), v492[0], v492[1], a1, v500[0], v500[1], v501[0], v501[1], v501[2], v501[3]);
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
									v545 = ld_u32((0u64.wrapping_add((v522 as u64))) as *const u8, ix_on(v538, v529), 4);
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
							v534 = ie37235c5b47f07a6(cx, fp.wrapping_add(5120), v9[0], v9[1], v533[0], v533[1], a3[0], a3[1], a4, a5);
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
								v567 = i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v562[0], v562[1], a1, v565[0], v565[1], ((v534 as u64)));
								if v331 {
									v574 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v575 = v574.wrapping_shl((1i64 as i64) as u32);
									v579 = i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v562[0], v562[1], a1, v567[0], v567[1], ((((v575 ^ v574.wrapping_shr((63i64 as i64) as u32))) as u64)));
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
						v610 = (words2(add_r(v181, splat(v586.wrapping_add(v607) as u32)))[first(&v9) & 7] as u32);
						v611 = i3d953569d4500c89(cx, fp.wrapping_add(5120), v9[0], v9[1], v522, v526, a1, a2, v610, a3[0], a3[1], a4, a5);
						v325 = v611;
						break 'b126;
					}
				}
			}
		}
		return v325;
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn i9f5028923452c466(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v46[0], v46[1], v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i01cb46412d3f191d(cx, fp.wrapping_add(0), v1[0], v1[1], v10, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `k0_args`, called.
pub(super) unsafe extern "C" fn i9f81c94be8744e4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v17 = add64(a0, splat64(8u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = add64(a0, splat64(40u64 as u64));
	v20 = lda_u64(v17, v0);
	v21 = ic5bb635407a2815c(cx, fp.wrapping_add(4096), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3], v19[0], v19[1], v19[2], v19[3], v20[0], v20[1], v20[2], v20[3], a4[0], a4[1]);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v16 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = i579bd2d34499cb08(cx, fp.wrapping_add(3072), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v24[0], v24[1]);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = lda_u64(add64(a0, splat64(176u64 as u64)), v46);
							v52 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v53 = sx64(a3);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							{ let c0: R<4> = splat64(v54 as u64); let c1: R<4> = cat_w(v24, R([vdupq_n_u32(0); 2])); i1db6571f4fddd4ae(cx, fp.wrapping_add(3072), v46[0], v46[1], a1[0], a1[1], a1[2], a1[3], 2u32, v51[0], v51[1], v51[2], v51[3], v52[0], v52[1], v52[2], v52[3], v53[0], v53[1], v53[2], v53[3], c0[0], c0[1], c0[2], c0[3], v57[0], v57[1], v57[2], v57[3], c1[0], c1[1], c1[2], c1[3]) };
							v60 = i156c09611efa7b61(cx, fp.wrapping_add(3072), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v24[0], v24[1], a5[0], a5[1], a5[2], a5[3]);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i1ab879f0a50e4ad9(cx, fp.wrapping_add(3072), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], v24[0], v24[1]);
						(v23, v24, v25, v26, v27) = (v71, v74, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `src_item`, called.
pub(super) unsafe extern "C" fn i9fb87a0126298d3c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v49: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v78: u32;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v82: u64;
	let mut v84: R<2>;
	let mut v95: u32;
	v2 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v20 = (fp as u64).wrapping_add(7680);
	v21 = (fp as u64).wrapping_add(10240);
	idc4517e04793b4dc(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v17);
	v23 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
	core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
	v27 = (((v21.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v29 = (((v21.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v21.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v21.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41) = (v31, v29, a1, 0u32, v27, v13, v33);
	'l1: loop {
		'b9: {
			'b4: {
				v42 = v35.wrapping_sub(v36);
				v43 = i163d3be5934b6f52(cx, fp.wrapping_add(18944), v2[0], v2[1], v20);
				v44 = v42.wrapping_add(v43);
				if ((v37 < v44)) {
					break 'b4;
				} else {
					if ((v38.wrapping_add(1u32) == v19)) {
						break 'b4;
					} else {
						v56 = v37.wrapping_sub(v44);
						v57 = (fp as u64).wrapping_add(13568);
						idc4517e04793b4dc(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v41);
						core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 80);
						core::ptr::copy((v57 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
						v62 = (((v57.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
						v64 = (((v57.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v66 = (((v57.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v57.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						(v86, v87, v88, v89, v90, v91) = (v40, v66, v64, v56, v62, v68);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v37 >= v42)) as u8));
				v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v49 {
					v71 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v74 = id1be3d092f62a3b3(cx, fp.wrapping_add(20480), v2[0], v2[1], v39, 0u32, v71.wrapping_add(v37).wrapping_sub(v42), 1u32, 0u64);
					v76 = (((v74 as i64)) as u32);
					v80 = v76;
					break 'b10;
				} else {
					v78 = v36.wrapping_add(v37);
					v80 = v78;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v80);
			v82 = (fp as u64).wrapping_add(16384);
			core::ptr::copy((v20 as u64) as *const u8, (v82 as u64) as *mut u8, 80);
			v84 = orr_r(v40, v2);
			(v86, v87, v88, v89, v90, v91) = (v84, v35, v36, v37, v39, v41);
			break 'b9;
		}
		v92 = bic_r(v2, v86);
		v93 = any(&v92);
		if v93 {
			v95 = v38.wrapping_add(1u32);
			if v93 {
				(v35, v36, v37, v38, v39, v40, v41) = (v87, v88, v89, v95, v90, v86, v91);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_compare`, called.
pub(super) unsafe extern "C" fn i9fbec71eb13966a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `po_estimate`, called.
pub(super) unsafe extern "C" fn i9ff34e427c56a43f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v3: R<2>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<4>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v39: R<4>;
	let mut v48: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v158: R<2>;
	let mut v159: u32;
	let mut v160: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v161: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v152: u32;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v163: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v164: R<4>;
	let mut v113: bool;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v198: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v202: u32;
	let mut v141: bool;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	'b3: {
		v3 = k;
		v205 = fla((fp as u64).wrapping_add(0), 4);
		v206 = (fp as u64).wrapping_add(0);
		v207 = a6.wrapping_sub(v206);
		v208 = add64(v205, splat64(v207 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = i1054890a0aabab89(cx, fp.wrapping_add(14336), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i07c44e30126233ed(cx, fp.wrapping_add(14336), v26[0], v26[1], a5[0], a5[1], a5[2], a5[3], 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, 0u32, splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v48 = any(&v41);
					if v48 {
						v54 = clt_r(splat(v42 as u32), v22);
						v57 = and_r(v54, splat(if ((v42 < 16u32)) { u32::MAX } else { 0 }));
						v58 = and_r(v41, v57);
						v59 = any(&v58);
						if v59 {
							'b19: {
								v65 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v42 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v66 = and_r(v58, v65);
								v67 = bic_r(v58, v66);
								v68 = bic_r(v67, v32);
								v69 = any(&v68);
								if v69 {
									'b21: {
										v72 = fla((fp as u64).wrapping_add(11776), 8);
										v73 = i18ef2c1f48f44474(cx, fp.wrapping_add(14336), v68[0], v68[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v42, v72[0], v72[1], v72[2], v72[3]);
										v74 = fla((fp as u64).wrapping_add(13056), 24);
										ia5b9355428c17e65(cx, fp.wrapping_add(14336), v68[0], v68[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v42, v74[0], v74[1], v74[2], v74[3]);
										v76 = ceq_r(v73, splat(4u32 as u32));
										v78 = orr_r(v76, ceq_r(v73, splat(5u32 as u32)));
										v79 = v78;
										v80 = and_r(v68, v79);
										v81 = any(&v80);
										if v81 {
											v92 = ld64n((fp as u64).wrapping_add(11776) as u64);
											v93 = fla((fp as u64).wrapping_add(12288), 8);
											v94 = id117f6607321870e(cx, fp.wrapping_add(14336), v80[0], v80[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v42, v92[0], v92[1], v92[2], v92[3], v93[0], v93[1], v93[2], v93[3]);
											v95 = bsl_r(v80, v94, v78);
											v98 = v95;
											break 'b21;
										} else {
											v98 = v78;
											break 'b21;
										}
									}
									'b31: {
										v99 = v98;
										v100 = and_r(v68, v99);
										v101 = bic_r(v68, v99);
										v102 = any(&v100);
										if v102 {
											v104 = fla((fp as u64).wrapping_add(12288), 8);
											v105 = ld64n((fp as u64).wrapping_add(12288) as u64);
											v106 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(14336), v100[0], v100[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
											v107 = bsl_w(v100, v106, v43);
											v108 = bsl_r(v100, splat(1u32 as u32), v44);
											(v111, v112) = (v107, v108);
											break 'b31;
										} else {
											(v111, v112) = (v43, v44);
											break 'b31;
										}
									}
									'b39: {
										v113 = any(&v101);
										if v113 {
											'b42: {
												v115 = ld_u64(((fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v117 = eq64(v115, splat64(0u64 as u64));
												v118 = and_r(v101, v117);
												v119 = bic_r(v101, v117);
												v120 = any(&v118);
												if v120 {
													v134 = i07c44e30126233ed(cx, fp.wrapping_add(14336), v118[0], v118[1], a5[0], a5[1], a5[2], a5[3], 65536u64);
													v135 = bsl_w(v118, v134, v111);
													v136 = bsl_r(v118, splat(4u32 as u32), v112);
													(v139, v140) = (v135, v136);
													break 'b42;
												} else {
													(v139, v140) = (v111, v112);
													break 'b42;
												}
											}
											v141 = any(&v119);
											if v141 {
												v143 = fla((fp as u64).wrapping_add(13072), 24);
												v144 = ld_u64(((fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
												v145 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(14336), v119[0], v119[1], v144[0], v144[1], v144[2], v144[3], c0[0], c0[1], c0[2], c0[3]) };
												v146 = ld_u64(((fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v148 = bsl_w(v119, bsl_w(v119, { let w0 = l64(v145); let w1 = l64(v146); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v139);
												v149 = bsl_r(v119, splat(2u32 as u32), v140);
												(v123, v124) = (v148, v149);
												break 'b39;
											} else {
												(v123, v124) = (v139, v140);
												break 'b39;
											}
										} else {
											(v123, v124) = (v111, v112);
											break 'b39;
										}
									}
									v125 = ceq_r(v45, splat(4294967295u32 as u32));
									v128 = orr_r(v125, lt64(v123, v46));
									v129 = and_r(v68, v128);
									v130 = bsl_w(v129, v123, v46);
									v131 = bsl_r(v129, v124, v47);
									v132 = bsl_r(v129, splat(v42 as u32), v45);
									(v84, v85, v86, v87, v88) = (v123, v124, v132, v130, v131);
									break 'b19;
								} else {
									(v84, v85, v86, v87, v88) = (v43, v44, v45, v46, v47);
									break 'b19;
								}
							}
							v89 = bic_r(v58, v32);
							v90 = any(&v89);
							if v90 {
								v152 = v42.wrapping_add(1u32);
								(v41, v42, v43, v44, v45, v46, v47) = (v89, v152, v84, v85, v86, v87, v88);
								continue 'l6;
							} else {
								(v50, v51, v52) = (v87, v88, v86);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v46, v47, v45);
							break 'b12;
						}
					} else {
						(v50, v51, v52) = (v46, v47, v45);
						break 'b12;
					}
				}
				if v35 {
					{ let v = v51; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v34, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v207 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					(v158, v159, v160) = (v34, 0u32, v50);
					'l20: loop {
						'b30: {
							v161 = any(&v158);
							if v161 {
								v166 = clt_r(splat(v159 as u32), v22);
								v169 = and_r(v166, splat(if ((v159 < 16u32)) { u32::MAX } else { 0 }));
								v170 = and_r(v158, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v176 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v159 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
										v179 = orr_r(v176, ceq_r(splat(v159 as u32), v52));
										v180 = and_r(v170, v179);
										v181 = bic_r(v170, v180);
										v182 = bic_r(v181, v32);
										v183 = any(&v182);
										if v183 {
											v186 = fla((fp as u64).wrapping_add(11776), 24);
											ia5b9355428c17e65(cx, fp.wrapping_add(14336), v182[0], v182[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v159, v186[0], v186[1], v186[2], v186[3]);
											v188 = fla((fp as u64).wrapping_add(11784), 24);
											v189 = ld_u64(((fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
											v191 = lt64(splat64(1u64 as u64), v189);
											v192 = bic_r(v182, v191);
											v193 = bsl_w(v192, splat64(1u64 as u64), v189);
											v195 = bsl_w(v182, bsl_w(v182, { let w0 = l64(v160); let w1 = l64(v193); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v160);
											v198 = v195;
											break 'b36;
										} else {
											v198 = v160;
											break 'b36;
										}
									}
									v199 = bic_r(v170, v32);
									v200 = any(&v199);
									if v200 {
										v202 = v159.wrapping_add(1u32);
										(v158, v159, v160) = (v199, v202, v198);
										continue 'l20;
									} else {
										v163 = v198;
										break 'b30;
									}
								} else {
									v163 = v160;
									break 'b30;
								}
							} else {
								v163 = v160;
								break 'b30;
							}
						}
						v164 = bsl_w(v34, v163, v33);
						v39 = v164;
						break 'b7;
					}
				} else {
					v39 = v33;
					break 'b7;
				}
			}
		} else {
			v39 = v33;
			break 'b7;
		}
	}
	return v39;
}

/// `clif_bloom_hash`, called.
pub(super) unsafe extern "C" fn ia0078430b1838a38(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `desc_row`, called.
pub(super) unsafe extern "C" fn ia00d42e7bb155a22(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = ia6fe039ff9eeefd2(cx, fp.wrapping_add(0), v2[0], v2[1], v9, a1[0], a1[1]);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ia04b38249bd0ccd7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v68: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v102: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v120: R<2>;
	'b5: {
		v8 = k;
		v23 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v24 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<4> = splat64(a2 as u64); i9aff54ab43dd0f8b(cx, fp.wrapping_add(3584), v8[0], v8[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], v23[0], v23[1]) };
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i714a28c407b99ab6(cx, fp.wrapping_add(3584), v31[0], v31[1], a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }); ia5e558a9d3066d08(cx, fp.wrapping_add(3584), v31[0], v31[1], a0, a1, a2, 2u32, c0[0], c0[1]) };
						v43 = { let c0: R<2> = and_r(v25, splat(1023u32 as u32)); id7b3e245c1b726b4(cx, fp.wrapping_add(5632), v31[0], v31[1], a0, v41[0], v41[1], c0[0], c0[1], 8u32) };
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<2, 4>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i724962b965c161ff(cx, fp.wrapping_add(3584), v109[0], v109[1], a0, a1, a2, 1u32, v98[0], v98[1]);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v120 = add_r(v98, splat(1u32 as u32));
									(v97, v98, v99) = (v116, v120, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<2, 4>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn ia07f5a77230c2271(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `cache_open_open`'s chunk of every lane.
pub(super) unsafe fn ia0883fbc7b969288(cx: Cx) {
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
	i3983b20ac88d37d1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_rowsout`'s chunk of every lane.
pub(super) unsafe fn ia0b078cae79a9ecb(cx: Cx) {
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
	i7d42d2e1b07a0df8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_semi_count_inner`, called.
pub(super) unsafe extern "C" fn ia0b11f3f20d30207(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: R<2>;
	let mut v159: u32;
	let mut v163: R<2>;
	let mut v165: R<4>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(25088), v11[0], v11[1]);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v11, v104);
			v106 = bic_r(v11, v105);
			v107 = any(&v106);
			if v107 {
				v110 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v111 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v106[0], v106[1], v57, v110);
				v113 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v114 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v106[0], v106[1], v57, v113);
				v115 = v71.wrapping_add(20u64);
				v116 = (((v115 as u64)) as *const u32).read_unaligned();
				v117 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v106[0], v106[1], v57, v116);
				v118 = (((v74 as u64)) as *const u32).read_unaligned();
				v119 = { let c0: R<4> = splat64(v111 as u64); let c1: R<4> = splat64(v114 as u64); i44ef0edeed15b263(cx, fp.wrapping_add(25088), v106[0], v106[1], c0[0], c0[1], c0[2], c0[3], v117, c1[0], c1[1], c1[2], c1[3], v97[0], v97[1], v118, 3u32) };
				v121 = ceq_r(v119, splat(4294967295u32 as u32));
				v122 = and_r(v106, v121);
				v123 = orr_r(v105, v122);
				v124 = bic_r(v106, v123);
				v125 = any(&v124);
				if v125 {
					v128 = (fp as u64).wrapping_add(20736);
					v129 = v71.wrapping_add(24u64);
					v130 = (((v129 as u64)) as *const u32).read_unaligned();
					v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v130);
					v133 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v134 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v133);
					v136 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v138 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v140 = (((v71.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v141 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v140);
					v142 = (fp as u64).wrapping_add(22528);
					i18dec6e21a19207b(cx, fp.wrapping_add(25088), v124[0], v124[1], v71, v131, v134, 8u32, v136, v138, v141);
					v144 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 56);
					core::ptr::copy((v142 as u64) as *const u8, (v128 as u64) as *mut u8, 56);
					v148 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v149 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v148);
					v151 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v152 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v151);
					v153 = (((v115 as u64)) as *const u32).read_unaligned();
					v154 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v153);
					v155 = (((v129 as u64)) as *const u32).read_unaligned();
					v156 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v155);
					v157 = i181ef92f840ac49a(cx, fp.wrapping_add(25088), v124[0], v124[1], v57, v111, v149, v152, v154, v156, v128, v114, v97[0], v97[1], v119[0], v119[1], 3u32);
					v159 = (((v114.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v97), splat(3u32 as u32))));
					v165 = add64(splat64(v114 as u64), cat_w(v163, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v114 as u64))) as *mut u8, v163, 1, v124, orr_r(splat(805306368u32 as u32), v157));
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

