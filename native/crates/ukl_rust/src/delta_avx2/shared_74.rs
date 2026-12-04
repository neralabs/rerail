//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib651098b13ec34c8(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: R<2>;
	let mut v80: R<2>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v89: u32;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v107: R<2>;
	let mut v99: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v121: R<2>;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: R<2>;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1.wrapping_add(((((v61 as u32)) & v37))) as u32), splat(v55 as u32));
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = ife1f43cf1784de7f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1 as u32), splat(a2 as u32), splat(a3 as u32));
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
						v85 = cat_w(v84, R([vdupq_n_u32(0); 1]));
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = sx64(v84);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v179 = bsl_w(v4, orr_r(splat64((((v175 as u64)).wrapping_shl(32u64 as u32)) as u64), v85), splat64(0u64 as u64));
											v121 = v179;
											break 'b15;
										} else {
											v121 = splat64(0u64 as u64);
											break 'b15;
										}
									}
								}
							}
							v122 = bsl_w(v4, v121, splat64(0u64 as u64));
							v107 = v122;
							break 'b12;
						}
					}
					v108 = bsl_w(v4, v107, splat64(0u64 as u64));
					v98 = v108;
					break 'b11;
				} else {
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
					v98 = v96;
					break 'b11;
				}
			}
			v99 = bsl_w(v4, v98, splat64(0u64 as u64));
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib654b27858bd3f30(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: u64;
	let mut v173: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v265: bool;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v250: u32;
	let mut v251: bool;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v325: bool;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v300: bool;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v381: bool;
	let mut v310: R<1>;
	let mut v354: u32;
	let mut v355: bool;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v424: bool;
	let mut v319: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v402: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v376: R<1>;
	let mut v412: R<1>;
	let mut v459: u32;
	let mut v460: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v482: bool;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v629: bool;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v602: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v665: R<1>;
	let mut v666: R<2>;
	let mut v667: R<1>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v696: u32;
	let mut v697: bool;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v1094: u64;
	let mut v1096: u32;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v582: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v725: bool;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v1104: u64;
	let mut v588: u32;
	let mut v589: u32;
	let mut v590: bool;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v598: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: bool;
	let mut v1052: R<1>;
	let mut v595: R<1>;
	let mut v733: R<1>;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v762: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: bool;
	let mut v783: R<1>;
	let mut v785: R<2>;
	let mut v786: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v803: bool;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v831: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: bool;
	let mut v805: R<1>;
	let mut v1048: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v806: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v819: R<2>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v858: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v894: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v895: bool;
	let mut v971: bool;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v903: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v914: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1003: R<1>;
	let mut v1006: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v920: u32;
	let mut v921: u32;
	let mut v922: bool;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: bool;
	let mut v1015: R<1>;
	let mut v1016: u32;
	let mut v1017: u32;
	let mut v1018: bool;
	let mut v1019: R<1>;
	let mut v1022: R<1>;
	let mut v1039: R<1>;
	let mut v1041: R<2>;
	let mut v1042: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v938: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1026: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v939: bool;
	let mut v1036: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v947: R<1>;
	let mut v949: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v959: R<1>;
	let mut v961: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			v153 = cne_r(v121, splat(0u32 as u32));
			v154 = and_r(v140, v153);
			v155 = orr_r(v139, v154);
			v156 = bic_r(v140, v155);
			v157 = any(&v156);
			if v157 {
				'b15: {
					v160 = fla(cx.fp as u64 + 19968, 208);
					v161 = fla(cx.fp as u64 + 26624, 208);
					v163 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
					v164 = bic_r(v156, v163);
					v165 = any(&v164);
					if v165 {
						ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v169 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v169 as u64); 8], &v156, 208);
						break 'b15;
					} else {
						ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v173 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v173 as u64); 8], &v156, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v156, 208);
				v178 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v178);
				v180 = ic5186d2f72b71be0(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
				v182 = (((v179.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v184 = (((v179.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v186 = (((v179.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v187 = v179.wrapping_add(504u64);
				v188 = (((v187 as u64)) as *const u32).read_unaligned();
				(v190, v191, v192) = (v156, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, splat(v180 as u32));
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b28: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v202), 1);
									v206 = add_r(v202, splat(4u32 as u32));
									v209 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v206), 1);
									v210 = add_r(v202, splat(12u32 as u32));
									v213 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v210), 1);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b32: {
											v223 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v205));
											v226 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v223), 1);
											v227 = add_r(v226, splat(20u32 as u32));
											v230 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v227), 1);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (words1(v226)[first(&v233)] as u32);
												v251 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v233, v179, v250);
												v252 = bsl_r(v233, splat(if v251 { u32::MAX } else { 0 }), v231);
												v255 = v252;
												break 'b32;
											} else {
												v255 = v231;
												break 'b32;
											}
										}
										v256 = bsl_r(v218, v255, splat(if false { u32::MAX } else { 0 }));
										v237 = v256;
										break 'b28;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v238 = add_r(v202, splat(8u32 as u32));
								v240 = add64(splat64(v179 as u64), cat_w(v238, R([vdupq_n_u32(0); 1])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								{ let i = words1(v238); stj_u32(v197, v245, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v247 = bic_r(v197, v155);
								v248 = any(&v247);
								if v248 {
									v259 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v259, v245);
									continue 'l16;
								} else {
									(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v265 = any(&v262);
							if v265 {
								v268 = clt_r(v263, splat(v180 as u32));
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									'b39: {
										v274 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v263));
										v275 = add_r(v274, splat(8u32 as u32));
										v277 = add64(splat64(v179 as u64), cat_w(v275, R([vdupq_n_u32(0); 1])));
										v278 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v269, v275), 1);
										v280 = cne_r(and_r(v278, splat(1u32 as u32)), splat(0u32 as u32));
										v281 = v280;
										v282 = and_r(v269, v281);
										v283 = any(&v282);
										if v283 {
											v288 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v274), 1);
											v290 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v288));
											v293 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v290), 1);
											v294 = add_r(v293, splat(8u32 as u32));
											v297 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v294), 1);
											v298 = bsl_r(v282, v297, v264);
											v299 = (words1(v298)[first(&v282)] as u32);
											v300 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v282, v179, v180, v186, v299, v299);
											v301 = bsl_r(v282, splat(if v300 { u32::MAX } else { 0 }), v280);
											(v304, v305) = (v301, v298);
											break 'b39;
										} else {
											(v304, v305) = (v280, v264);
											break 'b39;
										}
									}
									'b49: {
										v306 = v304;
										v307 = and_r(v269, v306);
										v308 = any(&v307);
										if v308 {
											v310 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v307, v275), 1);
											{ let i = words1(v275); stj_u32(v307, orr_r(v310, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v315 = bic_r(v269, v155);
									v316 = any(&v315);
									if v316 {
										v319 = bsl_r(v315, add_r(v263, splat(1u32 as u32)), v263);
										(v262, v263, v264) = (v315, v319, v305);
										continue 'l21;
									} else {
										(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v322, v323, v324) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v325 = any(&v322);
								if v325 {
									v328 = clt_r(v323, splat(v180 as u32));
									v329 = and_r(v322, v328);
									v330 = any(&v329);
									if v330 {
										'b50: {
											v334 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v323));
											v335 = add_r(v334, splat(12u32 as u32));
											v338 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v329, v335), 1);
											v339 = ceq_r(v338, splat(0u32 as u32));
											v340 = v339;
											v341 = and_r(v329, v340);
											v342 = add_r(v334, splat(4u32 as u32));
											v345 = ld_u32(base_on(&v341, 0u64.wrapping_add((v179 as u64))), ix_on(v341, v342), 1);
											v348 = bsl_r(v329, and_r(v339, cgt_r(v345, splat(0u32 as u32))), v324);
											v349 = v348;
											v350 = and_r(v329, v349);
											v351 = any(&v350);
											if v351 {
												v354 = (words1(v323)[first(&v350)] as u32);
												v355 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v350, v179, v180, v186, v354);
												v356 = bsl_r(v350, splat(if v355 { u32::MAX } else { 0 }), v348);
												v359 = v356;
												break 'b50;
											} else {
												v359 = v348;
												break 'b50;
											}
										}
										'b62: {
											v360 = v359;
											v361 = and_r(v329, v360);
											v362 = any(&v361);
											if v362 {
												v364 = add_r(v334, splat(8u32 as u32));
												v366 = add64(splat64(v179 as u64), cat_w(v364, R([vdupq_n_u32(0); 1])));
												v367 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v361, v364), 1);
												{ let i = words1(v364); stj_u32(v361, orr_r(v367, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v372 = bic_r(v329, v155);
										v373 = any(&v372);
										if v373 {
											v376 = bsl_r(v372, add_r(v323, splat(1u32 as u32)), v323);
											(v322, v323, v324) = (v372, v376, v348);
											continue 'l31;
										} else {
											(v379, v380) = (v156, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v379, v380) = (v156, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v379, v380) = (v156, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v381 = any(&v379);
									if v381 {
										v384 = clt_r(v380, splat(v180 as u32));
										v385 = and_r(v379, v384);
										v386 = any(&v385);
										if v386 {
											'b63: {
												v390 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v380));
												v391 = add_r(v390, splat(8u32 as u32));
												v394 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v385, v391), 1);
												v397 = cne_r(and_r(v394, splat(8u32 as u32)), splat(0u32 as u32));
												v398 = and_r(v385, v397);
												v399 = any(&v398);
												if v399 {
													v402 = add_r(v390, splat(12u32 as u32));
													{ let i = words1(v402); stj_u32(v398, splat(9u32 as u32), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v408 = bic_r(v385, v155);
											v409 = any(&v408);
											if v409 {
												v412 = bsl_r(v408, add_r(v380, splat(1u32 as u32)), v380);
												(v379, v380) = (v408, v412);
												continue 'l42;
											} else {
												(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v424 = any(&v415);
										if v424 {
											v433 = clt_r(v416, splat(v180 as u32));
											v434 = and_r(v415, v433);
											v435 = any(&v434);
											if v435 {
												'b76: {
													v439 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v416));
													v442 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v439), 1);
													v443 = add_r(v439, splat(4u32 as u32));
													v446 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v443), 1);
													v447 = add_r(v439, splat(12u32 as u32));
													v450 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v434, v447), 1);
													v452 = cne_r(v450, splat(0u32 as u32));
													v453 = and_r(v434, v452);
													v454 = bic_r(v434, v453);
													v455 = bic_r(v454, v155);
													v456 = any(&v455);
													if v456 {
														v459 = (words1(v416)[first(&v455)] as u32);
														v460 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v455, v179, v180, v186, v459);
														(v473, v474, v475, v476, v477, v478, v479, v480, v481) = (v455, splat(0u32 as u32), v417, v418, v419, v420, v421, v422, v423);
														'l75: loop {
															v482 = any(&v473);
															if v482 {
																v485 = clt_r(v474, v446);
																v486 = and_r(v473, v485);
																v487 = any(&v486);
																if v487 {
																	'b95: {
																		v492 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(v442, v474)));
																		v495 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v486, v492), 1);
																		v496 = add_r(v495, splat(20u32 as u32));
																		v499 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v486, v496), 1);
																		v501 = ceq_r(v499, splat(0u32 as u32));
																		v502 = and_r(v486, v501);
																		v503 = bsl_r(v502, splat(0u32 as u32), v475);
																		v504 = bic_r(v486, v502);
																		v506 = ceq_r(v499, splat(2u32 as u32));
																		v507 = and_r(v504, v506);
																		v508 = bsl_r(v507, splat(3u32 as u32), v503);
																		v509 = orr_r(v502, v507);
																		v510 = bic_r(v504, v509);
																		v511 = add_r(v495, splat(16u32 as u32));
																		v514 = ld_u32(base_on(&v510, 0u64.wrapping_add((v179 as u64))), ix_on(v510, v511), 1);
																		v516 = ceq_r(v514, splat(4294967295u32 as u32));
																		v517 = and_r(v510, v516);
																		v518 = bic_r(v510, v516);
																		v520 = bsl_r(v518, splat(2u32 as u32), bsl_r(v517, splat(1u32 as u32), v476));
																		v521 = bsl_r(v510, v520, v508);
																		if v460 {
																			v525 = bsl_r(v486, ceq_r(v521, splat(3u32 as u32)), splat(if v460 { u32::MAX } else { 0 }));
																			v528 = v525;
																			break 'b95;
																		} else {
																			v528 = splat(if v460 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v529 = v528;
																		v530 = and_r(v486, v529);
																		v531 = bic_r(v486, v530);
																		v532 = bic_r(v531, v155);
																		v533 = any(&v532);
																		if v533 {
																			'b113: {
																				v536 = ceq_r(v521, splat(0u32 as u32));
																				v537 = and_r(v532, v536);
																				v538 = bic_r(v532, v536);
																				v540 = bsl_r(v537, add_r(v477, splat(1u32 as u32)), v477);
																				v542 = ceq_r(v521, splat(1u32 as u32));
																				v543 = and_r(v538, v542);
																				v544 = bic_r(v538, v542);
																				v546 = bsl_r(v543, add_r(v478, splat(1u32 as u32)), v478);
																				v547 = ceq_r(v521, splat(2u32 as u32));
																				v548 = v547;
																				v549 = and_r(v544, v548);
																				v550 = bic_r(v544, v548);
																				v552 = bsl_r(v549, add_r(v479, splat(1u32 as u32)), v479);
																				v554 = bsl_r(v550, add_r(v480, splat(1u32 as u32)), v480);
																				v555 = and_r(v532, v548);
																				v556 = any(&v555);
																				if v556 {
																					'b120: {
																						v568 = add_r(add_r(v495, splat(48u32 as u32)), splat(4u32 as u32));
																						v571 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v555, v568), 1);
																						v572 = add_r(v495, splat(8u32 as u32));
																						v575 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v555, v572), 1);
																						v576 = ceq_r(v571, v575);
																						v577 = v576;
																						v578 = bic_r(v555, v577);
																						v579 = any(&v578);
																						if v579 {
																							v588 = (words1(v571)[first(&v578)] as u32);
																							v589 = (words1(v575)[first(&v578)] as u32);
																							v590 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v578, v179, v180, v186, v588, v589);
																							v591 = bsl_r(v578, splat(if v590 { u32::MAX } else { 0 }), v576);
																							v594 = v591;
																							break 'b120;
																						} else {
																							v594 = v576;
																							break 'b120;
																						}
																					}
																					v595 = bsl_r(v555, v594, v547);
																					v582 = v595;
																					break 'b113;
																				} else {
																					v582 = v547;
																					break 'b113;
																				}
																			}
																			v583 = v582;
																			v584 = and_r(v532, v583);
																			v586 = bsl_r(v584, add_r(v481, splat(1u32 as u32)), v481);
																			(v559, v560, v561, v562, v563) = (v540, v546, v552, v554, v586);
																			break 'b106;
																		} else {
																			(v559, v560, v561, v562, v563) = (v477, v478, v479, v480, v481);
																			break 'b106;
																		}
																	}
																	v564 = bic_r(v486, v155);
																	v565 = any(&v564);
																	if v565 {
																		v598 = bsl_r(v564, add_r(v474, splat(1u32 as u32)), v474);
																		(v473, v474, v475, v476, v477, v478, v479, v480, v481) = (v564, v598, v521, v520, v559, v560, v561, v562, v563);
																		continue 'l75;
																	} else {
																		(v463, v464, v465, v466, v467, v468, v469) = (v521, v520, v559, v560, v561, v562, v563);
																		break 'b76;
																	}
																} else {
																	(v463, v464, v465, v466, v467, v468, v469) = (v475, v476, v477, v478, v479, v480, v481);
																	break 'b76;
																}
															} else {
																(v463, v464, v465, v466, v467, v468, v469) = (v475, v476, v477, v478, v479, v480, v481);
																break 'b76;
															}
														}
													} else {
														(v463, v464, v465, v466, v467, v468, v469) = (v417, v418, v419, v420, v421, v422, v423);
														break 'b76;
													}
												}
												v470 = bic_r(v434, v155);
												v471 = any(&v470);
												if v471 {
													v602 = bsl_r(v470, add_r(v416, splat(1u32 as u32)), v416);
													(v415, v416, v417, v418, v419, v420, v421, v422, v423) = (v470, v602, v463, v464, v465, v466, v467, v468, v469);
													continue 'l53;
												} else {
													(v426, v427, v428, v429, v430) = (v465, v466, v467, v469, v468);
													break 'b66;
												}
											} else {
												(v426, v427, v428, v429, v430) = (v419, v420, v421, v423, v422);
												break 'b66;
											}
										} else {
											(v426, v427, v428, v429, v430) = (v419, v420, v421, v423, v422);
											break 'b66;
										}
									}
									if v157 {
										v606 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v426));
										v608 = add_r(v606, mul_r(splat(4u32 as u32), v427));
										v610 = add_r(v608, mul_r(splat(4u32 as u32), v428));
										(v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628) = (v156, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v429, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v629 = any(&v613);
												if v629 {
													v640 = clt_r(v614, splat(v180 as u32));
													v641 = and_r(v613, v640);
													v642 = any(&v641);
													if v642 {
														'b96: {
															v646 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v614));
															v649 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v646), 1);
															v650 = add_r(v646, splat(4u32 as u32));
															v653 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v650), 1);
															v654 = add_r(v646, splat(12u32 as u32));
															v657 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v641, v654), 1);
															v659 = cne_r(v657, splat(0u32 as u32));
															v660 = and_r(v641, v659);
															v661 = any(&v660);
															if v661 {
																v665 = bsl_r(v660, add_r(v615, splat(1u32 as u32)), v615);
																v666 = fla(cx.fp as u64 + 20144, 208);
																v667 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v668 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v660, v93, v667, v614, 0u32);
																v669 = lo::<1, 2>(v668);
																v670 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v671 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v660, v93, v670, v614, 1u32);
																v672 = lo::<1, 2>(v671);
																v673 = ceq_r(v616, splat(0u32 as u32));
																v675 = orr_r(v673, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v669.0[r]), vreinterpretq_s32_u32(v617.0[r])))));
																v676 = ceq_r(v669, v617);
																v680 = orr_r(v675, and_r(v676, clt_r(v672, v618)));
																v681 = and_r(v660, v680);
																v682 = bsl_r(v681, v669, v617);
																v683 = bsl_r(v681, v672, v618);
																v684 = bsl_r(v681, v657, v616);
																(v687, v688, v689, v690, v691) = (v660, v665, v684, v682, v683);
																break 'b96;
															} else {
																(v687, v688, v689, v690, v691) = (v60, v615, v616, v617, v618);
																break 'b96;
															}
														}
														'b108: {
															v692 = bic_r(v641, v687);
															v693 = bic_r(v692, v155);
															v694 = any(&v693);
															if v694 {
																v696 = (words1(v614)[first(&v693)] as u32);
																v697 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v693, v179, v180, v186, v696);
																(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (v693, splat(0u32 as u32), v619, v620, v621, v622, v623, v624, v625, v626, v627, v628);
																'l107: loop {
																	v725 = any(&v713);
																	if v725 {
																		v728 = clt_r(v714, v653);
																		v729 = and_r(v713, v728);
																		v730 = any(&v729);
																		if v730 {
																			'b125: {
																				v733 = add_r(v649, v714);
																				v735 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v733));
																				v738 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v735), 1);
																				v739 = add_r(v738, splat(24u32 as u32));
																				v742 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v739), 1);
																				v743 = add_r(v738, splat(48u32 as u32));
																				v744 = add_r(v738, splat(20u32 as u32));
																				v747 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v729, v744), 1);
																				v749 = ceq_r(v747, splat(0u32 as u32));
																				v750 = and_r(v729, v749);
																				v751 = bsl_r(v750, splat(0u32 as u32), v715);
																				v752 = bic_r(v729, v750);
																				v754 = ceq_r(v747, splat(2u32 as u32));
																				v755 = and_r(v752, v754);
																				v756 = bsl_r(v755, splat(3u32 as u32), v751);
																				v757 = orr_r(v750, v755);
																				v758 = bic_r(v752, v757);
																				v759 = add_r(v738, splat(16u32 as u32));
																				v762 = ld_u32(base_on(&v758, 0u64.wrapping_add((v179 as u64))), ix_on(v758, v759), 1);
																				v764 = ceq_r(v762, splat(4294967295u32 as u32));
																				v765 = and_r(v758, v764);
																				v766 = bic_r(v758, v764);
																				v768 = bsl_r(v766, splat(2u32 as u32), bsl_r(v765, splat(1u32 as u32), v716));
																				v769 = bsl_r(v758, v768, v756);
																				if v697 {
																					v773 = bsl_r(v729, ceq_r(v769, splat(3u32 as u32)), splat(if v697 { u32::MAX } else { 0 }));
																					v776 = v773;
																					break 'b125;
																				} else {
																					v776 = splat(if v697 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v777 = v776;
																				v778 = and_r(v729, v777);
																				v779 = bic_r(v729, v778);
																				v780 = bic_r(v779, v155);
																				v781 = any(&v780);
																				if v781 {
																					v783 = add_r(v738, splat(8u32 as u32));
																					v785 = add64(splat64(v179 as u64), cat_w(v783, R([vdupq_n_u32(0); 1])));
																					v786 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v783), 1);
																					(v800, v801, v802) = (v780, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v803 = any(&v800);
																							if v803 {
																								v831 = clt_r(v801, splat(8u32 as u32));
																								v834 = and_r(v831, ceq_r(v802, splat(4294967295u32 as u32)));
																								v835 = and_r(v800, v834);
																								v836 = any(&v835);
																								if v836 {
																									v839 = cne_r(v786, splat(0u32 as u32));
																									v840 = v839;
																									v841 = and_r(v835, v840);
																									v844 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v801)));
																									v847 = ld_u32(base_on(&v841, 0u64.wrapping_add((v179 as u64))), ix_on(v841, v844), 1);
																									v850 = and_r(v839, ceq_r(v847, v786));
																									v851 = and_r(v835, v850);
																									v852 = bsl_r(v851, v801, v802);
																									v853 = bic_r(v835, v155);
																									v854 = any(&v853);
																									if v854 {
																										v858 = bsl_r(v853, add_r(v801, splat(1u32 as u32)), v801);
																										(v800, v801, v802) = (v853, v858, v852);
																										continue 'l128;
																									} else {
																										v805 = v852;
																										break 'b136;
																									}
																								} else {
																									v805 = v802;
																									break 'b136;
																								}
																							} else {
																								v805 = v802;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v806 = add_r(v738, splat(44u32 as u32));
																							{ let i = words1(v806); stj_u32(v780, v805, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v810 = ceq_r(v805, splat(4294967295u32 as u32));
																							v811 = ceq_r(v769, splat(0u32 as u32));
																							v813 = and_r(v810, v811);
																							v814 = and_r(v780, v813);
																							v816 = bsl_r(v814, add_r(v717, splat(1u32 as u32)), v717);
																							v817 = add_r(v738, splat(28u32 as u32));
																							v819 = add64(splat64(v179 as u64), cat_w(v817, R([vdupq_n_u32(0); 1])));
																							v820 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v817), 1);
																							v822 = cgt_r(v820, v718);
																							v823 = and_r(v780, v822);
																							v824 = ld_u32(base_on(&v823, 0u64.wrapping_add((v179 as u64))), ix_on(v823, v817), 1);
																							v825 = bsl_r(v823, v824, v718);
																							v826 = v811;
																							v827 = and_r(v780, v826);
																							v828 = bic_r(v780, v826);
																							v829 = any(&v827);
																							if v829 {
																								v862 = bsl_r(v827, add_r(v719, splat(1u32 as u32)), v719);
																								v864 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v719));
																								{ let i = words1(v864); stj_u32(v827, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v870 = v862;
																								break 'b141;
																							} else {
																								v870 = v719;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v871 = any(&v828);
																							if v871 {
																								'b147: {
																									v874 = ceq_r(v769, splat(1u32 as u32));
																									v875 = and_r(v828, v874);
																									v876 = bic_r(v828, v874);
																									v877 = any(&v875);
																									if v877 {
																										v886 = bsl_r(v875, add_r(v720, splat(1u32 as u32)), v720);
																										v888 = add_r(v606, mul_r(splat(4u32 as u32), v720));
																										{ let i = words1(v888); stj_u32(v875, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v894 = v886;
																										break 'b147;
																									} else {
																										v894 = v720;
																										break 'b147;
																									}
																								}
																								v895 = any(&v876);
																								if v895 {
																									'b160: {
																										v897 = ceq_r(v769, splat(2u32 as u32));
																										v898 = v897;
																										v899 = and_r(v876, v898);
																										v900 = any(&v899);
																										if v900 {
																											'b165: {
																												v903 = add_r(v743, splat(4u32 as u32));
																												v906 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v899, v903), 1);
																												v907 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v899, v783), 1);
																												v908 = ceq_r(v906, v907);
																												v909 = v908;
																												v910 = bic_r(v899, v909);
																												v911 = any(&v910);
																												if v911 {
																													v920 = (words1(v906)[first(&v910)] as u32);
																													v921 = (words1(v907)[first(&v910)] as u32);
																													v922 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v910, v179, v180, v186, v920, v921);
																													v923 = bsl_r(v910, splat(if v922 { u32::MAX } else { 0 }), v908);
																													v926 = v923;
																													break 'b165;
																												} else {
																													v926 = v908;
																													break 'b165;
																												}
																											}
																											v927 = bsl_r(v899, v926, v897);
																											v914 = v927;
																											break 'b160;
																										} else {
																											v914 = v897;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v915 = v914;
																										v916 = and_r(v876, v915);
																										v917 = bic_r(v876, v915);
																										v918 = any(&v916);
																										if v918 {
																											v930 = bsl_r(v916, add_r(v721, splat(1u32 as u32)), v721);
																											v932 = add_r(v608, mul_r(splat(4u32 as u32), v721));
																											{ let i = words1(v932); stj_u32(v916, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v938 = v930;
																											break 'b169;
																										} else {
																											v938 = v721;
																											break 'b169;
																										}
																									}
																									v939 = any(&v917);
																									if v939 {
																										'b176: {
																											v941 = and_r(v917, v898);
																											v942 = bic_r(v917, v898);
																											v943 = any(&v941);
																											if v943 {
																												v947 = bsl_r(v941, add_r(v722, splat(1u32 as u32)), v722);
																												v949 = add_r(v608, mul_r(splat(4u32 as u32), v722));
																												{ let i = words1(v949); stj_u32(v941, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v955 = v947;
																												break 'b176;
																											} else {
																												v955 = v722;
																												break 'b176;
																											}
																										}
																										v956 = any(&v942);
																										if v956 {
																											v959 = bsl_r(v942, add_r(v723, splat(1u32 as u32)), v723);
																											v961 = add_r(v610, mul_r(splat(4u32 as u32), v723));
																											{ let i = words1(v961); stj_u32(v942, v733, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v880, v881, v882, v883) = (v894, v938, v955, v959);
																											break 'b146;
																										} else {
																											(v880, v881, v882, v883) = (v894, v938, v955, v723);
																											break 'b146;
																										}
																									} else {
																										(v880, v881, v882, v883) = (v894, v938, v722, v723);
																										break 'b146;
																									}
																								} else {
																									(v880, v881, v882, v883) = (v894, v721, v722, v723);
																									break 'b146;
																								}
																							} else {
																								(v880, v881, v882, v883) = (v720, v721, v722, v723);
																								break 'b146;
																							}
																						}
																						(v967, v968, v969, v970) = (v780, splat(0u32 as u32), v743, v724);
																						'l148: loop {
																							'b157: {
																								v971 = any(&v967);
																								if v971 {
																									v977 = clt_r(v968, v742);
																									v978 = and_r(v967, v977);
																									v979 = any(&v978);
																									if v979 {
																										'b168: {
																											v984 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v969), 1);
																											v985 = add_r(v969, splat(4u32 as u32));
																											v988 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v985), 1);
																											v989 = add_r(v969, splat(8u32 as u32));
																											v992 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v989), 1);
																											v993 = add_r(v969, splat(12u32 as u32));
																											v996 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v993), 1);
																											v997 = add_r(v969, splat(28u32 as u32));
																											v1000 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v978, v997), 1);
																											v1001 = cne_r(v984, splat(5u32 as u32));
																											v1003 = and_r(v1001, cne_r(v984, splat(7u32 as u32)));
																											v1006 = and_r(v1003, ceq_r(and_r(v996, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1008 = and_r(v1006, cne_r(v1000, splat(0u32 as u32)));
																											v1009 = v1008;
																											v1010 = and_r(v978, v1009);
																											v1011 = any(&v1010);
																											if v1011 {
																												v1015 = orr_r(v992, R(core::array::from_fn(|r| vshlq_u32(v1000.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1016 = (words1(v988)[first(&v1010)] as u32);
																												v1017 = (words1(v1015)[first(&v1010)] as u32);
																												v1018 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1010, v179, v182, v184, v1016, v1017);
																												v1019 = bsl_r(v1010, splat(if v1018 { u32::MAX } else { 0 }), v1008);
																												v1022 = v1019;
																												break 'b168;
																											} else {
																												v1022 = v1008;
																												break 'b168;
																											}
																										}
																										v1023 = v1022;
																										v1024 = and_r(v978, v1023);
																										v1026 = bsl_r(v1024, add_r(v970, splat(1u32 as u32)), v970);
																										v1031 = bsl_r(v978, add_r(v969, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v992)))), v969);
																										v1032 = bic_r(v978, v155);
																										v1033 = any(&v1032);
																										if v1033 {
																											v1036 = bsl_r(v1032, add_r(v968, splat(1u32 as u32)), v968);
																											(v967, v968, v969, v970) = (v1032, v1036, v1031, v1026);
																											continue 'l148;
																										} else {
																											(v973, v974) = (v1031, v1026);
																											break 'b157;
																										}
																									} else {
																										(v973, v974) = (v969, v970);
																										break 'b157;
																									}
																								} else {
																									(v973, v974) = (v969, v970);
																									break 'b157;
																								}
																							}
																							if v697 {
																								v1039 = add_r(v973, splat(12u32 as u32));
																								v1041 = add64(splat64(v179 as u64), cat_w(v1039, R([vdupq_n_u32(0); 1])));
																								v1042 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v780, v1039), 1);
																								{ let i = words1(v1039); stj_u32(v780, orr_r(v1042, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v789, v790, v791, v792, v793, v794, v795, v796) = (v816, v825, v870, v880, v881, v882, v883, v974);
																								break 'b129;
																							} else {
																								(v789, v790, v791, v792, v793, v794, v795, v796) = (v816, v825, v870, v880, v881, v882, v883, v974);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v789, v790, v791, v792, v793, v794, v795, v796) = (v717, v718, v719, v720, v721, v722, v723, v724);
																					break 'b129;
																				}
																			}
																			v797 = bic_r(v729, v155);
																			v798 = any(&v797);
																			if v798 {
																				v1048 = bsl_r(v797, add_r(v714, splat(1u32 as u32)), v714);
																				(v713, v714, v715, v716, v717, v718, v719, v720, v721, v722, v723, v724) = (v797, v1048, v769, v768, v789, v790, v791, v792, v793, v794, v795, v796);
																				continue 'l107;
																			} else {
																				(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v769, v768, v789, v790, v791, v792, v793, v794, v795, v796);
																				break 'b108;
																			}
																		} else {
																			(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v715, v716, v717, v718, v719, v720, v721, v722, v723, v724);
																			break 'b108;
																		}
																	} else {
																		(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v715, v716, v717, v718, v719, v720, v721, v722, v723, v724);
																		break 'b108;
																	}
																}
															} else {
																(v700, v701, v702, v703, v704, v705, v706, v707, v708, v709) = (v619, v620, v621, v622, v623, v624, v625, v626, v627, v628);
																break 'b108;
															}
														}
														v710 = bic_r(v641, v155);
														v711 = any(&v710);
														if v711 {
															v1052 = bsl_r(v710, add_r(v614, splat(1u32 as u32)), v614);
															(v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628) = (v710, v1052, v688, v689, v690, v691, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709);
															continue 'l77;
														} else {
															(v631, v632, v633, v634, v635, v636, v637) = (v709, v688, v703, v702, v689, v690, v691);
															break 'b88;
														}
													} else {
														(v631, v632, v633, v634, v635, v636, v637) = (v628, v615, v622, v621, v616, v617, v618);
														break 'b88;
													}
												} else {
													(v631, v632, v633, v634, v635, v636, v637) = (v628, v615, v622, v621, v616, v617, v618);
													break 'b88;
												}
											}
											if v157 {
												'b103: {
													(((v179.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v631)[last(&v156)] as u32));
													(((v179.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v632)[last(&v156)] as u32));
													(((v179.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v633)[last(&v156)] as u32));
													(((v179.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v156)] as u32));
													(((v187 as u64)) as *mut u32).write_unaligned(v188);
													(((v179.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v427)[last(&v156)] as u32));
													(((v179.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v156)] as u32));
													(((v179.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v156)] as u32));
													(((v179.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v608)[last(&v156)] as u32));
													(((v179.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v156)] as u32));
													(((v179.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v156)] as u32));
													(((v179.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v156)] as u32));
													(((v179.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v156)] as u32));
													v1081 = cne_r(v635, splat(0u32 as u32));
													v1082 = and_r(v156, v1081);
													v1083 = any(&v1082);
													if v1083 {
														(((v179.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v635)[last(&v1082)] as u32));
														(((v179.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v636)[last(&v1082)] as i32));
														(((v179.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v637)[last(&v1082)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1094 = v118.wrapping_add(408u64);
												v1096 = (((v179.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1094 as u64)) as *mut u32).write_unaligned(v1096.wrapping_sub(320u32));
												v1100 = cne_r(v632, splat(0u32 as u32));
												v1101 = and_r(v156, v1100);
												v1102 = any(&v1101);
												if v1102 {
													v1104 = v118.wrapping_add(360u64);
													(((v1104 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v635))[last(&v1101)] as u32));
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
						}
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

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6656c89c59325e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = idfa923f27bfe9909(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i0bc2f4c1a9b54129(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6f6e5c92958b441(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a2)[first(&v1)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28) = (v1, splat(a1 as u32), splat(0u32 as u32));
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v31, clt_r(v28, splat(65u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v40 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							v43 = add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
							v44 = fla(cx.fp as u64 + 6656, 80);
							v45 = (l64(a0)[first(&v35)] as u64);
							v47 = eq64(a0, splat64(v45 as u64));
							v48 = bic_r(v35, v47);
							v49 = any(&v48);
							if v49 {
								ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, a0, v27);
								v53 = fla(cx.fp as u64 + 18432, 80);
								cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 18432), &v35, 80);
								break 'b11;
							} else {
								ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, v45, v27);
								v57 = fla(cx.fp as u64 + 18432, 80);
								cpyb((cx.fp as u64 + 6656), (cx.fp as u64 + 18432), &v35, 80);
								break 'b11;
							}
						}
						cpy(l64(v43), at((cx.fp as u64 + 6656), iota(0), 80), &v35, 80);
						if v36 {
							v67 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v40, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v35);
							v68 = bsl_r(v35, v67, v27);
							(v26, v27, v28) = (v35, v68, v40);
							continue 'l3;
						} else {
							v24 = v40;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = id6d2a4c4c7bfebfa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, v14);
			v24 = splat(v22 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6fbd573192752a3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v3 = k;
		v12 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v13 = id3d4437db440b77e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if ((v12 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v17, a3, a4, v12);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v17, a1, splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, a2);
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							v45 = fla(cx.fp as u64 + 9472, 80);
							v46 = fla(cx.fp as u64 + 12032, 80);
							ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
							v48 = fla(cx.fp as u64 + 24064, 80);
							cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 24064), &v41, 80);
							cpyb((cx.fp as u64 + 9472), (cx.fp as u64 + 12032), &v41, 80);
							v51 = i2d1a07cf9addf4a9(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, v45, splat64(a3 as u64), v28, a4);
							v52 = v51;
							v53 = and_r(v41, v52);
							v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v32);
							v55 = orr_r(v33, v53);
							v56 = bic_r(v41, v55);
							v57 = fla(cx.fp as u64 + 9524, 80);
							v58 = ld_u32(((cx.fp as u64 + 9524)) as *const u8, iota(0), 80);
							v59 = bsl_r(v56, v58, v31);
							(v30, v31, v32, v33) = (v56, v59, v54, v55);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v17, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b5;
			}
		} else {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v23;
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6ff5c256b85e580(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v34: R<1>;
	let mut v31: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v39: i64;
	let mut v41: i32;
	let mut v47: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v58: bool;
	let mut v85: u16;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v94: bool;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v167: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v156: u64;
	let mut v160: u16;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v81: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v118: bool;
	let mut v173: u32;
	let mut v185: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v214: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	'b3: {
		v8 = k;
		v15 = 0u32;
		v16 = R([vdupq_n_u32(0); 1]);
		v23 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v23 == v25)) {
			v34 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v31 = (((v26.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			if ((v31 == 0u32)) {
				(v54, v55, v56, v57) = (v8, splat(v25 as u32), splat(v15 as u32), v16);
				'l6: loop {
					'b16: {
						v58 = any(&v54);
						if v58 {
							v66 = clt_r(v55, splat(v23 as u32));
							v67 = and_r(v54, v66);
							v68 = any(&v67);
							if v68 {
								v71 = i802090b33df2a74f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, a0, a1, v55, a2);
								v72 = v71;
								v73 = and_r(v67, v72);
								v74 = bsl_r(v73, v55, v56);
								v75 = orr_r(v57, v73);
								v76 = bic_r(v67, v75);
								v77 = any(&v76);
								if v77 {
									v81 = bsl_r(v76, add_r(v55, splat(1u32 as u32)), v55);
									(v54, v55, v56, v57) = (v76, v81, v74, v75);
									continue 'l6;
								} else {
									(v60, v61) = (v75, v74);
									break 'b16;
								}
							} else {
								(v60, v61) = (v57, v56);
								break 'b16;
							}
						} else {
							(v60, v61) = (v57, v56);
							break 'b16;
						}
					}
					v62 = bic_r(v8, v60);
					v63 = bsl_r(v62, splat(4294967295u32 as u32), v61);
					v34 = v63;
					break 'b3;
				}
			} else {
				v39 = (((112u32 & ((!7u32)))) as i64);
				v41 = (((v26.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
				v47 = v26.wrapping_add(((((v39.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
				v49 = (((v47.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v51 = (((v47.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v51 != 0u32)) {
					v85 = (((v47.wrapping_add(8u64) as u64)) as *const u16).read_unaligned();
					v86 = (v85 as u32);
					v87 = i8810edb9f276bf86(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, v86);
					(v91, v92, v93) = (v8, splat(v25 as u32), splat(v23 as u32));
					'l11: loop {
						'b25: {
							v94 = any(&v91);
							if v94 {
								v97 = clt_r(v92, v93);
								v98 = and_r(v91, v97);
								v99 = any(&v98);
								if v99 {
									v103 = R(core::array::from_fn(|r| vshlq_u32(add_r(v92, v93).0[r], vdupq_n_s32(-1))));
									v104 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v98, a1, v103, v86);
									v106 = lt64s(v104, v87);
									v107 = and_r(v98, v106);
									v108 = bic_r(v98, v106);
									v110 = bsl_r(v107, add_r(v103, splat(1u32 as u32)), v92);
									v111 = bsl_r(v108, v103, v93);
									(v91, v92, v93) = (v98, v110, v111);
									continue 'l11;
								} else {
									(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
									break 'b25;
								}
							} else {
								(v114, v115, v116, v117) = (v8, v92, splat(v15 as u32), v16);
								break 'b25;
							}
						}
						'l25: loop {
							'b37: {
								v118 = any(&v114);
								if v118 {
									'b43: {
										v125 = clt_r(v115, splat(v23 as u32));
										v126 = v125;
										v127 = and_r(v114, v126);
										v128 = any(&v127);
										if v128 {
											v131 = i86c156b577987fd8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, a1, v115, v86);
											v133 = bsl_r(v127, eq64(v131, v87), v125);
											v136 = v133;
											break 'b43;
										} else {
											v136 = v125;
											break 'b43;
										}
									}
									v137 = v136;
									v138 = and_r(v114, v137);
									v139 = any(&v138);
									if v139 {
										v141 = i802090b33df2a74f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v138, a0, a1, v115, a2);
										v142 = v141;
										v143 = and_r(v138, v142);
										v144 = bsl_r(v143, v115, v116);
										v145 = orr_r(v117, v143);
										v146 = bic_r(v138, v145);
										v147 = any(&v146);
										if v147 {
											v151 = bsl_r(v146, add_r(v115, splat(1u32 as u32)), v115);
											(v114, v115, v116, v117) = (v146, v151, v144, v145);
											continue 'l25;
										} else {
											(v120, v121) = (v145, v144);
											break 'b37;
										}
									} else {
										(v120, v121) = (v117, v116);
										break 'b37;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b37;
								}
							}
							v122 = bic_r(v8, v120);
							v123 = bsl_r(v122, splat(4294967295u32 as u32), v121);
							v34 = v123;
							break 'b3;
						}
					}
				} else {
					'b20: {
						if ((0u32 < v49)) {
							(v154, v155) = (splat64(2611923443488327891u64 as u64), 0u32);
							'l19: loop {
								v156 = v47.wrapping_add(8u64);
								v160 = (((v156.wrapping_add(((2u32.wrapping_mul(v155) as u64))) as u64)) as *const u16).read_unaligned();
								v162 = i8810edb9f276bf86(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, a0, a2, ((v160 as u32)));
								v164 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, v154, v162);
								v165 = any(&v8);
								if v165 {
									v173 = v155.wrapping_add(1u32);
									if v165 {
										if ((v173 < v49)) {
											(v154, v155) = (v164, v173);
											continue 'l19;
										} else {
											v167 = v164;
											break 'b20;
										}
									} else {
										v167 = v164;
										break 'b20;
									}
								} else {
									v167 = v164;
									break 'b20;
								}
							}
						} else {
							v167 = splat64(2611923443488327891u64 as u64);
							break 'b20;
						}
					}
					v168 = i2c82f6b30e64313d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v8, v26, 0u32, 0u32, v167);
					v169 = v168;
					(v181, v182, v183, v184) = (v8, splat(0u32 as u32), splat(v15 as u32), v16);
					'l28: loop {
						'b42: {
							v185 = any(&v181);
							if v185 {
								v192 = v169;
								v195 = clt_r(v182, (lo::<1, 2>(v192)));
								v196 = and_r(v181, v195);
								v197 = any(&v196);
								if v197 {
									v203 = i010226af67a2b257(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, v26, 0u32, 0u32, add_r((lo::<1, 2>(shr64(v192, (32u64 as u32) % 64))), v182));
									v204 = i802090b33df2a74f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v196, a0, a1, v203, a2);
									v205 = v204;
									v206 = and_r(v196, v205);
									v207 = bsl_r(v206, v203, v183);
									v208 = orr_r(v184, v206);
									v209 = bic_r(v196, v208);
									v210 = any(&v209);
									if v210 {
										v214 = bsl_r(v209, add_r(v182, splat(1u32 as u32)), v182);
										(v181, v182, v183, v184) = (v209, v214, v207, v208);
										continue 'l28;
									} else {
										(v187, v188) = (v208, v207);
										break 'b42;
									}
								} else {
									(v187, v188) = (v184, v183);
									break 'b42;
								}
							} else {
								(v187, v188) = (v184, v183);
								break 'b42;
							}
						}
						v189 = bic_r(v8, v187);
						v190 = bsl_r(v189, splat(4294967295u32 as u32), v188);
						v34 = v190;
						break 'b3;
					}
				}
			}
		}
	}
	return v34;
}

/// `doc_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib716aabb2c778ec0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v3 = k;
		v8 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v3)] as *const u8, (v8 as u64) as *mut u8, 32); }
		v11 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v12 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v11 as u32));
		v13 = (((v8 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v15 as u32));
		v17 = (cx.fp as u64 + 6160);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		v19 = (cx.fp as u64 + 6168);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v23 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v22 as u32));
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v26 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, splat(v25 as u32));
		v27 = fla(cx.fp as u64 + 7168, 168);
		v28 = (l64(v12)[first(&v3)] as u64);
		v30 = eq64(v12, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = (l64(v16)[first(&v3)] as u64);
		v34 = eq64(v16, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = (l64(v23)[first(&v3)] as u64);
		v39 = eq64(v23, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(v26)[first(&v3)] as u64);
		v44 = eq64(v26, splat64(v42 as u64));
		v45 = bic_r(v3, v44);
		v46 = orr_r(v41, v45);
		v47 = any(&v46);
		if v47 {
			i4325a9add52c86d8(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v12, splat64(v13 as u64), v16, splat64(v18 as u64), splat64(v20 as u64), v23, v26);
			v50 = fla(cx.fp as u64 + 25600, 168);
			cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 25600), &v3, 168);
			break 'b3;
		} else {
			ia6a59f7f56815108(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, v28, splat64(v13 as u64), v32, splat64(v18 as u64), splat64(v20 as u64), v37, v42);
			v54 = fla(cx.fp as u64 + 25600, 168);
			cpyb((cx.fp as u64 + 7168), (cx.fp as u64 + 25600), &v3, 168);
			break 'b3;
		}
	}
	v57 = fla(cx.fp as u64 + 12800, 168);
	cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7168), &v3, 168);
	return ;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib75a9d967560567f(cx: Cx) {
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
	id924ce0f53bb6e80(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib76ecd3557919b8c(cx: Cx) {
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
	i926c8a4bbcf92eb4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_region`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib771c4a98e47dd8c(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	v0 = k;
	v20 = (l64(a0)[first(&v0)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		v26 = lda_u64(a0, v0);
		v27 = add64(a0, splat64(60u64 as u64));
		v28 = lda_u32(v27, v0);
		v31 = lda_u32(add64(v26, cat_w(v28, R([vdupq_n_u32(0); 1]))), v0);
		v32 = lda_u32(v27, v0);
		v33 = add_r(v32, splat(64u32 as u32));
		v35 = add_r(v33, mul_r(v31, splat(32u32 as u32)));
		v36 = lda_u64(a0, v0);
		sta_u32(add64(v36, cat_w(v35, R([vdupq_n_u32(0); 1]))), v0, splat(a1 as u32));
		v40 = lda_u64(a0, v0);
		sta_u32(add64(v40, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a2 as u32));
		v45 = lda_u64(a0, v0);
		v48 = add64(v45, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
		v49 = lda_u64(a0, v0);
		v50 = lda_u32(v27, v0);
		v54 = lda_u32(add64(v49, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v48, v0, v54);
		v56 = lda_u64(a0, v0);
		sta_u32(add64(v56, cat_w(add_r(v35, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a3 as u32));
		v61 = lda_u64(a0, v0);
		sta_u32(add64(v61, cat_w(add_r(v35, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a4 as u32));
		v66 = lda_u64(a0, v0);
		sta_u32(add64(v66, cat_w(add_r(v35, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a5 as u32));
		v71 = lda_u64(a0, v0);
		sta_u32(add64(v71, cat_w(add_r(v35, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a6 as u32));
		v76 = lda_u64(a0, v0);
		sta_u32(add64(v76, cat_w(add_r(v35, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v0, splat(a7 as u32));
		v81 = lda_u64(a0, v0);
		v82 = lda_u32(v27, v0);
		v84 = add64(v81, cat_w(v82, R([vdupq_n_u32(0); 1])));
		sta_u32(v84, v0, add_r(v31, splat(1u32 as u32)));
		v87 = lda_u64(a0, v0);
		v88 = lda_u32(v27, v0);
		v91 = add64(v87, cat_w(add_r(v88, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
		v92 = lda_u32(v91, v0);
		sta_u32(v91, v0, add_r(v92, splat(a2 as u32)));
		return ;
	} else {
		ic957bdc685004f76(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v20, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `killed_above`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib776de64d4957d7c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v54: R<1>;
	'b4: {
		v2 = k;
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v13 = i400254d01123e9e7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(v25, a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = i2d1a07cf9addf4a9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, add64(splat64(a0 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v54 = bsl_r(v49, add_r(v25, splat(1u32 as u32)), v25);
								(v24, v25, v26, v27) = (v49, v54, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib77bcb1b828d5a4d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v9: R<1>;
	let mut v19: bool;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v34: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	v2 = k;
	v8 = 0u32;
	v9 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	(v23, v24, v25, v26, v27, v28, v29) = (v2, splat(0u32 as u32), splat(v8 as u32), splat(v8 as u32), splat(if v19 { u32::MAX } else { 0 }), v9, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v30 = any(&v23);
			if v30 {
				v37 = add_r(a1, splat(8u32 as u32));
				v40 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v23, v37), 1);
				v41 = bsl_r(v23, v40, v25);
				v43 = clt_r(v24, v41);
				v44 = and_r(v23, v43);
				v45 = any(&v44);
				if v45 {
					'b9: {
						v52 = bsl_r(v44, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v24)))), v26);
						v54 = add64(splat64(v21 as u64), cat_w(v52, R([vdupq_n_u32(0); 1])));
						v55 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v44, v52), 1);
						v57 = ceq_r(v55, splat(3u32 as u32));
						v58 = and_r(v44, v57);
						v59 = bic_r(v44, v57);
						v60 = any(&v58);
						if v60 {
							v63 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v58, splat64(a2 as u64), a3, v24);
							v64 = add_r(v52, splat(4u32 as u32));
							v67 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v58, v64), 1);
							v70 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v58, splat64(a2 as u64), a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v67.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v72 = ne64(v63, v70);
							v73 = and_r(v58, v72);
							v74 = bsl_r(v73, splat(if false { u32::MAX } else { 0 }), v27);
							v75 = orr_r(v28, v73);
							(v78, v79) = (v74, v75);
							break 'b9;
						} else {
							(v78, v79) = (v27, v28);
							break 'b9;
						}
					}
					'b14: {
						v80 = any(&v59);
						if v80 {
							'b15: {
								v82 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v59, v52), 1);
								v83 = ceq_r(v82, splat(2u32 as u32));
								v85 = orr_r(v83, ceq_r(v82, splat(4u32 as u32)));
								v88 = bsl_r(v59, orr_r(v85, ceq_r(v82, splat(5u32 as u32))), v29);
								v89 = v88;
								v90 = and_r(v59, v89);
								v91 = any(&v90);
								if v91 {
									v100 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v90, splat64(a2 as u64), a3, v24);
									v101 = i709d52a5e9231230(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v90, a0, v52);
									v103 = bsl_r(v90, ne64(v100, v101), v88);
									v106 = v103;
									break 'b15;
								} else {
									v106 = v88;
									break 'b15;
								}
							}
							v107 = v106;
							v108 = and_r(v59, v107);
							v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v78);
							v110 = orr_r(v79, v108);
							(v94, v95, v96) = (v110, v109, v88);
							break 'b14;
						} else {
							(v94, v95, v96) = (v79, v78, v29);
							break 'b14;
						}
					}
					v97 = bic_r(v44, v94);
					v98 = any(&v97);
					if v98 {
						v113 = bsl_r(v97, add_r(v24, splat(1u32 as u32)), v24);
						(v23, v24, v25, v26, v27, v28, v29) = (v97, v113, v41, v52, v95, v94, v96);
						continue 'l1;
					} else {
						(v32, v33) = (v94, v95);
						break 'b6;
					}
				} else {
					(v32, v33) = (v28, v27);
					break 'b6;
				}
			} else {
				(v32, v33) = (v28, v27);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7a2253fd7a086c2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	'b5: {
		v2 = k;
		v16 = (l64(a0)[first(&v2)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = (l64(a1)[first(&v2)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v2)] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v2, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = i7f02f10b1be4c7ca(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v34 = lo::<1, 2>(shr64(v32, (32u64 as u32) % 64));
				v35 = lo::<1, 2>(v32);
				v40 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v43 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v40)), v35);
				v44 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, v43, 1u32);
				v45 = lo::<1, 2>(v44);
				v46 = cge_r(v45, splat(240u32 as u32));
				v49 = and_r(v46, cne_r(v45, splat(255u32 as u32)));
				v50 = bic_r(v2, v49);
				v52 = bsl_r(v50, splat(0u32 as u32), sub_r(v45, splat(239u32 as u32)));
				v53 = sub_r(a3, v52);
				v55 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v34, sub_r(v43, v52), 1u32);
				v56 = lo::<1, 2>(v55);
				v58 = ceq_r(v56, splat(255u32 as u32));
				v59 = and_r(v2, v58);
				v60 = any(&v59);
				if v60 {
					v66 = i1631c2f4704d742e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v59, a0, a1, a2, 4u32, v53);
					v67 = bsl_r(v59, v66, v56);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			v71 = ceq_r(v70, splat(0u32 as u32));
			v74 = orr_r(v71, cgt_r(v70, v53));
			v75 = bic_r(v2, v74);
			v77 = bsl_r(v75, sub_r(v53, v70), splat(4294967295u32 as u32));
			v64 = v77;
			break 'b5;
		} else {
			v62 = ic1604c0999bfca0b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v16, v20, v25, a3);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7de8bd69437fa24(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v1 = k;
		v9 = fla(cx.fp as u64 + 7424, 144);
		v10 = fla(cx.fp as u64 + 12032, 144);
		ib0d37af9cd1aa4eb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v12 = fla(cx.fp as u64 + 31744, 144);
		cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v1, 144);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v1, 144);
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v16);
		v18 = fla(cx.fp as u64 + 7552, 144);
		v19 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
		v20 = fla(cx.fp as u64 + 7532, 144);
		v21 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
		v23 = add64(splat64(v17 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v19), 1);
		v26 = cge_r(v24, v21);
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = mul_r(splat(16u32 as u32), v24);
			{ let i = words1(v19); stj_u32(v28, v31, |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v33 = add_r(v19, splat(4u32 as u32));
			v35 = add64(splat64(v17 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
			v36 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v28, v33), 1);
			{ let i = words1(v33); stj_u32(v28, eor_r(v36, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v40 = bsl_r(v28, clt_r(v31, v21), splat(if false { u32::MAX } else { 0 }));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v43;
}

