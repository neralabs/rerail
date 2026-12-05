//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b13584673d3c648(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v70: bool;
	let mut v72: u32;
	let mut v82: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v96: bool;
	let mut v114: u32;
	let mut v117: i64;
	let mut v120: i32;
	let mut v124: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: i64;
	let mut v133: i32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v140: i64;
	let mut v143: i32;
	let mut v147: u32;
	let mut v98: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v240: R<1>;
	let mut v154: u32;
	let mut v157: i64;
	let mut v160: i32;
	let mut v164: u32;
	let mut v237: u32;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v106: u32;
	let mut v169: u32;
	let mut v170: R<1>;
	let mut v204: R<1>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u64;
	let mut v268: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v281: u32;
	let mut v282: u64;
	let mut v284: u64;
	let mut v287: u32;
	let mut v288: u32;
	let mut v291: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: bool;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v295: u32;
	let mut v308: u64;
	let mut v309: u64;
	let mut v311: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v320: u32;
	let mut v321: u64;
	let mut v323: u64;
	let mut v325: u64;
	let mut v327: u64;
	let mut v329: u64;
	let mut v331: u64;
	let mut v333: u64;
	let mut v335: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u32;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u32;
	let mut v246: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v225: u32;
	let mut v296: u32;
	let mut v361: u64;
	let mut v362: i64;
	let mut v363: i64;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v709: R<1>;
	let mut v710: u32;
	let mut v711: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v301: u32;
	let mut v367: i64;
	let mut v368: u64;
	let mut v369: i64;
	let mut v421: bool;
	let mut v699: u32;
	let mut v713: u32;
	let mut v714: u32;
	let mut v715: u64;
	let mut v717: u64;
	let mut v718: u32;
	let mut v719: u32;
	let mut v722: u32;
	let mut v723: u64;
	let mut v725: u64;
	let mut v727: u64;
	let mut v729: u64;
	let mut v731: u64;
	let mut v733: u64;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: bool;
	let mut v217: u32;
	let mut v302: bool;
	let mut v375: u64;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v385: u64;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u32;
	let mut v397: u32;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v404: u64;
	let mut v406: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u32;
	let mut v670: u32;
	let mut v671: u32;
	let mut v672: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v746: R<1>;
	let mut v750: R<1>;
	let mut v748: bool;
	let mut v305: R<1>;
	let mut v431: u64;
	let mut v424: u64;
	let mut v425: u64;
	let mut v426: u64;
	let mut v427: u64;
	let mut v429: u64;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v754: u32;
	let mut v756: u32;
	let mut v767: u64;
	let mut v769: bool;
	let mut v432: u64;
	let mut v433: bool;
	let mut v687: u32;
	let mut v688: u32;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v806: u32;
	let mut v773: R<1>;
	let mut v435: bool;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v776: u32;
	let mut v778: u32;
	let mut v780: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v783: u32;
	let mut v797: u64;
	let mut v799: bool;
	let mut v803: R<1>;
	let mut v441: R<1>;
	let mut v442: u32;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v445: bool;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v554: u32;
	let mut v555: u32;
	let mut v565: u32;
	let mut v566: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v579: u64;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v585: u32;
	let mut v586: u32;
	let mut v593: u32;
	let mut v601: u64;
	let mut v604: u64;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: u32;
	let mut v614: u32;
	let mut v621: u32;
	let mut v629: u64;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v637: bool;
	let mut v638: u64;
	let mut v639: u64;
	let mut v476: u64;
	let mut v478: u32;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v651: u32;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v517: u64;
	let mut v518: u32;
	let mut v510: u64;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v486: u32;
	let mut v487: u64;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v545: u32;
	let mut v489: u32;
	let mut v490: u32;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u64;
	let mut v503: u64;
	let mut v507: u32;
	let mut v532: u64;
	let mut v525: u64;
	let mut v526: u64;
	let mut v527: u64;
	let mut v528: u64;
	let mut v530: u64;
	let mut v534: u64;
	let mut v536: u32;
	let mut v539: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(240u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v70 = (0u32 < v52);
		if v70 {
			v72 = 0u32;
			'l3: loop {
				v82 = 0u32;
				'l5: loop {
					'b16: {
						v83 = (cx.fp as u64).wrapping_add(12544);
						i7c20a8a9ffc253d6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v47, v72, v82);
						v85 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v85 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
						v87 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v47 as u64) as *const u8, (v87 as u64) as *mut u8, 104);
						v89 = (cx.fp as u64).wrapping_add(57392);
						v90 = (((v89 as u64)) as *const u32).read_unaligned();
						i6501c5b840028fe9(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v83, v90.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v82).wrapping_mul(128u32)));
						v96 = any(&v9);
						if v96 {
							v98 = v82.wrapping_add(1u32);
							if v96 {
								if ((v98 < 2u32)) {
									v82 = v98;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v96 {
						v106 = v72.wrapping_add(1u32);
						if v96 {
							if ((v106 < v52)) {
								v72 = v106;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v75 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v76 = (v75 as u32);
	if ((v54 == 2u32)) {
		v114 = v76.wrapping_add(8u32);
		v117 = (((v114 & ((!3u32)))) as i64);
		v120 = (((a1.wrapping_add(((v114 as u64))) as u64)) as *const i32).read_unaligned();
		v124 = (v117.wrapping_add((((v120 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v56)) {
			(v150, v151) = (0u32, v18);
			'l17: loop {
				'b33: {
					v154 = v124.wrapping_add(v150.wrapping_mul(24u32)).wrapping_add(16u32);
					v157 = (((v154 & ((!7u32)))) as i64);
					v160 = (((a1.wrapping_add(((v154 as u64))) as u64)) as *const i32).read_unaligned();
					v164 = (v157.wrapping_add((((v160 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v58)) {
						(v169, v170) = (0u32, v151);
						'l32: loop {
							'b52: {
								v172 = v164.wrapping_add(v169.wrapping_mul(64u32));
								v173 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v47 as u64) as *const u8, (v173 as u64) as *mut u8, 104);
								v175 = (cx.fp as u64).wrapping_add(57384);
								v176 = (((v175 as u64)) as *const u32).read_unaligned();
								v177 = (cx.fp as u64).wrapping_add(57440);
								v178 = (((v177 as u64)) as *const u32).read_unaligned();
								v184 = v176.wrapping_add(v150.wrapping_mul(v178).wrapping_add(v169).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v185 = (cx.fp as u64).wrapping_add(67840);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v48, v184);
								v187 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 88);
								v189 = (cx.fp as u64).wrapping_add(59904);
								i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v185, 4294967295u32);
								v191 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 248);
								v193 = (cx.fp as u64).wrapping_add(57856);
								ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v189);
								v195 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 64);
								v197 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v193 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v199 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v197 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v201 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v47, v172, v199, 0u32, v150, 0u32, v169, a2);
								if ((!v201)) {
									v210 = orr_r(v170, v9);
									v213 = v210;
									break 'b52;
								} else {
									v213 = v170;
									break 'b52;
								}
							}
							v214 = bic_r(v9, v213);
							v215 = any(&v214);
							if v215 {
								v217 = v169.wrapping_add(1u32);
								if v215 {
									if ((v217 < v58)) {
										(v169, v170) = (v217, v213);
										continue 'l32;
									} else {
										v204 = v213;
										break 'b33;
									}
								} else {
									v204 = v213;
									break 'b33;
								}
							} else {
								v204 = v213;
								break 'b33;
							}
						}
					} else {
						v204 = v151;
						break 'b33;
					}
				}
				v205 = bic_r(v9, v204);
				v206 = any(&v205);
				if v206 {
					v225 = v150.wrapping_add(1u32);
					if v206 {
						if ((v225 < v56)) {
							(v150, v151) = (v225, v204);
							continue 'l17;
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
	} else {
		'b19: {
			v127 = v76.wrapping_add(32u32);
			v128 = (!7u32);
			v130 = (((v127 & v128)) as i64);
			v133 = (((a1.wrapping_add(((v127 as u64))) as u64)) as *const i32).read_unaligned();
			v137 = (v130.wrapping_add((((v133 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v138 = v76.wrapping_add(40u32);
			v140 = (((v138 & v128)) as i64);
			v143 = (((a1.wrapping_add(((v138 as u64))) as u64)) as *const i32).read_unaligned();
			v147 = (v140.wrapping_add((((v143 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v56)) {
				(v233, v234, v235) = (v9, 0u32, v18);
				'l18: loop {
					'b49: {
						v237 = v137.wrapping_add(v234.wrapping_mul(136u32));
						if ((v54 == 3u32)) {
							'b46: {
								v250 = v52.wrapping_add(v234);
								v251 = (cx.fp as u64).wrapping_add(13568);
								v252 = (cx.fp as u64).wrapping_add(57344);
								if any(&v233) { core::ptr::copy((v47 as u64) as *const u8, (v252 as u64) as *mut u8, 104); }
								v254 = (cx.fp as u64).wrapping_add(57384);
								v255 = (((base_on(&v233, (v254 as u64)) as u64)) as *const u32).read_unaligned();
								v256 = (cx.fp as u64).wrapping_add(57440);
								v257 = (((base_on(&v233, (v256 as u64)) as u64)) as *const u32).read_unaligned();
								v263 = v255.wrapping_add(v234.wrapping_mul(v257).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v264 = (cx.fp as u64).wrapping_add(17664);
								i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v263);
								v266 = (cx.fp as u64).wrapping_add(60928);
								if any(&v233) { core::ptr::copy((v266 as u64) as *const u8, (v264 as u64) as *mut u8, 88); }
								v268 = v56.wrapping_add(v250);
								if any(&v233) { core::ptr::copy((v47 as u64) as *const u8, (v252 as u64) as *mut u8, 104); }
								v270 = (((base_on(&v233, (v254 as u64)) as u64)) as *const u32).read_unaligned();
								v271 = (((base_on(&v233, (v256 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v233, (v48.wrapping_add(((v270.wrapping_add(v268.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v282 = (cx.fp as u64).wrapping_add(15616);
								ic2f97cb679ad8c04(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v264, v281);
								v284 = (cx.fp as u64).wrapping_add(80896);
								if any(&v233) { core::ptr::copy((v284 as u64) as *const u8, (v282 as u64) as *mut u8, 64); }
								if any(&v233) { core::ptr::copy((v282 as u64) as *const u8, (v251 as u64) as *mut u8, 64); }
								v287 = v237.wrapping_add(8u32);
								v288 = (((base_on(&v233, (v251 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v288 == 5u32)) {
									v295 = 2u32;
									break 'b46;
								} else {
									v295 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								v296 = (((base_on(&v233, (v251 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v296 == 5u32)) {
									v301 = v250;
									break 'b67;
								} else {
									v301 = 0u32;
									break 'b67;
								}
							}
							v302 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a1, v47, v287, v251, v295, v234, v301, 0u32, a2);
							if ((!v302)) {
								v305 = orr_r(v235, v233);
								v246 = v305;
								break 'b49;
							} else {
								v246 = v235;
								break 'b49;
							}
						} else {
							v291 = any(&v233);
							if v291 {
								'b59: {
									v308 = (cx.fp as u64).wrapping_add(13312);
									v309 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
									v311 = (cx.fp as u64).wrapping_add(57384);
									v312 = (((v311 as u64)) as *const u32).read_unaligned();
									v313 = (cx.fp as u64).wrapping_add(57440);
									v314 = (((v313 as u64)) as *const u32).read_unaligned();
									v320 = v312.wrapping_add(v234.wrapping_mul(v314).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v321 = (cx.fp as u64).wrapping_add(67840);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v48, v320);
									v323 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
									v325 = (cx.fp as u64).wrapping_add(59904);
									i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v321, 4294967295u32);
									v327 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
									v329 = (cx.fp as u64).wrapping_add(57856);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v325);
									v331 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
									v333 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
									v335 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v333 as u64) as *const u8, (v335 as u64) as *mut u8, 64);
									core::ptr::copy((v335 as u64) as *const u8, (v308 as u64) as *mut u8, 64);
									v338 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v308 as u64) as *const u8, (v338 as u64) as *mut u8, 64);
									v340 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v308 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v342 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
									v344 = (((v311 as u64)) as *const u32).read_unaligned();
									v345 = (((v313 as u64)) as *const u32).read_unaligned();
									v351 = v344.wrapping_add(v234.wrapping_mul(v345).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v352 = (cx.fp as u64).wrapping_add(25344);
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v351);
									v354 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v354 as u64) as *const u8, (v352 as u64) as *mut u8, 88);
									core::ptr::copy((v352 as u64) as *const u8, (v342 as u64) as *mut u8, 88);
									v357 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v46, v56, v234);
									if ((v60 > 16u32)) {
										v361 = (cx.fp as u64).wrapping_add(22536);
										v362 = (((v361 as u64)) as *const i64).read_unaligned();
										v363 = (((v342 as u64)) as *const i64).read_unaligned();
										if ((v362 >= v363)) {
											v367 = (((v361 as u64)) as *const i64).read_unaligned();
											v368 = (v367 as u64);
											v369 = (((v342 as u64)) as *const i64).read_unaligned();
											if ((v368.wrapping_sub(((v369 as u64))) >= 262144u64)) {
												'b91: {
													v375 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v375 as u64) as *mut u8, 0, 12);
													(((v375 as u64)) as *mut u32).write_unaligned(1u32);
													v378 = (cx.fp as u64).wrapping_add(28932);
													(((v378 as u64)) as *mut u32).write_unaligned(3u32);
													v380 = (cx.fp as u64).wrapping_add(28936);
													(((v380 as u64)) as *mut u32).write_unaligned(4u32);
													v382 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v382 as u64) as *mut u8, 0, 12);
													(((v382 as u64)) as *mut u32).write_unaligned(3u32);
													v385 = (cx.fp as u64).wrapping_add(29444);
													(((v385 as u64)) as *mut u32).write_unaligned(4u32);
													v387 = (cx.fp as u64).wrapping_add(29448);
													(((v387 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
													v390 = (((v311 as u64)) as *const u32).read_unaligned();
													v391 = (((v313 as u64)) as *const u32).read_unaligned();
													v397 = v390.wrapping_add(v234.wrapping_mul(v391).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v398 = (cx.fp as u64).wrapping_add(40192);
													i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, 0u32, v60, v397);
													v400 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v400 as u64) as *const u8, (v398 as u64) as *mut u8, 88);
													v402 = (cx.fp as u64).wrapping_add(32256);
													i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v398, 4294967295u32);
													v404 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v404 as u64) as *const u8, (v402 as u64) as *mut u8, 248);
													v406 = (cx.fp as u64).wrapping_add(30208);
													ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v402);
													v408 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v408 as u64) as *const u8, (v406 as u64) as *mut u8, 64);
													v410 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v406 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
													v412 = (((v410 as u64)) as *const u32).read_unaligned();
													if ((v412 == 0u32)) {
														v431 = 0u64;
														break 'b91;
													} else {
														v424 = (cx.fp as u64).wrapping_add(57392);
														v425 = (((v424 as u64)) as *const u64).read_unaligned();
														v426 = (cx.fp as u64).wrapping_add(57400);
														v427 = (((v426 as u64)) as *const u64).read_unaligned();
														v429 = 8u64.wrapping_mul(v425.wrapping_add(v427));
														v431 = v429;
														break 'b91;
													}
												}
												'b105: {
													v432 = v431.wrapping_add(128u64);
													v433 = (v357 != 0u32);
													if v433 {
														v435 = i9c2169dd34b93450(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, v60);
														v436 = bsl_r(v233, splat(if v435 { u32::MAX } else { 0 }), splat(if v433 { u32::MAX } else { 0 }));
														v439 = v436;
														break 'b105;
													} else {
														v439 = splat(if v433 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v291 {
														(v441, v442, v443, v444) = (v233, 0u32, splat64(v432 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v445 = (v442 > 0u32);
																if v445 {
																	v454 = bsl_r(v441, splat(if ((v357 == 0u32)) { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
																	v457 = v454;
																	break 'b118;
																} else {
																	v457 = splat(if v445 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v458 = v457;
																v459 = bic_r(v441, v458);
																v460 = (v442 == 1u32);
																if v460 {
																	v463 = bsl_r(v459, splat(if ((v357 != 2u32)) { u32::MAX } else { 0 }), splat(if v460 { u32::MAX } else { 0 }));
																	v466 = v463;
																	break 'b125;
																} else {
																	v466 = splat(if v460 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v469 = orr_r(v457, and_r(v466, v439));
																v470 = and_r(v441, v469);
																v471 = bic_r(v441, v470);
																v472 = bic_r(v471, v235);
																v473 = any(&v472);
																if v473 {
																	'b136: {
																		v476 = ((v442 as u64)).wrapping_mul(4u64);
																		v478 = (((v375.wrapping_add(v476) as u64)) as *const u32).read_unaligned();
																		if v473 {
																			v517 = v382.wrapping_add(v476);
																			v518 = (((v517 as u64)) as *const u32).read_unaligned();
																			if ((v478 < v518)) {
																				(v486, v487) = (v478, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
																						v489 = (((v311 as u64)) as *const u32).read_unaligned();
																						v490 = (((v313 as u64)) as *const u32).read_unaligned();
																						v496 = v489.wrapping_add(v234.wrapping_mul(v490).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v486).wrapping_mul(128u32));
																						v497 = (cx.fp as u64).wrapping_add(54016);
																						i8f346840d07683b7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, a0, v234, v486, v60, v496);
																						core::ptr::copy((v400 as u64) as *const u8, (v497 as u64) as *mut u8, 88);
																						v500 = (cx.fp as u64).wrapping_add(46080);
																						i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v497, 4294967295u32);
																						core::ptr::copy((v404 as u64) as *const u8, (v500 as u64) as *mut u8, 248);
																						v503 = (cx.fp as u64).wrapping_add(44032);
																						ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v500);
																						core::ptr::copy((v408 as u64) as *const u8, (v503 as u64) as *mut u8, 64);
																						core::ptr::copy((v503 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
																						v507 = (((v410 as u64)) as *const u32).read_unaligned();
																						if ((v507 == 0u32)) {
																							v532 = 0u64;
																							break 'b146;
																						} else {
																							v525 = (cx.fp as u64).wrapping_add(57392);
																							v526 = (((v525 as u64)) as *const u64).read_unaligned();
																							v527 = (cx.fp as u64).wrapping_add(57400);
																							v528 = (((v527 as u64)) as *const u64).read_unaligned();
																							v530 = 8u64.wrapping_mul(v526.wrapping_add(v528));
																							v532 = v530;
																							break 'b146;
																						}
																					}
																					v534 = v487.wrapping_add(v532.wrapping_add(128u64));
																					if v473 {
																						v536 = v486.wrapping_add(1u32);
																						if v473 {
																							v539 = (((v517 as u64)) as *const u32).read_unaligned();
																							if ((v536 < v539)) {
																								(v486, v487) = (v536, v534);
																								continue 'l139;
																							} else {
																								v510 = v534;
																								break 'b136;
																							}
																						} else {
																							v510 = v534;
																							break 'b136;
																						}
																					} else {
																						v510 = v534;
																						break 'b136;
																					}
																				}
																			} else {
																				v510 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v510 = 0u64;
																			break 'b136;
																		}
																	}
																	v512 = lt64(splat64(v510 as u64), v443);
																	v513 = and_r(v472, v512);
																	v514 = bsl_w(v513, splat64(v510 as u64), v443);
																	v515 = bsl_r(v513, splat(v442 as u32), v444);
																	(v481, v482) = (v514, v515);
																	break 'b133;
																} else {
																	(v481, v482) = (v443, v444);
																	break 'b133;
																}
															}
															v483 = bic_r(v441, v235);
															v484 = any(&v483);
															if v484 {
																v545 = v442.wrapping_add(1u32);
																if v484 {
																	if ((v545 < 3u32)) {
																		(v441, v442, v443, v444) = (v483, v545, v481, v482);
																		continue 'l112;
																	} else {
																		v447 = v482;
																		break 'b113;
																	}
																} else {
																	v447 = v482;
																	break 'b113;
																}
															} else {
																v447 = v482;
																break 'b113;
															}
														}
													} else {
														v447 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v448 = bic_r(v233, v235);
												v449 = any(&v448);
												if v449 {
													core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
													v554 = (((v311 as u64)) as *const u32).read_unaligned();
													v555 = (((v313 as u64)) as *const u32).read_unaligned();
													v565 = (((v48.wrapping_add(((v554.wrapping_add(v234.wrapping_mul(v555).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v566 = (v565 != 0u32);
													v567 = clt_r(v447, splat(3u32 as u32));
													v568 = ceq_r(v447, splat(1u32 as u32));
													v574 = and_r(v567, ceq_r(and_r(and_r(v568, splat(if ((v357 != 2u32)) { u32::MAX } else { 0 })), splat(if v566 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v575 = and_r(v448, v574);
													v576 = any(&v575);
													if v576 {
														'b126: {
															v579 = (cx.fp as u64).wrapping_add(43520);
															v582 = add64(splat64(v375 as u64), mul64(cat_w(v447, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v583 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
															v585 = (((v311 as u64)) as *const u32).read_unaligned();
															v586 = (((v313 as u64)) as *const u32).read_unaligned();
															v593 = (words1(add_r(splat(v585 as u32), mul_r(add_r(splat(v234.wrapping_mul(v586).wrapping_add(0u32).wrapping_mul(6u32) as u32), v583), splat(128u32 as u32))))[first(&v575) & 7] as u32);
															i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v48, v593);
															core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
															i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v321, 4294967295u32);
															core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
															ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v325);
															core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
															core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
															v601 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v333 as u64) as *const u8, (v601 as u64) as *mut u8, 64);
															core::ptr::copy((v601 as u64) as *const u8, (v579 as u64) as *mut u8, 64);
															v604 = (cx.fp as u64).wrapping_add(47616);
															v605 = v568;
															v606 = bic_r(v575, v605);
															v607 = any(&v606);
															if v607 {
																v610 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v606, v447), 4);
																v611 = add_r(v610, splat(1u32 as u32));
																core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
																v613 = (((v311 as u64)) as *const u32).read_unaligned();
																v614 = (((v313 as u64)) as *const u32).read_unaligned();
																v621 = (words1(add_r(splat(v613 as u32), mul_r(add_r(splat(v234.wrapping_mul(v614).wrapping_add(0u32).wrapping_mul(6u32) as u32), v611), splat(128u32 as u32))))[first(&v606) & 7] as u32);
																i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v48, v621);
																core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
																i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v321, 4294967295u32);
																core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
																ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v325);
																core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
																core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
																v629 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v333 as u64) as *const u8, (v629 as u64) as *mut u8, 64);
																v631 = bsl_w(v606, splat64(v629 as u64), splat64(v579 as u64));
																v634 = v631;
																break 'b126;
															} else {
																v634 = splat64(v579 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v634); core::ptr::copy(f[first(&v575) & 7] as *const u8, (v604 as u64) as *mut u8, 64); }
														v637 = (words1(cne_r(v447, splat(1u32 as u32)))[first(&v575) & 7] != 0);
														v638 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v579, v604, v637);
														v639 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v308, v308, false);
														if ((v638 < v639)) {
															core::ptr::copy((v579 as u64) as *const u8, (v338 as u64) as *mut u8, 64);
															core::ptr::copy((v604 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															v645 = (words1(bsl_r(v606, splat(18u32 as u32), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v646 = bsl_r(v575, splat(v645 as u32), splat(0u32 as u32));
															v648 = ceq_r(v447, splat(0u32 as u32));
															v649 = bic_r(v575, v648);
															v651 = (words1(bsl_r(v649, splat(1u32 as u32), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v652 = bsl_r(v575, splat(v651 as u32), splat(0u32 as u32));
															v653 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															v654 = bsl_r(v575, v653, splat(0u32 as u32));
															v655 = ld_u32(base_on(&v606, 0u64.wrapping_add((v375 as u64))), ix_on(v606, v447), 4);
															v658 = (words1(bsl_r(v606, add_r(v655, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v659 = bsl_r(v575, splat(v658 as u32), splat(0u32 as u32));
															(v416, v417, v418, v419, v420) = (v448, v646, v652, v654, v659);
															break 'b59;
														} else {
															(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v421 = any(&v416);
								if v421 {
									(((a1.wrapping_add(((v237.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v417)[last(&v416)] as u32));
									(((a1.wrapping_add(((v237.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v416)] as u32));
									v670 = v237.wrapping_add(8u32);
									v671 = (words1(v419)[first(&v416) & 7] as u32);
									v672 = i27e8a24b263ae175(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v416, a1, v47, v670, v338, 0u32, v234, v671, 0u32, a2);
									v674 = ceq_r(v672, R([vdupq_n_u32(0); 1]));
									v675 = and_r(v416, v674);
									v676 = orr_r(v235, v675);
									v677 = bic_r(v416, v676);
									v678 = any(&v677);
									if v678 {
										'b100: {
											v681 = cne_r(v417, splat(0u32 as u32));
											v682 = v681;
											v683 = and_r(v677, v682);
											v684 = any(&v683);
											if v684 {
												v687 = v237.wrapping_add(72u32);
												v688 = (words1(v420)[first(&v683) & 7] as u32);
												v689 = i27e8a24b263ae175(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v683, a1, v47, v687, v340, 0u32, v234, v688, 0u32, a2);
												v691 = bsl_r(v683, ceq_r(v689, R([vdupq_n_u32(0); 1])), v681);
												v694 = v691;
												break 'b100;
											} else {
												v694 = v681;
												break 'b100;
											}
										}
										v695 = v694;
										v696 = and_r(v677, v695);
										v697 = orr_r(v676, v696);
										v246 = v697;
										break 'b49;
									} else {
										v246 = v676;
										break 'b49;
									}
								} else {
									v246 = v235;
									break 'b49;
								}
							} else {
								v246 = v235;
								break 'b49;
							}
						}
					}
					v247 = bic_r(v233, v246);
					v248 = any(&v247);
					if v248 {
						v699 = v234.wrapping_add(1u32);
						if v248 {
							if ((v699 < v56)) {
								(v233, v234, v235) = (v247, v699, v246);
								continue 'l18;
							} else {
								v240 = v246;
								break 'b19;
							}
						} else {
							v240 = v246;
							break 'b19;
						}
					} else {
						v240 = v246;
						break 'b19;
					}
				}
			} else {
				v240 = v18;
				break 'b19;
			}
		}
		v241 = bic_r(v9, v240);
		v242 = any(&v241);
		if v242 {
			if v242 {
				if v70 {
					(v709, v710, v711) = (v241, 0u32, v240);
					'l62: loop {
						'b86: {
							v713 = v147.wrapping_add(v710.wrapping_mul(200u32));
							v714 = v713.wrapping_add(8u32);
							v715 = (cx.fp as u64).wrapping_add(57344);
							if any(&v709) { core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104); }
							v717 = (cx.fp as u64).wrapping_add(57392);
							v718 = (((base_on(&v709, (v717 as u64)) as u64)) as *const u32).read_unaligned();
							v719 = 2u32.wrapping_mul(v710);
							v722 = v718.wrapping_add(v719.wrapping_add(0u32).wrapping_mul(128u32));
							v723 = (cx.fp as u64).wrapping_add(67840);
							i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v722);
							v725 = (cx.fp as u64).wrapping_add(76288);
							if any(&v709) { core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88); }
							v727 = (cx.fp as u64).wrapping_add(59904);
							i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
							v729 = (cx.fp as u64).wrapping_add(88064);
							if any(&v709) { core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248); }
							v731 = (cx.fp as u64).wrapping_add(57856);
							ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
							v733 = (cx.fp as u64).wrapping_add(85504);
							if any(&v709) { core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64); }
							v735 = (cx.fp as u64).wrapping_add(70656);
							if any(&v709) { core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64); }
							v737 = (cx.fp as u64).wrapping_add(13312);
							if any(&v709) { core::ptr::copy((v735 as u64) as *const u8, (v737 as u64) as *mut u8, 64); }
							v739 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v714, v737, 1u32, v710, 0u32, 0u32, a2);
							if ((!v739)) {
								v746 = orr_r(v711, v709);
								v750 = v746;
								break 'b86;
							} else {
								v748 = any(&v709);
								if v748 {
									v754 = v713.wrapping_add(72u32);
									core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104);
									v756 = (((v717 as u64)) as *const u32).read_unaligned();
									i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v756.wrapping_add(v719.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
									i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
									core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
									ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
									core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
									core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
									v767 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v735 as u64) as *const u8, (v767 as u64) as *mut u8, 64);
									v769 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v754, v767, 1u32, v710, 1u32, 0u32, a2);
									if ((!v769)) {
										v773 = orr_r(v711, v709);
										v750 = v773;
										break 'b86;
									} else {
										if v748 {
											v776 = v713.wrapping_add(136u32);
											v778 = v56.wrapping_add(v62).wrapping_add(v710);
											core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104);
											v780 = (cx.fp as u64).wrapping_add(57384);
											v781 = (((v780 as u64)) as *const u32).read_unaligned();
											v782 = (cx.fp as u64).wrapping_add(57440);
											v783 = (((v782 as u64)) as *const u32).read_unaligned();
											i1c1026197fa8a051(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v781.wrapping_add(v778.wrapping_mul(v783).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
											i6a6a9952e428ebf2(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
											core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
											ia5b0966202514193(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
											core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
											core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
											v797 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v735 as u64) as *const u8, (v797 as u64) as *mut u8, 64);
											v799 = i093df7e0734c8dda(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v776, v797, 0u32, v778, 0u32, 0u32, a2);
											if ((!v799)) {
												v803 = orr_r(v711, v709);
												v750 = v803;
												break 'b86;
											} else {
												v750 = v711;
												break 'b86;
											}
										} else {
											v750 = v711;
											break 'b86;
										}
									}
								} else {
									v750 = v711;
									break 'b86;
								}
							}
						}
						v751 = bic_r(v709, v750);
						v752 = any(&v751);
						if v752 {
							v806 = v710.wrapping_add(1u32);
							if v752 {
								if ((v806 < v52)) {
									(v709, v710, v711) = (v751, v806, v750);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bb25669ef7289a1(cx: Cx) {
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
	i74eae2be93f4a24c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8bd7f2978d18cfbd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> i32 {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u64;
	let mut v24: i64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: i32;
	let mut v42: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: i32;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v80: bool;
	let mut v103: u32;
	let mut v67: u32;
	let mut v75: bool;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: bool;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v84: u32;
	let mut v97: i32;
	let mut v98: i32;
	let mut v99: R<1>;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v24 = idda4197ce97cd3db(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v23);
				v26 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v22, ((v24 as u64)));
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v30 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = (((v30 as u32)) & v36);
	(v50, v51, v52) = (v38, v10, v16);
	'l7: loop {
		'b14: {
			v56 = (if true { AtomicU32::from_ptr((v34.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v56 == 0u32)) {
				v59 = orr_r(v51, v4);
				(v62, v63) = (v59, (0i64 as i32));
				break 'b14;
			} else {
				'b19: {
					if v20 {
						v80 = true;
						break 'b19;
					} else {
						v80 = v20;
						break 'b19;
					}
				}
				'b25: {
					if v80 {
						v67 = 0u32;
						'l24: loop {
							v69 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, v19, v56.wrapping_sub(1u32), v67);
							v70 = idda4197ce97cd3db(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v67);
							v71 = (v69 == v70);
							v72 = bic_r(v4, v51);
							v73 = any(&v72);
							if v73 {
								v84 = v67.wrapping_add(1u32);
								if v73 {
									'b34: {
										v87 = (v84 < v18);
										if v87 {
											v90 = if any(&v72) { v71 } else { v87 };
											v93 = v90;
											break 'b34;
										} else {
											v93 = v87;
											break 'b34;
										}
									}
									if v93 {
										v67 = v84;
										continue 'l24;
									} else {
										v75 = v71;
										break 'b25;
									}
								} else {
									v75 = v71;
									break 'b25;
								}
							} else {
								v75 = v71;
								break 'b25;
							}
						}
					} else {
						v75 = true;
						break 'b25;
					}
				}
				v76 = bic_r(v4, v51);
				if v75 {
					v97 = i00af975da1904932(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v76, v19, v50);
					v98 = if any(&v76) { v97 } else { v52 };
					v99 = orr_r(v51, v76);
					(v62, v63) = (v99, v98);
					break 'b14;
				} else {
					(v62, v63) = (v51, v52);
					break 'b14;
				}
			}
		}
		v64 = bic_r(v4, v62);
		v65 = any(&v64);
		if v65 {
			v103 = (v50.wrapping_add(1u32) & v36);
			if v65 {
				(v50, v51, v52) = (v103, v62, v63);
				continue 'l7;
			} else {
				return v63;
			}
		} else {
			return v63;
		}
	}
}

/// `ukl_sg_inclusive_sum_ref`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c5821a51e3d5802(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: u32;
	v0 = k;
	(v6, v7) = (a0, 1u32);
	'l1: loop {
		v8 = { let v = words1(v6); let l = words1(splat(v7 as u32)); let b = bits(&v0); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
		v9 = iota(cx.lid0 % 32);
		v11 = cge_r(v9, splat(v7 as u32));
		v12 = bic_r(v0, v11);
		v13 = bsl_r(v12, v6, v8);
		v15 = cge_r(a1, splat(v7 as u32));
		v16 = and_r(v0, v15);
		v18 = bsl_r(v16, add_r(v6, v13), v6);
		v19 = any(&v0);
		if v19 {
			v21 = v7.wrapping_shl(1u32 as u32);
			if v19 {
				if ((v21 < 8u32)) {
					(v6, v7) = (v18, v21);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `sk_few_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c59ec35b7441ac7(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<2>;
	let mut v72: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

/// `drop_parts_drop_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8c65128eb70ea730(cx: Cx) {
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
	ib9e42c593c715c40(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d3b75f757adcf0e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d77c9441117a4bb(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	v1 = k;
	v13 = fla((cx.fp as u64).wrapping_add(2816), 8);
	zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let i = words1(iota(0)); stj_u32(v1, v16, |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(2820), 8);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 1]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = i02534042422cd217(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v34, a0, a1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v40, v44, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v56, 0u32, v37, splat(4u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v54, (lo::<1, 2>(v57))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v62 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
			v63 = lda_u64(v55, v51);
			v64 = i55f78b1e73e4946f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v63, 0u32, v37, splat(2u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v62, (lo::<1, 2>(v64))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d8102c5a3d4b387(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v111: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v220: bool;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v140: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v222: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v168: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v180: R<1>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v300: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v303: R<1>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v264: R<2>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v312: bool;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v276: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v691: R<2>;
	let mut v693: R<1>;
	let mut v695: R<2>;
	let mut v696: R<1>;
	let mut v698: R<1>;
	let mut v701: R<2>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v334: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v314: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v511: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v717: R<1>;
	let mut v718: R<2>;
	let mut v720: R<2>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v726: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v729: R<1>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v710: R<1>;
	let mut v711: R<2>;
	let mut v348: bool;
	let mut v533: bool;
	let mut v512: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v738: bool;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v350: R<2>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v740: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v794: R<1>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<2>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v542: R<2>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v556: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v569: R<2>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v752: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v761: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v774: R<2>;
	let mut v782: R<2>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v741: R<1>;
	let mut v742: R<2>;
	let mut v743: R<1>;
	let mut v809: bool;
	let mut v382: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v582: R<1>;
	let mut v599: R<1>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v787: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v811: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v614: bool;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v812: R<2>;
	let mut v813: R<1>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v486: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v616: R<2>;
	let mut v828: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v639: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v644: R<1>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v668: R<2>;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v442: bool;
	let mut v681: R<1>;
	let mut v866: R<1>;
	let mut v870: R<2>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v830: R<1>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v835: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v848: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v882: R<1>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v470: R<2>;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v483: R<1>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v45 = lda_u32(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v49 = lda_u32(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v53 = lda_u32(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v57 = lda_u32(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v61 = lda_u64(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v65 = lda_u64(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v69 = lda_u64(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 1]));
				v94 = lo::<1, 2>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 1])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<1, 2>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = ibbc488da1248e81d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v133 = mul64(v130, cat_w((lo::<1, 2>(v65)), R([vdupq_n_u32(0); 1])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v140 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v145 = sub64(v124, add64(v140, shr64(v133, (16u64 as u32) % 64)));
										v148 = bsl_w(v126, sub64(v145, v69), v124);
										v151 = v148;
										break 'b25;
									} else {
										v151 = v124;
										break 'b25;
									}
								}
								v153 = mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), v92);
								v155 = ge64(v153, add64(v91, splat64(64u64 as u64)));
								v159 = orr_r(v155, ge64(v91, add64(v153, v92)));
								v160 = and_r(v117, v159);
								v161 = bic_r(v117, v160);
								v163 = ge64(v153, v91);
								v164 = bic_r(v161, v163);
								v168 = shlv64(v151, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v153, v91))), R([vdupq_n_u32(0); 1]))), splat(63)));
								v176 = bsl_w(v117, orr_r(v108, bsl_w(v161, bsl_w(v164, shrv64(v151, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v91, v153))), R([vdupq_n_u32(0); 1]))), splat(63))), v168), splat64(0u64 as u64))), v108);
								v177 = bic_r(v117, v79);
								v178 = any(&v177);
								if v178 {
									v180 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v177, v180, v176);
									continue 'l6;
								} else {
									v111 = v176;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v184 = ceq_r(v41, splat(2u32 as u32));
				v185 = and_r(v87, v184);
				v186 = any(&v185);
				if v186 {
					v192 = ceq_r(a4, splat(0u32 as u32));
					v193 = bic_r(v185, v192);
					v194 = bsl_r(v193, v53, v45);
					v196 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v197 = cat_w(v194, R([vdupq_n_u32(0); 1]));
					v199 = lo::<1, 2>(bsl_w(v185, { let w0 = l64(v196); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v200 = add64(v196, splat64(63u64 as u64));
					v202 = add64(bsl_w(v185, { let w0 = l64(v200); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v205 = lt64(v202, cat_w(v57, R([vdupq_n_u32(0); 1])));
					v206 = bic_r(v185, v205);
					v208 = bsl_r(v206, v57, (lo::<1, 2>(v202)));
					(v217, v218, v219) = (v185, v199, v85);
					'l17: loop {
						'b28: {
							v220 = any(&v217);
							if v220 {
								v228 = clt_r(v218, v208);
								v229 = and_r(v217, v228);
								v230 = any(&v229);
								if v230 {
									'b38: {
										v233 = i1246d1ecdcbb77fe(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v229, a0, a3, v218);
										v234 = and_r(v229, v192);
										v235 = bic_r(v229, v192);
										v236 = any(&v234);
										if v236 {
											v239 = ibbc488da1248e81d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v234, a0, a3, v233);
											v240 = v239;
											v242 = sub64(v240, v61);
											v245 = v242;
											break 'b38;
										} else {
											v245 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v247 = bsl_w(v235, cat_w(v233, R([vdupq_n_u32(0); 1])), v245);
									v249 = mul64(cat_w(v218, R([vdupq_n_u32(0); 1])), v197);
									v251 = ge64(v249, add64(v196, splat64(64u64 as u64)));
									v255 = orr_r(v251, ge64(v196, add64(v249, v197)));
									v256 = and_r(v229, v255);
									v257 = bic_r(v229, v256);
									v259 = ge64(v249, v196);
									v260 = bic_r(v257, v259);
									v264 = shlv64(v247, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v249, v196))), R([vdupq_n_u32(0); 1]))), splat(63)));
									v272 = bsl_w(v229, orr_r(v219, bsl_w(v257, bsl_w(v260, shrv64(v247, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v196, v249))), R([vdupq_n_u32(0); 1]))), splat(63))), v264), splat64(0u64 as u64))), v219);
									v273 = bic_r(v229, v84);
									v274 = any(&v273);
									if v274 {
										v276 = add_r(v218, splat(1u32 as u32));
										(v217, v218, v219) = (v273, v276, v272);
										continue 'l17;
									} else {
										v222 = v272;
										break 'b28;
									}
								} else {
									v222 = v219;
									break 'b28;
								}
							} else {
								v222 = v219;
								break 'b28;
							}
						}
						v223 = bic_r(v185, v84);
						v224 = bsl_w(v223, v222, v86);
						v225 = orr_r(v84, v223);
						(v211, v212, v213) = (v225, v222, v224);
						break 'b18;
					}
				} else {
					(v211, v212, v213) = (v84, v85, v86);
					break 'b18;
				}
			}
			v214 = bic_r(v87, v211);
			v215 = any(&v214);
			if v215 {
				'b37: {
					v280 = ceq_r(v41, splat(4u32 as u32));
					v281 = and_r(v214, v280);
					v282 = any(&v281);
					if v282 {
						'b40: {
							v286 = lda_u64(add64(a0, splat64(240u64 as u64)), v281);
							v288 = ceq_r(a4, splat(0u32 as u32));
							v289 = and_r(v281, v288);
							v290 = any(&v289);
							if v290 {
								v300 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v309, v310, v311) = (v289, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v312 = any(&v309);
										if v312 {
											v318 = cgt_r(sub_r(v310, v311), splat(1u32 as u32));
											v319 = and_r(v309, v318);
											v320 = any(&v319);
											if v320 {
												v324 = R(core::array::from_fn(|r| vshlq_u32(add_r(v311, v310).0[r], vdupq_n_s32(-1))));
												v326 = lda_u32(add64(a3, splat64(24u64 as u64)), v319);
												v328 = lda_u32(add64(a3, splat64(28u64 as u64)), v319);
												v334 = lda_u64(add64(v286, cat_w(add_r(add_r(v326, mul_r(v324, v328)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v319);
												v336 = ge64(v300, v334);
												v337 = and_r(v319, v336);
												v338 = bic_r(v319, v336);
												v339 = bsl_r(v337, v324, v311);
												v340 = bsl_r(v338, v324, v310);
												v341 = bic_r(v319, v211);
												(v309, v310, v311) = (v341, v340, v339);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v314 = bic_r(v289, v211);
									(v344, v345, v346, v347) = (v314, v311, v24, v212);
									'l59: loop {
										'b76: {
											v348 = any(&v344);
											if v348 {
												v355 = clt_r(v345, v57);
												v356 = and_r(v344, v355);
												v357 = any(&v356);
												if v357 {
													'b96: {
														v361 = lda_u32(add64(a3, splat64(24u64 as u64)), v356);
														v363 = lda_u32(add64(a3, splat64(28u64 as u64)), v356);
														v365 = add_r(v361, mul_r(v345, v363));
														v369 = lda_u64(add64(v286, cat_w(add_r(v365, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v356);
														v370 = add64(v300, splat64(64u64 as u64));
														v372 = ge64(v369, v370);
														v373 = and_r(v356, v372);
														v374 = orr_r(v346, v373);
														v375 = bic_r(v356, v374);
														v376 = bic_r(v375, v211);
														v377 = any(&v376);
														if v377 {
															v382 = lda_u64(add64(v286, cat_w(v365, R([vdupq_n_u32(0); 1]))), v376);
															v386 = lda_u64(add64(v286, cat_w(add_r(v365, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v376);
															v387 = v386;
															v388 = v382;
															v389 = sub64(v387, v388);
															v390 = { let w0 = l64(v389); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v392 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v390)));
															v393 = mul_r(v345, splat(128u32 as u32));
															v394 = sub_r(v49, v393);
															v396 = clt_r(splat(128u32 as u32), v394);
															v397 = bic_r(v376, v396);
															v398 = bsl_r(v397, v394, splat(128u32 as u32));
															v400 = ceq_r(v392, splat(0u32 as u32));
															v401 = and_r(v376, v400);
															v402 = bic_r(v376, v374);
															v403 = bic_r(v402, v401);
															v404 = bic_r(v403, v211);
															v405 = any(&v404);
															if v405 {
																'b108: {
																	v411 = ge64(v369, v300);
																	v412 = bic_r(v404, v411);
																	v413 = any(&v412);
																	if v413 {
																		v416 = sub64(v300, v369);
																		v417 = cat_w(v392, R([vdupq_n_u32(0); 1]));
																		v420 = bsl_r(v412, (lo::<1, 2>(bsl_w(v412, { let w0 = l64(v416); let w1 = l64(v417); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(0u32 as u32));
																		v423 = v420;
																		break 'b108;
																	} else {
																		v423 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v424 = add64(v300, splat64(63u64 as u64));
																v425 = sub64(v424, v369);
																v426 = cat_w(v392, R([vdupq_n_u32(0); 1]));
																v429 = add_r((lo::<1, 2>(bsl_w(v404, { let w0 = l64(v425); let w1 = l64(v426); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v431 = clt_r(v398, v429);
																v432 = bic_r(v404, v431);
																v433 = bsl_r(v432, v429, v398);
																v435 = lt64(v424, v369);
																v436 = and_r(v404, v435);
																v437 = bsl_r(v436, splat(0u32 as u32), v433);
																(v439, v440, v441) = (v404, v423, v347);
																'l114: loop {
																	v442 = any(&v439);
																	if v442 {
																		v445 = clt_r(v440, v437);
																		v446 = and_r(v439, v445);
																		v447 = any(&v446);
																		if v447 {
																			v451 = ibbc488da1248e81d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v446, a0, a3, add_r(v393, v440));
																			v453 = sub64(v451, v388);
																			v456 = add64(v369, mul64(cat_w(v440, R([vdupq_n_u32(0); 1])), v426));
																			v457 = ge64(v456, v370);
																			v461 = orr_r(v457, ge64(v300, add64(v456, v426)));
																			v462 = and_r(v446, v461);
																			v463 = bic_r(v446, v462);
																			v465 = ge64(v456, v300);
																			v466 = bic_r(v463, v465);
																			v470 = shlv64(v453, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v456, v300))), R([vdupq_n_u32(0); 1]))), splat(63)));
																			v478 = bsl_w(v446, orr_r(v441, bsl_w(v463, bsl_w(v466, shrv64(v453, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v300, v456))), R([vdupq_n_u32(0); 1]))), splat(63))), v470), splat64(0u64 as u64))), v441);
																			v479 = bic_r(v446, v211);
																			v480 = any(&v479);
																			if v480 {
																				v483 = add_r(v440, splat(1u32 as u32));
																				(v439, v440, v441) = (v479, v483, v478);
																				continue 'l114;
																			} else {
																				v408 = v478;
																				break 'b96;
																			}
																		} else {
																			v408 = v441;
																			break 'b96;
																		}
																	} else {
																		v408 = v441;
																		break 'b96;
																	}
																}
															} else {
																v408 = v347;
																break 'b96;
															}
														} else {
															v408 = v347;
															break 'b96;
														}
													}
													if v377 {
														v486 = add_r(v345, splat(1u32 as u32));
														(v344, v345, v346, v347) = (v376, v486, v374, v408);
														continue 'l59;
													} else {
														v350 = v408;
														break 'b76;
													}
												} else {
													v350 = v347;
													break 'b76;
												}
											} else {
												v350 = v347;
												break 'b76;
											}
										}
										v351 = bsl_w(v314, v350, v213);
										v352 = orr_r(v211, v314);
										(v303, v304, v305) = (v352, v350, v351);
										break 'b40;
									}
								}
							} else {
								(v303, v304, v305) = (v211, v212, v213);
								break 'b40;
							}
						}
						v306 = bic_r(v281, v303);
						v307 = any(&v306);
						if v307 {
							'b61: {
								v490 = cgt_r(v45, splat(0u32 as u32));
								v491 = and_r(v306, v490);
								v492 = any(&v491);
								if v492 {
									v496 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v497 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v499 = lo::<1, 2>(bsl_w(v491, { let w0 = l64(v496); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v500 = add64(v496, splat64(63u64 as u64));
									v502 = add64(bsl_w(v491, { let w0 = l64(v500); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v505 = lt64(v502, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v506 = bic_r(v491, v505);
									v508 = bsl_r(v506, v57, (lo::<1, 2>(v502)));
									(v530, v531, v532) = (v491, v499, v304);
									'l60: loop {
										v533 = any(&v530);
										if v533 {
											v536 = clt_r(v531, v508);
											v537 = and_r(v530, v536);
											v538 = any(&v537);
											if v538 {
												v542 = mul64(cat_w(v531, R([vdupq_n_u32(0); 1])), v497);
												v544 = lda_u32(add64(a3, splat64(24u64 as u64)), v537);
												v546 = lda_u32(add64(a3, splat64(28u64 as u64)), v537);
												v551 = lda_u64(add64(v286, cat_w(add_r(v544, mul_r(v531, v546)), R([vdupq_n_u32(0); 1]))), v537);
												v552 = v551;
												v554 = sub64(v552, v61);
												v556 = ge64(v542, add64(v496, splat64(64u64 as u64)));
												v560 = orr_r(v556, ge64(v496, add64(v542, v497)));
												v561 = and_r(v537, v560);
												v562 = bic_r(v537, v561);
												v564 = ge64(v542, v496);
												v565 = bic_r(v562, v564);
												v569 = shlv64(v554, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v542, v496))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v577 = bsl_w(v537, orr_r(v532, bsl_w(v562, bsl_w(v565, shrv64(v554, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v496, v542))), R([vdupq_n_u32(0); 1]))), splat(63))), v569), splat64(0u64 as u64))), v532);
												v578 = bic_r(v537, v303);
												v579 = any(&v578);
												if v579 {
													v582 = add_r(v531, splat(1u32 as u32));
													(v530, v531, v532) = (v578, v582, v577);
													continue 'l60;
												} else {
													v511 = v577;
													break 'b61;
												}
											} else {
												v511 = v532;
												break 'b61;
											}
										} else {
											v511 = v532;
											break 'b61;
										}
									}
								} else {
									v511 = v304;
									break 'b61;
								}
							}
							v512 = cat_w(v57, R([vdupq_n_u32(0); 1]));
							v518 = mul64(add64(shr64(add64(mul64(v512, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v520 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v521 = add64(v520, splat64(64u64 as u64));
							v523 = ge64(v518, v521);
							v524 = and_r(v306, v523);
							v525 = bsl_w(v524, v511, v305);
							v526 = orr_r(v303, v524);
							v527 = bic_r(v306, v526);
							v528 = any(&v527);
							if v528 {
								'b89: {
									v586 = lt64(v518, v520);
									v587 = and_r(v527, v586);
									v588 = bic_r(v527, v586);
									v589 = any(&v587);
									if v589 {
										v592 = sub64(v520, v518);
										v593 = cat_w(v53, R([vdupq_n_u32(0); 1]));
										v595 = lo::<1, 2>(bsl_w(v587, { let w0 = l64(v592); let w1 = l64(v593); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v598 = v595;
										break 'b89;
									} else {
										v598 = splat(v28 as u32);
										break 'b89;
									}
								}
								v599 = bsl_r(v588, splat(0u32 as u32), v598);
								v601 = sub64(add64(v520, splat64(63u64 as u64)), v518);
								v602 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v605 = add_r((lo::<1, 2>(bsl_w(v527, { let w0 = l64(v601); let w1 = l64(v602); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v607 = clt_r(v57, v605);
								v608 = bic_r(v527, v607);
								v609 = bsl_r(v608, v605, v57);
								(v611, v612, v613) = (v527, v599, v511);
								'l97: loop {
									'b111: {
										v614 = any(&v611);
										if v614 {
											v621 = clt_r(v612, v609);
											v622 = and_r(v611, v621);
											v623 = any(&v622);
											if v623 {
												v627 = lda_u32(add64(a3, splat64(24u64 as u64)), v622);
												v629 = lda_u32(add64(a3, splat64(28u64 as u64)), v622);
												v631 = add_r(v627, mul_r(v612, v629));
												v635 = lda_u64(add64(v286, cat_w(add_r(v631, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v622);
												v636 = v635;
												v639 = lda_u64(add64(v286, cat_w(v631, R([vdupq_n_u32(0); 1]))), v622);
												v641 = sub64(v636, v639);
												v642 = { let w0 = l64(v641); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v644 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v642)));
												v648 = lda_u64(add64(v286, cat_w(add_r(v631, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v622);
												v649 = shl64(v648, (7u64 as u32) % 64);
												v651 = orr_r(v649, cat_w(v644, R([vdupq_n_u32(0); 1])));
												v654 = add64(v518, mul64(cat_w(v612, R([vdupq_n_u32(0); 1])), v602));
												v655 = ge64(v654, v521);
												v659 = orr_r(v655, ge64(v520, add64(v654, v602)));
												v660 = and_r(v622, v659);
												v661 = bic_r(v622, v660);
												v663 = ge64(v654, v520);
												v664 = bic_r(v661, v663);
												v668 = shlv64(v651, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v654, v520))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v676 = bsl_w(v622, orr_r(v613, bsl_w(v661, bsl_w(v664, shrv64(v651, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v520, v654))), R([vdupq_n_u32(0); 1]))), splat(63))), v668), splat64(0u64 as u64))), v613);
												v677 = bic_r(v622, v526);
												v678 = any(&v677);
												if v678 {
													v681 = add_r(v612, splat(1u32 as u32));
													(v611, v612, v613) = (v677, v681, v676);
													continue 'l97;
												} else {
													v616 = v676;
													break 'b111;
												}
											} else {
												v616 = v613;
												break 'b111;
											}
										} else {
											v616 = v613;
											break 'b111;
										}
									}
									v617 = bsl_w(v527, v616, v525);
									v618 = orr_r(v526, v527);
									(v293, v294, v295) = (v618, v616, v617);
									break 'b37;
								}
							} else {
								(v293, v294, v295) = (v526, v511, v525);
								break 'b37;
							}
						} else {
							(v293, v294, v295) = (v303, v304, v305);
							break 'b37;
						}
					} else {
						(v293, v294, v295) = (v211, v212, v213);
						break 'b37;
					}
				}
				v296 = bic_r(v214, v293);
				v297 = any(&v296);
				if v297 {
					'b58: {
						v685 = ceq_r(v41, splat(5u32 as u32));
						v686 = and_r(v296, v685);
						v687 = any(&v686);
						if v687 {
							'b63: {
								v691 = lda_u64(add64(a0, splat64(240u64 as u64)), v686);
								v693 = lda_u32(add64(a0, splat64(296u64 as u64)), v686);
								v695 = add64(v691, cat_w(v693, R([vdupq_n_u32(0); 1])));
								v696 = mul_r(splat(8u32 as u32), a5);
								v698 = lda_u32(add64(a0, splat64(304u64 as u64)), v686);
								v701 = add64(v695, cat_w(mul_r(v696, v698), R([vdupq_n_u32(0); 1])));
								v703 = ceq_r(a4, splat(1u32 as u32));
								v704 = and_r(v686, v703);
								v705 = any(&v704);
								if v705 {
									v714 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v715 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v717 = lo::<1, 2>(bsl_w(v704, { let w0 = l64(v714); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v718 = add64(v714, splat64(63u64 as u64));
									v720 = add64(bsl_w(v704, { let w0 = l64(v718); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v723 = lt64(v720, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v724 = bic_r(v704, v723);
									v726 = bsl_r(v724, v57, (lo::<1, 2>(v720)));
									(v735, v736, v737) = (v704, v717, v294);
									'l62: loop {
										'b83: {
											v738 = any(&v735);
											if v738 {
												v746 = clt_r(v736, v726);
												v747 = and_r(v735, v746);
												v748 = any(&v747);
												if v748 {
													v752 = mul64(cat_w(v736, R([vdupq_n_u32(0); 1])), v715);
													v756 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v736), R([vdupq_n_u32(0); 1]))), v747);
													v757 = v756;
													v759 = sub64(v757, v61);
													v761 = ge64(v752, add64(v714, splat64(64u64 as u64)));
													v765 = orr_r(v761, ge64(v714, add64(v752, v715)));
													v766 = and_r(v747, v765);
													v767 = bic_r(v747, v766);
													v769 = ge64(v752, v714);
													v770 = bic_r(v767, v769);
													v774 = shlv64(v759, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v752, v714))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v782 = bsl_w(v747, orr_r(v737, bsl_w(v767, bsl_w(v770, shrv64(v759, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v714, v752))), R([vdupq_n_u32(0); 1]))), splat(63))), v774), splat64(0u64 as u64))), v737);
													v783 = bic_r(v747, v293);
													v784 = any(&v783);
													if v784 {
														v787 = add_r(v736, splat(1u32 as u32));
														(v735, v736, v737) = (v783, v787, v782);
														continue 'l62;
													} else {
														v740 = v782;
														break 'b83;
													}
												} else {
													v740 = v737;
													break 'b83;
												}
											} else {
												v740 = v737;
												break 'b83;
											}
										}
										v741 = bic_r(v704, v293);
										v742 = bsl_w(v741, v740, v295);
										v743 = orr_r(v293, v741);
										(v729, v730, v731) = (v743, v740, v742);
										break 'b63;
									}
								} else {
									(v729, v730, v731) = (v293, v294, v295);
									break 'b63;
								}
							}
							v732 = bic_r(v686, v729);
							v733 = any(&v732);
							if v733 {
								v791 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v792 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v794 = lo::<1, 2>(bsl_w(v732, { let w0 = l64(v791); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v795 = add64(v791, splat64(63u64 as u64));
								v797 = add64(bsl_w(v732, { let w0 = l64(v795); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v800 = lt64(v797, cat_w(v49, R([vdupq_n_u32(0); 1])));
								v801 = bic_r(v732, v800);
								v803 = bsl_r(v801, v49, (lo::<1, 2>(v797)));
								(v806, v807, v808) = (v732, v794, v730);
								'l84: loop {
									'b100: {
										v809 = any(&v806);
										if v809 {
											v816 = clt_r(v807, v803);
											v817 = and_r(v806, v816);
											v818 = any(&v817);
											if v818 {
												v821 = ibbc488da1248e81d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v817, a0, a3, v807);
												v822 = v821;
												(v825, v826, v827) = (v817, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v828 = any(&v825);
														if v828 {
															v860 = clt_r(v826, v827);
															v861 = and_r(v825, v860);
															v862 = any(&v861);
															if v862 {
																v866 = R(core::array::from_fn(|r| vshlq_u32(add_r(v826, v827).0[r], vdupq_n_s32(-1))));
																v870 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v866), R([vdupq_n_u32(0); 1]))), v861);
																v873 = lt64s(v870, v822);
																v874 = and_r(v861, v873);
																v875 = bic_r(v861, v873);
																v877 = bsl_r(v874, add_r(v866, splat(1u32 as u32)), v826);
																v878 = bsl_r(v875, v866, v827);
																v879 = bic_r(v861, v729);
																(v825, v826, v827) = (v879, v877, v878);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v830 = bic_r(v817, v729);
													v832 = mul64(cat_w(v807, R([vdupq_n_u32(0); 1])), v792);
													v833 = cat_w(v826, R([vdupq_n_u32(0); 1]));
													v835 = ge64(v832, add64(v791, splat64(64u64 as u64)));
													v839 = orr_r(v835, ge64(v791, add64(v832, v792)));
													v840 = and_r(v830, v839);
													v841 = bic_r(v830, v840);
													v843 = ge64(v832, v791);
													v844 = bic_r(v841, v843);
													v848 = shlv64(v833, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v832, v791))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v856 = bsl_w(v830, orr_r(v808, bsl_w(v841, bsl_w(v844, shrv64(v833, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v791, v832))), R([vdupq_n_u32(0); 1]))), splat(63))), v848), splat64(0u64 as u64))), v808);
													v857 = any(&v830);
													if v857 {
														v882 = add_r(v807, splat(1u32 as u32));
														(v806, v807, v808) = (v830, v882, v856);
														continue 'l84;
													} else {
														v811 = v856;
														break 'b100;
													}
												}
											} else {
												v811 = v808;
												break 'b100;
											}
										} else {
											v811 = v808;
											break 'b100;
										}
									}
									v812 = bsl_w(v732, v811, v731);
									v813 = orr_r(v729, v732);
									(v708, v709) = (v813, v812);
									break 'b58;
								}
							} else {
								(v708, v709) = (v729, v731);
								break 'b58;
							}
						} else {
							(v708, v709) = (v293, v295);
							break 'b58;
						}
					}
					v710 = bic_r(v296, v708);
					v711 = bsl_w(v710, splat64(0u64 as u64), v709);
					v189 = v711;
					break 'b13;
				} else {
					v189 = v295;
					break 'b13;
				}
			} else {
				v189 = v213;
				break 'b13;
			}
		} else {
			v189 = v86;
			break 'b13;
		}
	}
	return v189;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e06d13d59751453(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = i074277b5f9c7401c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
		v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v9 < v14)) {
			v19 = v9;
			break 'b3;
		} else {
			v19 = v14;
			break 'b3;
		}
	}
	'b6: {
		v20 = i074277b5f9c7401c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
		v21 = ia8e896c71dad6dc3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a1, a2, 2u32, a3);
		v23 = v20.wrapping_add(((v21 as u32)));
		if ((v23 < v19)) {
			v28 = v19;
			break 'b6;
		} else {
			v28 = v23;
			break 'b6;
		}
	}
	'b9: {
		v29 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v28 < v29)) {
			v34 = v28;
			break 'b9;
		} else {
			v34 = v29;
			break 'b9;
		}
	}
	return v34;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e438ea417eea1bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v168: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v181: u32;
	let mut v192: u32;
	let mut v184: u32;
	let mut v235: u32;
	let mut v231: u64;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v249: u32;
	let mut v260: u32;
	let mut v252: u64;
	let mut v254: u64;
	let mut v257: u64;
	let mut v258: u32;
	v24 = k;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (cx.fp as u64).wrapping_add(7936);
	v70 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v72 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v72 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	core::ptr::copy((v70 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v75 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v24, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v24, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v24, v111);
		v113 = bic_r(v24, v112);
		v114 = any(&v113);
		if v114 {
			v126 = cne_r(v94, splat(0u32 as u32));
			v127 = and_r(v113, v126);
			v128 = orr_r(v112, v127);
			v129 = bic_r(v113, v128);
			v130 = any(&v129);
			if v130 {
				'b16: {
					v134 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v69, v134);
					v137 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v69, v137);
					v139 = (cx.fp as u64).wrapping_add(20480);
					v141 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v69, v141);
					v143 = (cx.fp as u64).wrapping_add(24320);
					core::ptr::write_bytes((v143 as u64) as *mut u8, 0, 16);
					(((v143 as u64)) as *mut u64).write_unaligned(v142);
					v146 = (cx.fp as u64).wrapping_add(24328);
					v148 = (((v142.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v146 as u64)) as *mut u32).write_unaligned(v148);
					v150 = (cx.fp as u64).wrapping_add(25088);
					core::ptr::copy((v143 as u64) as *const u8, (v150 as u64) as *mut u8, 16);
					v152 = (cx.fp as u64).wrapping_add(20992);
					core::ptr::copy((v150 as u64) as *const u8, (v152 as u64) as *mut u8, 16);
					core::ptr::copy((v152 as u64) as *const u8, (v139 as u64) as *mut u8, 16);
					if v130 {
						v157 = 0u32;
						'l15: loop {
							'b21: {
								v158 = (cx.fp as u64).wrapping_add(21760);
								v160 = (((v138.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v162 = v160.wrapping_sub(24u32).wrapping_add(v157);
								v163 = (cx.fp as u64).wrapping_add(22528);
								i99296d28017a5fd9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v138, v162);
								v165 = (cx.fp as u64).wrapping_add(26624);
								core::ptr::copy((v165 as u64) as *const u8, (v163 as u64) as *mut u8, 24);
								core::ptr::copy((v163 as u64) as *const u8, (v158 as u64) as *mut u8, 24);
								v168 = iaef9cb2b22e0f242(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v158);
								v169 = i9a2d5c203fa8fb5c(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v139, v158, v168);
								v173 = v135.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v157)) as u64)));
								if ((v169 == 4294967295u32)) {
									v181 = 0u32;
									break 'b21;
								} else {
									v181 = v169;
									break 'b21;
								}
							}
							(((v173 as u64)) as *mut u32).write_unaligned(v181);
							if v130 {
								v184 = v157.wrapping_add(1u32);
								if v130 {
									if ((v184 < 24u32)) {
										v157 = v184;
										continue 'l15;
									} else {
										break 'b16;
									}
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						}
					} else {
						break 'b16;
					}
				}
				'b23: {
					if v130 {
						v192 = 0u32;
						'l22: loop {
							'b32: {
								if ((v192 != 0u32)) {
									if ((v192 != 111u32)) {
										'b39: {
											v231 = (cx.fp as u64).wrapping_add(22016);
											if ((v192 < 111u32)) {
												v247 = v192.wrapping_sub(1u32);
												v251 = v247;
												break 'b39;
											} else {
												v249 = v192.wrapping_sub(2u32);
												v251 = v249;
												break 'b39;
											}
										}
										v252 = (cx.fp as u64).wrapping_add(22784);
										i99296d28017a5fd9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v138, v251);
										v254 = (cx.fp as u64).wrapping_add(26624);
										core::ptr::copy((v254 as u64) as *const u8, (v252 as u64) as *mut u8, 24);
										core::ptr::copy((v252 as u64) as *const u8, (v231 as u64) as *mut u8, 24);
										v257 = iaef9cb2b22e0f242(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v231);
										v258 = i9a2d5c203fa8fb5c(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v139, v231, v257);
										v235 = v258;
										break 'b32;
									} else {
										v235 = 4294967295u32;
										break 'b32;
									}
								} else {
									v235 = 4294967295u32;
									break 'b32;
								}
							}
							v239 = v135.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v192)) as u64)));
							v241 = splat(if ((v235 == 4294967295u32)) { u32::MAX } else { 0 });
							v242 = bic_r(v129, v241);
							v244 = (words1(bsl_r(v242, splat(v235 as u32), splat(0u32 as u32)))[first(&v129) & 7] as u32);
							(((v239 as u64)) as *mut u32).write_unaligned(v244);
							if v130 {
								v260 = v192.wrapping_add(1u32);
								if v130 {
									if ((v260 < 156u32)) {
										v192 = v260;
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				(((v135.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v135.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e49bbdb6a28eddb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v9 = a0.wrapping_add(80u64);
	v11 = and_r(a1, splat(((!3u32)) as u32));
	v13 = add64(splat64(v9 as u64), cat_w(v11, R([vdupq_n_u32(0); 1])));
	v15 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v16 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v11), 1);
	(v18, v19, v20) = (v0, v16, v7);
	'l1: loop {
		'b4: {
			v24 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v25 = and_r(v18, v24);
			v26 = orr_r(v20, v25);
			v27 = bic_r(v18, v26);
			v28 = any(&v27);
			if v28 {
				v32 = and_r(v19, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31))))))));
				v35 = { let a = at(0u64.wrapping_add((v9 as u64)), v11, 1); let xs = words1(v19); let ys = words1(orr_r(v32, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v15.0[r], vdupq_n_u32(31)))))))); let b = bits(&v27); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v37 = ceq_r(v35, v19);
				v38 = and_r(v27, v37);
				v39 = orr_r(v26, v38);
				v40 = bic_r(v27, v39);
				v41 = bsl_r(v40, v35, v19);
				(v44, v45) = (v39, v41);
				break 'b4;
			} else {
				(v44, v45) = (v26, v19);
				break 'b4;
			}
		}
		v46 = bic_r(v18, v44);
		v47 = any(&v46);
		if v47 {
			(v18, v19, v20) = (v46, v45, v44);
			continue 'l1;
		} else {
			return ;
		}
	}
}

