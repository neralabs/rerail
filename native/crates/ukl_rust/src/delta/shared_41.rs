//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_encplan`, called.
pub(super) unsafe fn iaba0be67f63795d2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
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
	let mut v151: R<2>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v154: u32;
	let mut v157: i64;
	let mut v160: i32;
	let mut v164: u32;
	let mut v237: u32;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v106: u32;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v204: R<2>;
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
	let mut v205: R<2>;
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
	let mut v246: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v225: u32;
	let mut v296: u32;
	let mut v361: u64;
	let mut v362: i64;
	let mut v363: i64;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v709: R<2>;
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v214: R<2>;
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
	let mut v672: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v746: R<2>;
	let mut v750: R<2>;
	let mut v748: bool;
	let mut v305: R<2>;
	let mut v431: u64;
	let mut v424: u64;
	let mut v425: u64;
	let mut v426: u64;
	let mut v427: u64;
	let mut v429: u64;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v751: R<2>;
	let mut v752: bool;
	let mut v754: u32;
	let mut v756: u32;
	let mut v767: u64;
	let mut v769: bool;
	let mut v432: u64;
	let mut v433: bool;
	let mut v687: u32;
	let mut v688: u32;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v806: u32;
	let mut v773: R<2>;
	let mut v435: bool;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v776: u32;
	let mut v778: u32;
	let mut v780: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v783: u32;
	let mut v797: u64;
	let mut v799: bool;
	let mut v803: R<2>;
	let mut v441: R<2>;
	let mut v442: u32;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v445: bool;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v554: u32;
	let mut v555: u32;
	let mut v565: u32;
	let mut v566: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v579: u64;
	let mut v582: R<4>;
	let mut v583: R<2>;
	let mut v585: u32;
	let mut v586: u32;
	let mut v593: u32;
	let mut v601: u64;
	let mut v604: u64;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v613: u32;
	let mut v614: u32;
	let mut v621: u32;
	let mut v629: u64;
	let mut v631: R<4>;
	let mut v634: R<4>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v637: bool;
	let mut v638: u64;
	let mut v639: u64;
	let mut v476: u64;
	let mut v478: u32;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v645: u32;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v651: u32;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v658: u32;
	let mut v659: R<2>;
	let mut v517: u64;
	let mut v518: u32;
	let mut v510: u64;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v486: u32;
	let mut v487: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<4>;
	let mut v515: R<2>;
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
		v18 = R([vdupq_n_u32(0); 2]);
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
						i486d90799ff647f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v47, v72, v82);
						v85 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v85 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
						v87 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v47 as u64) as *const u8, (v87 as u64) as *mut u8, 104);
						v89 = (cx.fp as u64).wrapping_add(57392);
						v90 = (((v89 as u64)) as *const u32).read_unaligned();
						i4dc96d681bdb3ccd(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v83, v90.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v82).wrapping_mul(128u32)));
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
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v48, v184);
								v187 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 88);
								v189 = (cx.fp as u64).wrapping_add(59904);
								i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v185, 4294967295u32);
								v191 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 248);
								v193 = (cx.fp as u64).wrapping_add(57856);
								id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v189);
								v195 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 64);
								v197 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v193 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v199 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v197 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v201 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v47, v172, v199, 0u32, v150, 0u32, v169, a2);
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
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v263);
								v266 = (cx.fp as u64).wrapping_add(60928);
								if any(&v233) { core::ptr::copy((v266 as u64) as *const u8, (v264 as u64) as *mut u8, 88); }
								v268 = v56.wrapping_add(v250);
								if any(&v233) { core::ptr::copy((v47 as u64) as *const u8, (v252 as u64) as *mut u8, 104); }
								v270 = (((base_on(&v233, (v254 as u64)) as u64)) as *const u32).read_unaligned();
								v271 = (((base_on(&v233, (v256 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v233, (v48.wrapping_add(((v270.wrapping_add(v268.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v282 = (cx.fp as u64).wrapping_add(15616);
								ib8eb58d4bc109402(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v264, v281);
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
							v302 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a1, v47, v287, v251, v295, v234, v301, 0u32, a2);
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
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v48, v320);
									v323 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
									v325 = (cx.fp as u64).wrapping_add(59904);
									i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v321, 4294967295u32);
									v327 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
									v329 = (cx.fp as u64).wrapping_add(57856);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v325);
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
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v351);
									v354 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v354 as u64) as *const u8, (v352 as u64) as *mut u8, 88);
									core::ptr::copy((v352 as u64) as *const u8, (v342 as u64) as *mut u8, 88);
									v357 = if5e030ff0364c3df(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v46, v56, v234);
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
													i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, 0u32, v60, v397);
													v400 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v400 as u64) as *const u8, (v398 as u64) as *mut u8, 88);
													v402 = (cx.fp as u64).wrapping_add(32256);
													i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v398, 4294967295u32);
													v404 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v404 as u64) as *const u8, (v402 as u64) as *mut u8, 248);
													v406 = (cx.fp as u64).wrapping_add(30208);
													id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v402);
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
														v435 = ib25502631899919f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, v60);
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
																						i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, a0, v234, v486, v60, v496);
																						core::ptr::copy((v400 as u64) as *const u8, (v497 as u64) as *mut u8, 88);
																						v500 = (cx.fp as u64).wrapping_add(46080);
																						i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v497, 4294967295u32);
																						core::ptr::copy((v404 as u64) as *const u8, (v500 as u64) as *mut u8, 248);
																						v503 = (cx.fp as u64).wrapping_add(44032);
																						id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v500);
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
													v574 = and_r(v567, ceq_r(and_r(and_r(v568, splat(if ((v357 != 2u32)) { u32::MAX } else { 0 })), splat(if v566 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v575 = and_r(v448, v574);
													v576 = any(&v575);
													if v576 {
														'b126: {
															v579 = (cx.fp as u64).wrapping_add(43520);
															v582 = add64(splat64(v375 as u64), mul64(cat_w(v447, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v583 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
															v585 = (((v311 as u64)) as *const u32).read_unaligned();
															v586 = (((v313 as u64)) as *const u32).read_unaligned();
															v593 = (words2(add_r(splat(v585 as u32), mul_r(add_r(splat(v234.wrapping_mul(v586).wrapping_add(0u32).wrapping_mul(6u32) as u32), v583), splat(128u32 as u32))))[first(&v575) & 7] as u32);
															i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v48, v593);
															core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
															i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v321, 4294967295u32);
															core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
															id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v325);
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
																v621 = (words2(add_r(splat(v613 as u32), mul_r(add_r(splat(v234.wrapping_mul(v614).wrapping_add(0u32).wrapping_mul(6u32) as u32), v611), splat(128u32 as u32))))[first(&v606) & 7] as u32);
																i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v48, v621);
																core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
																i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v321, 4294967295u32);
																core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
																id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v325);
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
														v637 = (words2(cne_r(v447, splat(1u32 as u32)))[first(&v575) & 7] != 0);
														v638 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v579, v604, v637);
														v639 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v308, v308, false);
														if ((v638 < v639)) {
															core::ptr::copy((v579 as u64) as *const u8, (v338 as u64) as *mut u8, 64);
															core::ptr::copy((v604 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															v645 = (words2(bsl_r(v606, splat(18u32 as u32), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v646 = bsl_r(v575, splat(v645 as u32), splat(0u32 as u32));
															v648 = ceq_r(v447, splat(0u32 as u32));
															v649 = bic_r(v575, v648);
															v651 = (words2(bsl_r(v649, splat(1u32 as u32), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v652 = bsl_r(v575, splat(v651 as u32), splat(0u32 as u32));
															v653 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															v654 = bsl_r(v575, v653, splat(0u32 as u32));
															v655 = ld_u32(base_on(&v606, 0u64.wrapping_add((v375 as u64))), ix_on(v606, v447), 4);
															v658 = (words2(bsl_r(v606, add_r(v655, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v575) & 7] as u32);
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
									(((a1.wrapping_add(((v237.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v416)] as u32));
									(((a1.wrapping_add(((v237.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v416)] as u32));
									v670 = v237.wrapping_add(8u32);
									v671 = (words2(v419)[first(&v416) & 7] as u32);
									v672 = id4e951c240a13688(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v416, a1, v47, v670, v338, 0u32, v234, v671, 0u32, a2);
									v674 = ceq_r(v672, R([vdupq_n_u32(0); 2]));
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
												v688 = (words2(v420)[first(&v683) & 7] as u32);
												v689 = id4e951c240a13688(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v683, a1, v47, v687, v340, 0u32, v234, v688, 0u32, a2);
												v691 = bsl_r(v683, ceq_r(v689, R([vdupq_n_u32(0); 2])), v681);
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
							i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v722);
							v725 = (cx.fp as u64).wrapping_add(76288);
							if any(&v709) { core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88); }
							v727 = (cx.fp as u64).wrapping_add(59904);
							i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
							v729 = (cx.fp as u64).wrapping_add(88064);
							if any(&v709) { core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248); }
							v731 = (cx.fp as u64).wrapping_add(57856);
							id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
							v733 = (cx.fp as u64).wrapping_add(85504);
							if any(&v709) { core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64); }
							v735 = (cx.fp as u64).wrapping_add(70656);
							if any(&v709) { core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64); }
							v737 = (cx.fp as u64).wrapping_add(13312);
							if any(&v709) { core::ptr::copy((v735 as u64) as *const u8, (v737 as u64) as *mut u8, 64); }
							v739 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v714, v737, 1u32, v710, 0u32, 0u32, a2);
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
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v756.wrapping_add(v719.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
									i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
									core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
									core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
									core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
									v767 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v735 as u64) as *const u8, (v767 as u64) as *mut u8, 64);
									v769 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v754, v767, 1u32, v710, 1u32, 0u32, a2);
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
											i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v781.wrapping_add(v778.wrapping_mul(v783).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
											i1d7d44ae2424c137(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
											core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
											id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
											core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
											core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
											v797 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v735 as u64) as *const u8, (v797 as u64) as *mut u8, 64);
											v799 = iedf1cd8658843748(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v776, v797, 0u32, v778, 0u32, 0u32, a2);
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

/// `wv_claimant`, called.
pub(super) unsafe fn iac0c447aa026ebae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: u32, a10: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<2>;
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
	let mut v47: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = iac526fa6dc74a09a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a1, a4, a6, a8, a9);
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
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, v54, a9);
			v56 = ie85c5aab841888e6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, a4, a6, a8, a9, a10);
			v57 = i0ef2cf6e55c6e65e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ld_u32(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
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

/// `wv_counts`, called.
pub(super) unsafe fn iac526fa6dc74a09a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = i5f7fbb290d92393d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe fn iac91f2a7828db66d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v54 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v77 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe fn iacb39b1657f49205(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	v4 = k;
	v20 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v4);
	v22 = and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(15u32 as u32));
	v24 = i190366a4936d29b8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
	v29 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v22), 8u32);
	v31 = cge_r(v22, splat(8u32 as u32));
	v32 = bic_r(v4, v31);
	v33 = (!0u64);
	return and_r(v29, bsl_w(v32, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v22, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v33 as u64)));
}

/// `wv_known_mask`, called.
pub(super) unsafe fn iace62d17b2abb666(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v29 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11)));
					v30 = add_r(a1, splat(v29 as u32));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return v15;
	}
}

/// `house_header_items_inner`, called.
pub(super) unsafe fn iad04096f67045bbc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v110: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 2])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words2(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_kills`, called.
pub(super) unsafe fn iad1cbec140829369(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = ib21ccdf9e20db8ea(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = ib08ded87c3b57bfe(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `ch_bound`, called.
pub(super) unsafe fn iad623a22340fbd12(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `wave_seed_open_items_inner`, called.
pub(super) unsafe fn iad700bc1bde2ade4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v110: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 2])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words2(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `named_blocks_named_blocks`'s chunk of every lane.
pub(super) unsafe fn iae01e9eb85cd4622(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i545c3ecdc37ae3cb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `phase_freeze`, called.
pub(super) unsafe fn iae04e7eb4139eb33(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (cx.fp as u64).wrapping_add(6912);
	idfbfbd1117623065(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0);
	v20 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 216);
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (cx.fp as u64).wrapping_add(13824);
	ib58f5c8bfff4796d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a0, a1);
	v31 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 240);
	v33 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `merge_encsum_inner`, called.
pub(super) unsafe fn iae0969a23172dcbe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
			i3c31f9e0ff724fbb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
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
			i7146784786cd6205(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i6c5076f26b18b29a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i9b40207e68d9aa15(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `drop_parts_header_inner`, called.
pub(super) unsafe fn iae2f4a061312648a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(8u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ibcd23dee0089aece(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_stats`, called.
pub(super) unsafe fn iae51aa8e8a056abc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((cx.fp as u64).wrapping_add(3584), 280);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 280), l64(a2), &v1, 280);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v37); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v39); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = iaa677c3874e3e397(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32(add64(v25, v35), v44);
				v84 = lda_u32(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = i8827454afa855c4f(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i3b0abaf5e8ec49dd(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = i0fc419c96cf7253d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = i0fc419c96cf7253d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 2]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_gate_lowest_items_n`, called.
pub(super) unsafe fn iaede6246965e1025(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: bool;
	let mut v20: u32;
	let mut v21: bool;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v32: u32;
	let mut v33: bool;
	let mut v37: bool;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v13);
		v16 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v17 = (v16 != 0u32);
		if v17 {
			v20 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v21 = (v20 == 0u32);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v17;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v27 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			v31 = v28;
			break 'b6;
		} else {
			v31 = v24;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((a2 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 4u32);
		if v33 {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v33;
			break 'b9;
		}
	}
	'b12: {
		if v37 {
			v40 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v43 = v40;
			break 'b12;
		} else {
			v43 = 0u32;
			break 'b12;
		}
	}
	return v43;
}

/// `wave_filter_write_items_inner`, called.
pub(super) unsafe fn iaf4114349586ba2c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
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
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v111 = bsl_r(v57, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v57, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v57, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v57, v103);
							if v105 {
								v131 = a1.wrapping_add((((v74.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v132 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v104, 176);
								v135 = (((v131.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v136 = (l64(v132)[first(&v104) & 7] as u64);
								v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v104, v136, v135);
								v139 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v142 = v139;
								break 'b25;
							} else {
								v142 = v42;
								break 'b25;
							}
						}
						v144 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v142 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v81, a3, v144);
						if v58 {
							v147 = v74.wrapping_add(1u32);
							if v58 {
								if ((v147 < v45)) {
									v74 = v147;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_key_hash`, called.
pub(super) unsafe fn iaf64f1cc314a8f44(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v31: R<2>;
	let mut v55: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v18 = eor_r(splat(2654435769u32 as u32), a0);
			(v24, v25, v26) = (v1, 0u32, v18);
			'l3: loop {
				'b9: {
					v27 = any(&v24);
					if v27 {
						v34 = clt_r(splat(v25 as u32), a2);
						v35 = and_r(v24, v34);
						v36 = any(&v35);
						if v36 {
							v42 = lda_u64(add64(a1, splat64((((v25 as u64)).wrapping_mul(8u64)) as u64)), v35);
							v43 = v42;
							v47 = bsl_r(v35, mul_r(eor_r(v26, (lo::<2, 4>(v43))), splat(2246822519u32 as u32)), v26);
							v52 = bsl_r(v35, mul_r(eor_r(v47, (lo::<2, 4>(shr64(v43, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v26);
							if v36 {
								v55 = v25.wrapping_add(1u32);
								(v24, v25, v26) = (v35, v55, v52);
								continue 'l3;
							} else {
								v29 = v52;
								break 'b9;
							}
						} else {
							v29 = v26;
							break 'b9;
						}
					} else {
						v29 = v26;
						break 'b9;
					}
				}
				v31 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
				v22 = v31;
				break 'b4;
			}
		} else {
			v20 = i92fd2f3da8ca9a58(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, v12, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

