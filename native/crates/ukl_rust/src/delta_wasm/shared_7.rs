//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1a322124d21dae4e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1a59f9efe00a6f75(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v9 = i448849687191249b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v13 = add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = clt_r(v9, v14);
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, v14, v9);
	v19 = i448849687191249b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v20 = ifa9fe9a5f834c804(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<2, 4>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = lda_u32(v13, v0);
	v29 = clt_r(v26, v27);
	v30 = bic_r(v0, v29);
	return bsl_r(v30, v27, v26);
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1aa0d9c12e916cac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: R<2>, a5: u64, a6: u32, a7: u32, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v90: R<2>;
	let mut v100: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v117: R<2>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v178: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v172: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v279: bool;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v417: R<2>;
	let mut v418: u32;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v426: bool;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v308: u32;
	let mut v309: u32;
	let mut v310: R<2>;
	let mut v312: R<4>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v403: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v440: bool;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v362: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v400: u32;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v1341: R<2>;
	let mut v1342: bool;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v1346: R<2>;
	let mut v1352: R<2>;
	let mut v1358: R<2>;
	let mut v1364: R<2>;
	let mut v1370: R<2>;
	let mut v1376: R<2>;
	let mut v1382: R<2>;
	let mut v1388: R<2>;
	let mut v1392: R<2>;
	let mut v1394: R<2>;
	let mut v1395: R<2>;
	let mut v1398: R<2>;
	let mut v1399: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v1400: R<2>;
	let mut v1401: bool;
	let mut v468: R<2>;
	let mut v466: R<2>;
	let mut v461: R<4>;
	let mut v462: bool;
	let mut v1404: R<2>;
	let mut v1410: R<2>;
	let mut v1416: R<2>;
	let mut v1422: R<2>;
	let mut v1428: R<2>;
	let mut v1434: R<2>;
	let mut v1440: R<2>;
	let mut v1446: R<2>;
	let mut v1447: u32;
	let mut v1448: R<2>;
	let mut v1449: R<2>;
	let mut v1450: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v693: R<2>;
	let mut v696: R<2>;
	let mut v1451: bool;
	let mut v475: bool;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v1462: bool;
	let mut v1453: R<2>;
	let mut v1454: R<2>;
	let mut v1455: R<2>;
	let mut v481: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: bool;
	let mut v477: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v711: R<2>;
	let mut v1466: R<2>;
	let mut v1468: R<2>;
	let mut v1469: R<2>;
	let mut v1470: R<2>;
	let mut v1471: R<2>;
	let mut v1472: R<2>;
	let mut v1473: bool;
	let mut v1456: R<2>;
	let mut v1457: bool;
	let mut v490: bool;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v545: R<2>;
	let mut v546: u32;
	let mut v547: R<2>;
	let mut v712: R<4>;
	let mut v713: R<4>;
	let mut v715: R<4>;
	let mut v716: R<4>;
	let mut v717: R<4>;
	let mut v718: R<4>;
	let mut v719: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v1476: R<4>;
	let mut v1477: R<4>;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1481: R<2>;
	let mut v1483: R<2>;
	let mut v1484: R<2>;
	let mut v1485: R<2>;
	let mut v1486: bool;
	let mut v1489: R<2>;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v1570: R<2>;
	let mut v1574: R<2>;
	let mut v1576: R<2>;
	let mut v548: bool;
	let mut v725: R<4>;
	let mut v727: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v1495: R<4>;
	let mut v1496: R<2>;
	let mut v1498: R<2>;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1503: R<2>;
	let mut v1506: R<2>;
	let mut v1509: R<2>;
	let mut v1510: R<2>;
	let mut v1513: R<2>;
	let mut v1514: R<2>;
	let mut v1515: R<2>;
	let mut v1516: R<2>;
	let mut v1492: R<2>;
	let mut v1493: bool;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v525: R<2>;
	let mut v496: R<2>;
	let mut v527: R<4>;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v550: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v1518: R<2>;
	let mut v1519: R<2>;
	let mut v1520: R<2>;
	let mut v1521: R<2>;
	let mut v1522: R<2>;
	let mut v1524: R<2>;
	let mut v1525: R<2>;
	let mut v1526: R<2>;
	let mut v1527: R<2>;
	let mut v1528: R<2>;
	let mut v1529: bool;
	let mut v1565: u32;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v518: u32;
	let mut v519: bool;
	let mut v497: R<2>;
	let mut v498: u64;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v567: u64;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v1533: R<2>;
	let mut v1535: R<2>;
	let mut v1541: R<2>;
	let mut v1547: R<2>;
	let mut v1549: R<4>;
	let mut v1550: R<4>;
	let mut v1555: R<2>;
	let mut v1557: R<4>;
	let mut v1558: R<4>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v578: u32;
	let mut v581: bool;
	let mut v758: R<2>;
	let mut v761: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v585: R<2>;
	let mut v588: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v774: R<2>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v1338: u32;
	let mut v542: u32;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v783: bool;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v604: R<4>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v799: R<4>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: bool;
	let mut v790: R<2>;
	let mut v791: bool;
	let mut v614: R<2>;
	let mut v617: R<2>;
	let mut v618: u32;
	let mut v619: R<2>;
	let mut v811: R<4>;
	let mut v812: R<4>;
	let mut v813: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: bool;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v620: bool;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v863: R<2>;
	let mut v622: bool;
	let mut v836: R<4>;
	let mut v837: R<2>;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v851: u32;
	let mut v864: R<2>;
	let mut v865: bool;
	let mut v626: R<2>;
	let mut v629: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v874: R<2>;
	let mut v875: u32;
	let mut v876: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v877: bool;
	let mut v637: u8;
	let mut v638: u32;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v898: bool;
	let mut v879: R<2>;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v950: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v648: R<4>;
	let mut v902: R<2>;
	let mut v905: R<2>;
	let mut v880: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v668: R<2>;
	let mut v671: R<2>;
	let mut v649: R<4>;
	let mut v650: u64;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: bool;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v983: R<2>;
	let mut v1013: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: bool;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v679: u32;
	let mut v680: bool;
	let mut v689: u32;
	let mut v914: u64;
	let mut v915: u32;
	let mut v917: bool;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v1003: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v995: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1024: bool;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v686: R<2>;
	let mut v920: u32;
	let mut v923: R<2>;
	let mut v926: R<2>;
	let mut v1006: R<2>;
	let mut v1007: R<2>;
	let mut v1010: R<2>;
	let mut v1004: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1091: R<2>;
	let mut v1094: R<2>;
	let mut v1030: R<2>;
	let mut v1036: R<2>;
	let mut v1038: R<4>;
	let mut v1043: R<2>;
	let mut v1049: R<2>;
	let mut v1051: R<4>;
	let mut v1053: R<2>;
	let mut v1059: R<2>;
	let mut v1061: R<4>;
	let mut v1062: R<4>;
	let mut v1067: R<2>;
	let mut v1069: R<4>;
	let mut v1074: R<2>;
	let mut v1193: R<2>;
	let mut v1194: u32;
	let mut v1195: R<2>;
	let mut v687: R<4>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: bool;
	let mut v1011: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: bool;
	let mut v1196: bool;
	let mut v933: u32;
	let mut v1100: R<4>;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1106: bool;
	let mut v1109: R<2>;
	let mut v1215: R<2>;
	let mut v1216: R<2>;
	let mut v1217: bool;
	let mut v1198: R<2>;
	let mut v1116: R<4>;
	let mut v1117: R<4>;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1123: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: bool;
	let mut v1220: R<4>;
	let mut v1222: R<2>;
	let mut v1223: R<4>;
	let mut v1224: R<4>;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1228: R<2>;
	let mut v1230: R<2>;
	let mut v1232: R<4>;
	let mut v1235: R<2>;
	let mut v1236: R<2>;
	let mut v1237: bool;
	let mut v1201: R<2>;
	let mut v1208: R<2>;
	let mut v1210: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<2>;
	let mut v1124: R<2>;
	let mut v1125: R<2>;
	let mut v1126: bool;
	let mut v1175: R<2>;
	let mut v1178: R<2>;
	let mut v1240: R<4>;
	let mut v1241: R<2>;
	let mut v1242: R<2>;
	let mut v1245: R<2>;
	let mut v1246: R<2>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1251: R<2>;
	let mut v1253: R<4>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1256: bool;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1128: R<4>;
	let mut v1129: R<4>;
	let mut v1130: R<2>;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: bool;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1299: R<2>;
	let mut v1300: R<2>;
	let mut v1301: R<2>;
	let mut v1302: R<2>;
	let mut v1303: R<2>;
	let mut v1304: R<2>;
	let mut v1305: bool;
	let mut v1261: R<2>;
	let mut v1263: R<2>;
	let mut v1266: R<2>;
	let mut v1267: R<2>;
	let mut v1270: R<2>;
	let mut v1274: R<2>;
	let mut v1280: R<2>;
	let mut v1282: R<4>;
	let mut v1283: R<4>;
	let mut v1288: R<2>;
	let mut v1290: R<4>;
	let mut v1291: R<4>;
	let mut v1296: R<2>;
	let mut v1297: bool;
	let mut v1139: R<2>;
	let mut v1142: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: bool;
	let mut v1309: R<2>;
	let mut v1312: R<2>;
	let mut v1313: R<2>;
	let mut v1314: R<2>;
	let mut v1315: bool;
	let mut v1335: u32;
	let mut v1152: R<2>;
	let mut v1154: R<2>;
	let mut v1155: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1166: R<2>;
	let mut v1169: R<2>;
	let mut v1318: R<2>;
	let mut v1321: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1322: bool;
	let mut v1325: R<2>;
	let mut v1326: R<2>;
	let mut v1329: R<2>;
	let mut v1332: R<2>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = ic315b529c26cb313(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 0u32);
			v73 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 1u32);
			v74 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 2u32);
			v75 = i702c62a1d356a9a7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v86 = i4f94ae626d24512a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let i = words2(iota(0)); stj_u32(v69, v86, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							'b14: {
								v139 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v140 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v139, 2u32);
								v141 = bsl_w(v135, v140, v93);
								v142 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v143 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v142, 3u32);
								v144 = bsl_w(v135, v143, v94);
								v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
								v146 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v147 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a0, v62, v146, 4u32);
								v148 = i2771717c9633c105(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a1, v147);
								v150 = ceq_r(v148, R([vdupq_n_u32(0); 2]));
								v151 = and_r(v135, v150);
								v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
								v154 = (a3 > 0u32);
								if v154 {
									v158 = bsl_r(v151, ceq_r(v153, splat(a3 as u32)), splat(if v154 { u32::MAX } else { 0 }));
									v161 = v158;
									break 'b14;
								} else {
									v161 = splat(if v154 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v162 = v161;
							v163 = and_r(v151, v162);
							v164 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v165 = bsl_r(v163, v164, v97);
							v166 = bsl_r(v163, v98, v99);
							v168 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v169 = bic_r(v135, v68);
							v170 = any(&v169);
							if v170 {
								v172 = ie11739d3d62e7884(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v169, a0, v72, v73, v145, v141, v144);
								{ let i = words2(iota(0)); stj_u32(v169, v172, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v169, v141, v144, v145, v153, v165, v168, v166);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v166, v168, v165);
								break 'b9;
							}
						} else {
							(v102, v103, v104, v105) = (v96, v99, v98, v97);
							break 'b9;
						}
					} else {
						(v102, v103, v104, v105) = (v96, v99, v98, v97);
						break 'b9;
					}
				}
				'b15: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
					v109 = and_r(v106, ceq_r(splat(a3 as u32), add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i5613bbcc497169b1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v112); stj_u32(v69, (lo::<2, 4>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v117); stj_u32(v69, (lo::<2, 4>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
					v125 = lo::<2, 4>(v74);
					{ let i = words2(v122); stj_u32(v69, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 2])));
					if ((v64 == 4294967295u32)) {
						v178 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v70 {
							v225 = i96f24625f61b23c9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v69, a0, v64, 0u32, v72);
							v227 = ceq_r(v225, splat(4294967295u32 as u32));
							v228 = bic_r(v69, v227);
							v229 = any(&v228);
							if v229 {
								v232 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v228, a0, v64, v225, 1u32);
								v234 = bsl_r(v228, (lo::<2, 4>(v232)), splat(4294967295u32 as u32));
								v178 = v234;
								break 'b15;
							} else {
								v178 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v178 = splat(v37 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					{ let i = words2(v127); stj_u32(v69, v178, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(16u32 as u32));
					{ let i = words2(v180); stj_u32(v69, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v184 = add_r(a4, splat(20u32 as u32));
					v186 = add64(splat64(a1 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
					v187 = v75;
					v188 = bic_r(v69, v187);
					v189 = v109;
					v190 = bic_r(v188, v189);
					{ let i = words2(v184); stj_u32(v69, bsl_r(v188, bsl_r(v190, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v194 = add_r(a4, splat(24u32 as u32));
					v196 = add64(splat64(a1 as u64), cat_w(v194, R([vdupq_n_u32(0); 2])));
					v197 = bic_r(v69, v189);
					{ let i = words2(v194); stj_u32(v69, add_r(v104, bsl_r(v197, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(28u32 as u32));
					v203 = add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v201); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v205 = add_r(a4, splat(32u32 as u32));
					{ let i = words2(v205); stj_u32(v69, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v209 = add_r(a4, splat(36u32 as u32));
					{ let i = words2(v209); stj_u32(v69, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v213 = add_r(a4, splat(40u32 as u32));
					{ let i = words2(v213); stj_u32(v69, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v217 = add_r(a4, splat(44u32 as u32));
					{ let i = words2(v217); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v222 = and_r(v69, v189);
					v223 = any(&v222);
					if v223 {
						v237 = add_r(a4, splat(48u32 as u32));
						{ let i = words2(v237); stj_u32(v222, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v241 = add_r(a4, splat(52u32 as u32));
						{ let i = words2(v241); stj_u32(v222, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v245 = add_r(a4, splat(56u32 as u32));
						{ let i = words2(v245); stj_u32(v222, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v249 = add_r(a4, splat(60u32 as u32));
						{ let i = words2(v249); stj_u32(v222, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v253 = add_r(a4, splat(64u32 as u32));
						{ let i = words2(v253); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v257 = add_r(a4, splat(68u32 as u32));
						{ let i = words2(v257); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v261 = add_r(a4, splat(72u32 as u32));
						{ let i = words2(v261); stj_u32(v222, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v274, v275, v276, v277, v278) = (v222, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v279 = any(&v274);
								if v279 {
									v288 = clt_r(splat(v275 as u32), v111);
									v289 = and_r(v274, v288);
									v290 = any(&v289);
									if v290 {
										'b42: {
											v294 = i8b1dbbe5de9a4d66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v289, a0, v72, v73, v110, v110, ((v275 as i64)));
											v296 = ceq_r(v294, splat(4294967295u32 as u32));
											v297 = and_r(v289, v296);
											v298 = bsl_r(v297, splat(8u32 as u32), v276);
											v299 = orr_r(v277, v297);
											v300 = bic_r(v289, v299);
											v301 = any(&v300);
											if v301 {
												'b48: {
													v304 = cat_w(v294, R([vdupq_n_u32(0); 2]));
													v305 = fla((cx.fp as u64).wrapping_add(14080), 8);
													v306 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v300, splat64(a0 as u64), v72, v304, v305);
													v308 = 20u32.wrapping_add(4u32.wrapping_mul(v275));
													v309 = 4u32.wrapping_mul(v308);
													v310 = add_r(a4, splat(v309 as u32));
													v312 = add64(splat64(a1 as u64), cat_w(v310, R([vdupq_n_u32(0); 2])));
													{ let i = words2(v310); stj_u32(v300, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v315 = ceq_r(v306, splat(1u32 as u32));
													v316 = and_r(v300, v315);
													v317 = bic_r(v300, v315);
													v318 = any(&v316);
													if v318 {
														v327 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														v328 = i8588b37053030a5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v316, a1, a4, v308, v327);
														v330 = cne_r(v328, splat(4294967295u32 as u32));
														v331 = and_r(v316, v330);
														v332 = bic_r(v316, v330);
														v333 = bsl_r(v331, splat(3u32 as u32), v306);
														v336 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v328, splat(1u32 as u32))));
														v339 = ld_u32(base_on(&v331, 0u64.wrapping_add((a1 as u64))), ix_on(v331, v336), 1);
														v340 = bsl_r(v331, v339, splat(0u32 as u32));
														v341 = any(&v332);
														if v341 {
															v362 = bsl_r(v332, splat(((65024u32 | v275.wrapping_shl(16u32 as u32))) as u32), v340);
															(v344, v345) = (v333, v362);
															break 'b48;
														} else {
															(v344, v345) = (v333, v340);
															break 'b48;
														}
													} else {
														(v344, v345) = (v306, splat(0u32 as u32));
														break 'b48;
													}
												}
												v347 = ceq_r(v344, splat(6u32 as u32));
												v348 = and_r(v317, v347);
												v349 = bic_r(v317, v347);
												v350 = bsl_r(v348, splat(6u32 as u32), v298);
												v351 = orr_r(v299, v348);
												v353 = ceq_r(v344, splat(0u32 as u32));
												v354 = and_r(v349, v353);
												v355 = bsl_r(v354, splat(8u32 as u32), v350);
												v356 = orr_r(v351, v354);
												v357 = bic_r(v300, v356);
												v358 = any(&v357);
												if v358 {
													v365 = ceq_r(v344, splat(4u32 as u32));
													v368 = orr_r(v365, ceq_r(v344, splat(5u32 as u32)));
													v369 = and_r(v357, v368);
													v372 = bsl_r(v369, orr_r(v278, splat(1u32.wrapping_shl(v275 as u32) as u32)), v278);
													{ let i = words2(v310); stj_u32(v357, v344, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v375 = 4u32.wrapping_mul(v308.wrapping_add(1u32));
													v376 = add_r(a4, splat(v375 as u32));
													{ let i = words2(v376); stj_u32(v357, v345, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = 4u32.wrapping_mul(v308.wrapping_add(2u32));
													v382 = add_r(a4, splat(v381 as u32));
													v384 = add64(splat64(a1 as u64), cat_w(v382, R([vdupq_n_u32(0); 2])));
													v385 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v382); stj_u32(v357, (lo::<2, 4>(v385)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v389 = 4u32.wrapping_mul(v308.wrapping_add(3u32));
													v390 = add_r(a4, splat(v389 as u32));
													v392 = add64(splat64(a1 as u64), cat_w(v390, R([vdupq_n_u32(0); 2])));
													v393 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words2(v390); stj_u32(v357, (lo::<2, 4>(shr64(v393, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v321, v322, v323) = (v356, v355, v372);
													break 'b42;
												} else {
													(v321, v322, v323) = (v356, v355, v278);
													break 'b42;
												}
											} else {
												(v321, v322, v323) = (v299, v298, v278);
												break 'b42;
											}
										}
										v324 = bic_r(v289, v321);
										v325 = any(&v324);
										if v325 {
											v400 = v275.wrapping_add(1u32);
											(v274, v275, v276, v277, v278) = (v324, v400, v322, v321, v323);
											continue 'l24;
										} else {
											(v281, v282, v283) = (v321, v323, v322);
											break 'b32;
										}
									} else {
										(v281, v282, v283) = (v277, v278, v276);
										break 'b32;
									}
								} else {
									(v281, v282, v283) = (v277, v278, v276);
									break 'b32;
								}
							}
							v284 = bic_r(v222, v281);
							v285 = any(&v284);
							if v285 {
								v403 = add_r(a4, splat(76u32 as u32));
								{ let i = words2(v403); stj_u32(v284, v282, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v410 = bsl_r(v284, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let i = words2(iota(0)); stj_u32(v284, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v412 = bsl_r(v284, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v267, v268, v269, v270) = (v281, v410, v283, v412);
								break 'b25;
							} else {
								(v267, v268, v269, v270) = (v281, splat(12u32 as u32), v283, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v267, v268, v269, v270) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v271 = bic_r(v69, v267);
				v272 = any(&v271);
				if v272 {
					(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v271, 0u32, splat64(0u64 as u64), v268, v267, v269, splat(v37 as u32), splat(v37 as u32), v270);
					'l33: loop {
						'b45: {
							v426 = any(&v417);
							if v426 {
								v435 = clt_r(splat(v418 as u32), v104);
								v436 = and_r(v417, v435);
								v437 = any(&v436);
								if v437 {
									'b57: {
										v440 = (v418 == 0u32);
										if v440 {
											v444 = bsl_r(v436, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
											v447 = v444;
											break 'b57;
										} else {
											v447 = splat(if v440 { u32::MAX } else { 0 });
											break 'b57;
										}
									}
									'b65: {
										v448 = v447;
										v449 = and_r(v436, v448);
										v450 = bic_r(v436, v448);
										v451 = bsl_r(v449, v103, splat(4294967295u32 as u32));
										v452 = any(&v450);
										if v452 {
											'b68: {
												v454 = (v418 > 0u32);
												if v454 {
													v468 = splat(if v454 { u32::MAX } else { 0 });
													break 'b68;
												} else {
													v466 = bsl_r(v450, cne_r(v105, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
													v468 = v466;
													break 'b68;
												}
											}
											v469 = orr_r(v468, v109);
											(v471, v472, v473, v474) = (v450, 0u32, v451, splat(4294967295u32 as u32));
											'l72: loop {
												'b85: {
													v475 = any(&v471);
													if v475 {
														v481 = clt_r(splat(v472 as u32), v104);
														v485 = and_r(and_r(v481, ceq_r(v473, splat(4294967295u32 as u32))), v469);
														v486 = and_r(v471, v485);
														v487 = any(&v486);
														if v487 {
															'b110: {
																v490 = (a7 != 4294967295u32);
																if v490 {
																	'b109: {
																		if v490 {
																			v507 = bsl_r(v486, splat(if ((v472 < 64u32)) { u32::MAX } else { 0 }), splat(if v490 { u32::MAX } else { 0 }));
																			v510 = v507;
																			break 'b109;
																		} else {
																			v510 = splat(if v490 { u32::MAX } else { 0 });
																			break 'b109;
																		}
																	}
																	v511 = v510;
																	v512 = and_r(v486, v511);
																	v513 = bic_r(v486, v511);
																	v518 = (((base_on(&v512, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v519 = any(&v513);
																	if v519 {
																		v521 = i48e7941b543776b4(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v513, a0, v72, v73, splat(v472 as u32));
																		v522 = bsl_r(v513, v521, splat(v518 as u32));
																		v496 = v522;
																		break 'b110;
																	} else {
																		v496 = splat(v518 as u32);
																		break 'b110;
																	}
																} else {
																	if ((v472 == 0u32)) {
																		v525 = i4f94ae626d24512a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v486, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
																		v496 = v525;
																		break 'b110;
																	} else {
																		v527 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v486, a0, v62, v474, 2u32);
																		v528 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v486, a0, v62, v474, 3u32);
																		v529 = i10fb17297549ef96(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v486, a0, v72, v73, false, v527, v528);
																		v496 = v529;
																		break 'b110;
																	}
																}
															}
															'b129: {
																v497 = bsl_r(v486, v496, v474);
																v498 = (v472 as u64);
																v501 = eq64(and_r(shr64(v419, (v498 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v502 = v501;
																v503 = and_r(v486, v502);
																v504 = any(&v503);
																if v504 {
																	v531 = i24b6e7448dc6e8fd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v503, a0, a1, a4, v420, v72, v73, v497, v75, v109, v74);
																	v532 = bsl_r(v503, v531, v501);
																	v535 = v532;
																	break 'b129;
																} else {
																	v535 = v501;
																	break 'b129;
																}
															}
															v536 = v535;
															v537 = and_r(v486, v536);
															v538 = bsl_r(v537, splat(v472 as u32), v473);
															v539 = bic_r(v486, v421);
															v540 = any(&v539);
															if v540 {
																v542 = v472.wrapping_add(1u32);
																(v471, v472, v473, v474) = (v539, v542, v538, v497);
																continue 'l72;
															} else {
																v477 = v538;
																break 'b85;
															}
														} else {
															v477 = v473;
															break 'b85;
														}
													} else {
														v477 = v473;
														break 'b85;
													}
												}
												v478 = bic_r(v450, v421);
												v479 = cne_r(v477, splat(4294967295u32 as u32));
												(v545, v546, v547) = (v478, 0u32, v477);
												'l93: loop {
													'b113: {
														v548 = any(&v545);
														if v548 {
															v559 = clt_r(splat(v546 as u32), v104);
															v562 = and_r(v559, ceq_r(v547, splat(4294967295u32 as u32)));
															v563 = and_r(v545, v562);
															v564 = any(&v563);
															if v564 {
																v567 = (v546 as u64);
																v571 = eq64(and_r(shr64(v419, (v567 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v572 = and_r(v563, v571);
																v573 = bsl_r(v572, splat(v546 as u32), v547);
																v574 = bic_r(v563, v421);
																v575 = any(&v574);
																if v575 {
																	v578 = v546.wrapping_add(1u32);
																	(v545, v546, v547) = (v574, v578, v573);
																	continue 'l93;
																} else {
																	v550 = v573;
																	break 'b113;
																}
															} else {
																v550 = v547;
																break 'b113;
															}
														} else {
															v550 = v547;
															break 'b113;
														}
													}
													v552 = and_r(cne_r(v550, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v555 = and_r(v552, ceq_r(v479, R([vdupq_n_u32(0); 2])));
													v556 = and_r(v478, v555);
													v557 = any(&v556);
													if v557 {
														'b137: {
															v581 = (a7 != 4294967295u32);
															if v581 {
																v585 = bsl_r(v556, clt_r(v550, splat(64u32 as u32)), splat(if v581 { u32::MAX } else { 0 }));
																v588 = v585;
																break 'b137;
															} else {
																v588 = splat(if v581 { u32::MAX } else { 0 });
																break 'b137;
															}
														}
														'b143: {
															v589 = v588;
															v590 = and_r(v556, v589);
															v591 = bic_r(v556, v589);
															v593 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v550));
															v596 = ld_u32(base_on(&v590, 0u64.wrapping_add((a5 as u64))), ix_on(v590, v593), 1);
															v597 = any(&v591);
															if v597 {
																v599 = i48e7941b543776b4(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v591, a0, v72, v73, v550);
																v600 = bsl_r(v591, v599, v596);
																v603 = v600;
																break 'b143;
															} else {
																v603 = v596;
																break 'b143;
															}
														}
														v604 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v556, a0, v62, v603, 4u32);
														v605 = ne64(v604, splat64(v78 as u64));
														v607 = and_r(v605, ne64(v604, splat64(v81 as u64)));
														v610 = and_r(v607, ne64(v604, splat64(v84 as u64)));
														v611 = and_r(v556, v610);
														v612 = any(&v611);
														if v612 {
															v614 = bsl_r(v611, splat(4294967295u32 as u32), v550);
															(v617, v618, v619) = (v611, 0u32, v614);
															'l153: loop {
																v620 = any(&v617);
																if v620 {
																	'b171: {
																		v622 = (v618 < 64u32);
																		if v622 {
																			v626 = bsl_r(v617, ceq_r(v619, splat(4294967295u32 as u32)), splat(if v622 { u32::MAX } else { 0 }));
																			v629 = v626;
																			break 'b171;
																		} else {
																			v629 = splat(if v622 { u32::MAX } else { 0 });
																			break 'b171;
																		}
																	}
																	v630 = v629;
																	v631 = and_r(v617, v630);
																	v632 = any(&v631);
																	if v632 {
																		'b190: {
																			v637 = (((a5.wrapping_add(((a6.wrapping_add(v618) as u64))) as u64)) as *const u8).read_unaligned();
																			v638 = (v637 as u32);
																			v639 = clt_r(splat(v638 as u32), v104);
																			v640 = v639;
																			v641 = and_r(v631, v640);
																			v642 = bic_r(v631, v640);
																			v643 = any(&v641);
																			if v643 {
																				'b196: {
																					if v581 {
																						v668 = bsl_r(v641, splat(if ((v638 < 64u32)) { u32::MAX } else { 0 }), splat(if v581 { u32::MAX } else { 0 }));
																						v671 = v668;
																						break 'b196;
																					} else {
																						v671 = splat(if v581 { u32::MAX } else { 0 });
																						break 'b196;
																					}
																				}
																				'b216: {
																					v672 = v671;
																					v673 = and_r(v641, v672);
																					v674 = bic_r(v641, v672);
																					v679 = (((base_on(&v673, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v638)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v680 = any(&v674);
																					if v680 {
																						v682 = i48e7941b543776b4(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v674, a0, v72, v73, splat(v638 as u32));
																						v683 = bsl_r(v674, v682, splat(v679 as u32));
																						v686 = v683;
																						break 'b216;
																					} else {
																						v686 = splat(v679 as u32);
																						break 'b216;
																					}
																				}
																				v687 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v641, a0, v62, v686, 4u32);
																				v648 = v687;
																				break 'b190;
																			} else {
																				v648 = splat64(v43 as u64);
																				break 'b190;
																			}
																		}
																		v649 = bsl_w(v642, splat64(v78 as u64), v648);
																		v650 = (v637 as u64);
																		v654 = and_r(v639, eq64(and_r(shr64(v419, (v650 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v656 = and_r(v654, ne64(v649, splat64(v78 as u64)));
																		v658 = and_r(v656, ne64(v649, splat64(v81 as u64)));
																		v661 = and_r(v658, ne64(v649, splat64(v84 as u64)));
																		v662 = and_r(v631, v661);
																		v663 = bsl_r(v662, splat(v638 as u32), v619);
																		v664 = bic_r(v631, v421);
																		v665 = any(&v664);
																		if v665 {
																			v689 = v618.wrapping_add(1u32);
																			(v617, v618, v619) = (v664, v689, v663);
																			continue 'l153;
																		} else {
																			v457 = v663;
																			break 'b65;
																		}
																	} else {
																		v457 = v619;
																		break 'b65;
																	}
																} else {
																	v457 = v619;
																	break 'b65;
																}
															}
														} else {
															v457 = v550;
															break 'b65;
														}
													} else {
														v457 = v550;
														break 'b65;
													}
												}
											}
										} else {
											v457 = v451;
											break 'b65;
										}
									}
									'b73: {
										v461 = bsl_w(v436, orr_r(v419, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v457, R([vdupq_n_u32(0); 2]))), splat(63)))), v419);
										v462 = (a7 != 4294967295u32);
										if v462 {
											v693 = bsl_r(v436, clt_r(v457, splat(64u32 as u32)), splat(if v462 { u32::MAX } else { 0 }));
											v696 = v693;
											break 'b73;
										} else {
											v696 = splat(if v462 { u32::MAX } else { 0 });
											break 'b73;
										}
									}
									'b86: {
										v697 = v696;
										v698 = and_r(v436, v697);
										v699 = bic_r(v436, v697);
										v701 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v457));
										v704 = ld_u32(base_on(&v698, 0u64.wrapping_add((a5 as u64))), ix_on(v698, v701), 1);
										v705 = any(&v699);
										if v705 {
											v707 = i48e7941b543776b4(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v699, a0, v72, v73, v457);
											v708 = bsl_r(v699, v707, v704);
											v711 = v708;
											break 'b86;
										} else {
											v711 = v704;
											break 'b86;
										}
									}
									'b105: {
										v712 = fla((cx.fp as u64).wrapping_add(14080), 8);
										v713 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v711, 2u32);
										{ let i = words2(iota(0)); stj_u64(v436, v713, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v715 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v711, 3u32);
										v716 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v711, 4u32);
										v717 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v711, 5u32);
										v718 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
										v719 = i5ca7312a24d48d31(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v72, v73, v718, v715);
										v721 = eq64(v716, splat64(v84 as u64));
										v722 = and_r(v436, v721);
										v723 = any(&v722);
										if v723 {
											v725 = fla((cx.fp as u64).wrapping_add(15360), 4);
											{ let i = words2(iota(0)); stj_u32(v722, v420, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v727 = id84b94eb30bf5591(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v722, splat64(a0 as u64), splat64(a1 as u64), a4, v420, v72, v73, v711, v85, v725);
											v729 = cne_r(v727, splat(0u32 as u32));
											v730 = and_r(v722, v729);
											v731 = bsl_r(v730, v727, v422);
											v732 = orr_r(v421, v730);
											v733 = bic_r(v722, v732);
											v734 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
											v735 = bsl_r(v733, v734, v420);
											(v738, v739, v740, v741) = (v733, v732, v735, v731);
											break 'b105;
										} else {
											(v738, v739, v740, v741) = (v35, v421, v420, v422);
											break 'b105;
										}
									}
									'b128: {
										v742 = bic_r(v436, v738);
										v743 = bic_r(v742, v739);
										v744 = any(&v743);
										if v744 {
											'b132: {
												if v440 {
													v758 = bsl_r(v743, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
													v761 = v758;
													break 'b132;
												} else {
													v761 = splat(if v440 { u32::MAX } else { 0 });
													break 'b132;
												}
											}
											v762 = ceq_r(v105, splat(4294967295u32 as u32));
											v763 = eq64(v716, splat64(v78 as u64));
											v765 = orr_r(v762, v763);
											v766 = bic_r(v743, v765);
											v767 = v761;
											v768 = bic_r(v766, v767);
											v770 = clt_r(v457, v103);
											v771 = bic_r(v768, v770);
											v774 = bsl_r(v766, bsl_r(v768, bsl_r(v771, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v776, v777, v778, v779, v780, v781, v782) = (v743, 0u32, v741, v739, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v423);
											'l138: loop {
												'b146: {
													v783 = any(&v776);
													if v783 {
														v794 = clt_r(splat(v777 as u32), v719);
														v795 = and_r(v776, v794);
														v796 = any(&v795);
														if v796 {
															'b156: {
																v799 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v801 = i1d99d4b713e9ce5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v795, a0, v72, v73, v799, v715, ((v777 as i64)));
																v803 = ceq_r(v801, splat(4294967295u32 as u32));
																v804 = and_r(v795, v803);
																v805 = bsl_r(v804, splat(8u32 as u32), v778);
																v806 = orr_r(v779, v804);
																v807 = bic_r(v795, v806);
																v808 = any(&v807);
																if v808 {
																	v811 = cat_w(v801, R([vdupq_n_u32(0); 2]));
																	v812 = fla((cx.fp as u64).wrapping_add(16896), 8);
																	v813 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v807, splat64(a0 as u64), v72, v811, v812);
																	v815 = ceq_r(v813, splat(0u32 as u32));
																	v816 = and_r(v807, v815);
																	v817 = bsl_r(v816, splat(8u32 as u32), v805);
																	v818 = orr_r(v806, v816);
																	v819 = bic_r(v807, v818);
																	v820 = any(&v819);
																	if v820 {
																		'b168: {
																			v830 = ceq_r(v813, splat(1u32 as u32));
																			v831 = v830;
																			v832 = and_r(v819, v831);
																			v833 = any(&v832);
																			if v833 {
																				v836 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																				v837 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v832, a1, a4, v740, v836);
																				v839 = bsl_r(v832, ceq_r(v837, splat(4294967295u32 as u32)), v830);
																				v842 = v839;
																				break 'b168;
																			} else {
																				v842 = v830;
																				break 'b168;
																			}
																		}
																		v843 = v842;
																		v844 = and_r(v819, v843);
																		v845 = bsl_r(v844, splat(if true { u32::MAX } else { 0 }), v780);
																		v847 = ceq_r(v813, splat(6u32 as u32));
																		v848 = and_r(v819, v847);
																		v849 = bsl_r(v848, splat(if true { u32::MAX } else { 0 }), v781);
																		(v823, v824, v825, v826) = (v818, v817, v845, v849);
																		break 'b156;
																	} else {
																		(v823, v824, v825, v826) = (v818, v817, v780, v781);
																		break 'b156;
																	}
																} else {
																	(v823, v824, v825, v826) = (v806, v805, v780, v781);
																	break 'b156;
																}
															}
															v827 = bic_r(v795, v823);
															v828 = any(&v827);
															if v828 {
																v851 = v777.wrapping_add(1u32);
																(v776, v777, v778, v779, v780, v781, v782) = (v827, v851, v824, v823, v825, v826, v801);
																continue 'l138;
															} else {
																(v785, v786, v787, v788, v789) = (v823, v824, v825, v826, v801);
																break 'b146;
															}
														} else {
															(v785, v786, v787, v788, v789) = (v779, v778, v780, v781, v782);
															break 'b146;
														}
													} else {
														(v785, v786, v787, v788, v789) = (v779, v778, v780, v781, v782);
														break 'b146;
													}
												}
												v790 = bic_r(v743, v785);
												v791 = any(&v790);
												if v791 {
													'b165: {
														v854 = v763;
														v855 = bic_r(v790, v854);
														v856 = any(&v855);
														if v856 {
															v859 = i5e4e180ccef886ff(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v855, a1, v717, v719);
															v860 = bsl_r(v855, v859, splat(4294967295u32 as u32));
															v863 = v860;
															break 'b165;
														} else {
															v863 = splat(4294967295u32 as u32);
															break 'b165;
														}
													}
													'b173: {
														v864 = and_r(v790, v854);
														v865 = any(&v864);
														if v865 {
															(v874, v875, v876) = (v864, 0u32, splat(4294967295u32 as u32));
															'l172: loop {
																'b184: {
																	v877 = any(&v874);
																	if v877 {
																		'b191: {
																			v898 = (v875 < 6u32);
																			if v898 {
																				v902 = bsl_r(v874, ceq_r(v876, splat(4294967295u32 as u32)), splat(if v898 { u32::MAX } else { 0 }));
																				v905 = v902;
																				break 'b191;
																			} else {
																				v905 = splat(if v898 { u32::MAX } else { 0 });
																				break 'b191;
																			}
																		}
																		v906 = v905;
																		v907 = and_r(v874, v906);
																		v908 = any(&v907);
																		if v908 {
																			'b217: {
																				v914 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v875))) as u64)));
																				v915 = (((v914 as u64)) as *const u32).read_unaligned();
																				v917 = (((v915 as i64)) != (0i64 as i64));
																				if v917 {
																					v920 = (((v914 as u64)) as *const u32).read_unaligned();
																					v923 = bsl_r(v907, eq64(splat64(((v920 as i64)) as u64), v717), splat(if v917 { u32::MAX } else { 0 }));
																					v926 = v923;
																					break 'b217;
																				} else {
																					v926 = splat(if v917 { u32::MAX } else { 0 });
																					break 'b217;
																				}
																			}
																			v927 = v926;
																			v928 = and_r(v907, v927);
																			v929 = bsl_r(v928, splat(v875 as u32), v876);
																			v930 = bic_r(v907, v785);
																			v931 = any(&v930);
																			if v931 {
																				v933 = v875.wrapping_add(1u32);
																				(v874, v875, v876) = (v930, v933, v929);
																				continue 'l172;
																			} else {
																				v879 = v929;
																				break 'b184;
																			}
																		} else {
																			v879 = v876;
																			break 'b184;
																		}
																	} else {
																		v879 = v876;
																		break 'b184;
																	}
																}
																v880 = bic_r(v864, v785);
																v882 = ceq_r(v879, splat(4294967295u32 as u32));
																v883 = and_r(v880, v882);
																v884 = bsl_r(v883, splat(7u32 as u32), v786);
																v885 = orr_r(v785, v883);
																v886 = bic_r(v880, v738);
																v887 = bic_r(v886, v885);
																v889 = orr_r(v787, v788);
																v890 = and_r(v887, v889);
																v891 = bsl_r(v890, splat(5u32 as u32), v884);
																v892 = orr_r(v885, v890);
																v893 = bic_r(v887, v738);
																v894 = bic_r(v893, v892);
																v895 = bsl_r(v894, splat(5u32 as u32), v789);
																v896 = bsl_r(v894, v879, v424);
																(v869, v870, v871, v872) = (v891, v892, v895, v896);
																break 'b173;
															}
														} else {
															(v869, v870, v871, v872) = (v786, v785, v789, v424);
															break 'b173;
														}
													}
													'b187: {
														if v856 {
															v937 = eq64(v716, splat64(v81 as u64));
															v938 = and_r(v855, v937);
															v939 = bic_r(v855, v937);
															v942 = and_r(ceq_r(v761, R([vdupq_n_u32(0); 2])), v787);
															v943 = and_r(v938, v942);
															v944 = bsl_r(v943, splat(4u32 as u32), v869);
															v945 = orr_r(v870, v943);
															v946 = bic_r(v938, v738);
															v947 = bic_r(v946, v945);
															v948 = bic_r(v947, v767);
															v950 = bsl_r(v947, bsl_r(v948, splat(4u32 as u32), splat(1u32 as u32)), v871);
															v952 = ceq_r(v863, splat(4294967295u32 as u32));
															v953 = bic_r(v947, v952);
															v955 = bsl_r(v947, bsl_r(v953, v863, splat(255u32 as u32)), v872);
															v956 = bsl_r(v947, splat(1u32 as u32), splat(0u32 as u32));
															v957 = any(&v939);
															if v957 {
																'b203: {
																	v969 = and_r(v788, v106);
																	v972 = orr_r(v787, and_r(v969, ceq_r(v109, R([vdupq_n_u32(0); 2]))));
																	v973 = v972;
																	v974 = bic_r(v939, v973);
																	v975 = any(&v974);
																	if v975 {
																		'b212: {
																			v978 = v106;
																			v979 = and_r(v974, v978);
																			v980 = any(&v979);
																			if v980 {
																				'b218: {
																					v997 = eq64(v717, v74);
																					v998 = v997;
																					v999 = bic_r(v979, v998);
																					v1000 = any(&v999);
																					if v1000 {
																						v1006 = i120aed953baeb82c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v999, a0, v717);
																						v1007 = bsl_r(v999, v1006, v997);
																						v1010 = v1007;
																						break 'b218;
																					} else {
																						v1010 = v997;
																						break 'b218;
																					}
																				}
																				v1011 = bsl_r(v979, v1010, v106);
																				v1003 = v1011;
																				break 'b212;
																			} else {
																				v1003 = v106;
																				break 'b212;
																			}
																		}
																		v1004 = bsl_r(v974, v1003, v972);
																		v983 = v1004;
																		break 'b203;
																	} else {
																		v983 = v972;
																		break 'b203;
																	}
																}
																v986 = orr_r(v761, and_r(v983, v425));
																v987 = bic_r(v939, v986);
																v988 = v983;
																v989 = bic_r(v987, v988);
																v992 = bsl_r(v939, bsl_r(v987, bsl_r(v989, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v950);
																v993 = bic_r(v939, v952);
																v995 = bsl_r(v939, bsl_r(v993, v863, splat(255u32 as u32)), v955);
																(v960, v961, v962, v963, v964) = (v945, v992, v995, v956, v944);
																break 'b187;
															} else {
																(v960, v961, v962, v963, v964) = (v945, v950, v955, v956, v944);
																break 'b187;
															}
														} else {
															(v960, v961, v962, v963, v964) = (v870, v871, v872, splat(0u32 as u32), v869);
															break 'b187;
														}
													}
													v965 = bic_r(v790, v738);
													v966 = bic_r(v965, v960);
													v967 = any(&v966);
													if v967 {
														'b215: {
															v1013 = ceq_r(v961, splat(1u32 as u32));
															v1016 = orr_r(v1013, ceq_r(v961, splat(2u32 as u32)));
															v1017 = and_r(v966, v1016);
															v1018 = any(&v1017);
															if v1018 {
																'b219: {
																	v1022 = ceq_r(v863, splat(4294967295u32 as u32));
																	v1023 = bic_r(v1017, v1022);
																	v1024 = any(&v1023);
																	if v1024 {
																		v1080 = ceq_r(v863, splat(2u32 as u32));
																		v1081 = bic_r(v1023, v1080);
																		v1083 = ceq_r(v863, splat(3u32 as u32));
																		v1084 = bic_r(v1081, v1083);
																		v1086 = ceq_r(v863, splat(6u32 as u32));
																		v1087 = bic_r(v1084, v1086);
																		v1091 = bsl_r(v1023, bsl_r(v1081, bsl_r(v1084, bsl_r(v1087, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1094 = v1091;
																		break 'b219;
																	} else {
																		v1094 = splat(4294967295u32 as u32);
																		break 'b219;
																	}
																}
																'b229: {
																	v1096 = cne_r(v1094, splat(4294967295u32 as u32));
																	v1097 = and_r(v1017, v1096);
																	v1098 = any(&v1097);
																	if v1098 {
																		'b233: {
																			v1100 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1102 = i69406a8f205adf3f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1097, a0, v72, v73, v1100, v715, cat_w(v1094, R([vdupq_n_u32(0); 2])));
																			v1103 = cne_r(v1102, splat(4294967295u32 as u32));
																			v1104 = v1103;
																			v1105 = and_r(v1097, v1104);
																			v1106 = any(&v1105);
																			if v1106 {
																				v1116 = cat_w(v1102, R([vdupq_n_u32(0); 2]));
																				v1117 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1118 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1105, splat64(a0 as u64), v72, v1116, v1117);
																				v1120 = bsl_r(v1105, ceq_r(v1118, splat(1u32 as u32)), v1103);
																				v1123 = v1120;
																				break 'b233;
																			} else {
																				v1123 = v1103;
																				break 'b233;
																			}
																		}
																		v1124 = v1123;
																		v1125 = and_r(v1097, v1124);
																		v1126 = any(&v1125);
																		if v1126 {
																			v1128 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1129 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			v1130 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1125, a1, a4, v740, v1129);
																			v1132 = cne_r(v1130, splat(4294967295u32 as u32));
																			v1133 = and_r(v1125, v1132);
																			v1134 = any(&v1133);
																			if v1134 {
																				'b254: {
																					v1139 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1130, splat(1u32 as u32))));
																					v1142 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1133, v1139), 1);
																					v1144 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1142.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1145 = clt_r(v1144, splat(6u32 as u32));
																					v1146 = v1145;
																					v1147 = and_r(v1133, v1146);
																					v1148 = any(&v1147);
																					if v1148 {
																						v1152 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1142.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1154 = ceq_r(v1144, splat(2u32 as u32));
																						v1155 = bic_r(v1147, v1154);
																						v1157 = ceq_r(v1144, splat(3u32 as u32));
																						v1158 = bic_r(v1155, v1157);
																						v1160 = ceq_r(v1144, splat(6u32 as u32));
																						v1161 = bic_r(v1158, v1160);
																						v1166 = bsl_r(v1147, ceq_r(v1152, bsl_r(v1155, bsl_r(v1158, bsl_r(v1161, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1145);
																						v1169 = v1166;
																						break 'b254;
																					} else {
																						v1169 = v1145;
																						break 'b254;
																					}
																				}
																				v1170 = v1169;
																				v1171 = and_r(v1133, v1170);
																				v1172 = bsl_r(v1171, v1142, splat(4294967295u32 as u32));
																				v1109 = v1172;
																				break 'b229;
																			} else {
																				v1109 = splat(4294967295u32 as u32);
																				break 'b229;
																			}
																		} else {
																			v1109 = splat(4294967295u32 as u32);
																			break 'b229;
																		}
																	} else {
																		v1109 = splat(4294967295u32 as u32);
																		break 'b229;
																	}
																}
																'b240: {
																	v1111 = cne_r(v1109, splat(4294967295u32 as u32));
																	v1112 = and_r(v1017, v1111);
																	v1113 = bic_r(v1017, v1111);
																	v1114 = any(&v1112);
																	if v1114 {
																		v1175 = bsl_r(v1112, and_r(v1109, splat(255u32 as u32)), splat(255u32 as u32));
																		v1178 = v1175;
																		break 'b240;
																	} else {
																		v1178 = splat(255u32 as u32);
																		break 'b240;
																	}
																}
																v1183 = orr_r(ceq_r(and_r(v75, ceq_r(v863, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v761);
																v1184 = and_r(v1113, v1183);
																v1185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1186 = bsl_r(v1184, v1185, splat(4294967295u32 as u32));
																v1187 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																v1188 = bsl_r(v1184, v1187, v1178);
																v1189 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																{ let i = words2(iota(0)); stj_u32(v1184, add_r(v1189, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v1027, v1028) = (v1186, v1188);
																break 'b215;
															} else {
																(v1027, v1028) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b215;
															}
														}
														v1030 = add_r(a4, mul_r(splat(4u32 as u32), v740));
														{ let i = words2(v1030); stj_u32(v966, v961, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1036 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(1u32 as u32))));
														v1038 = add64(splat64(a1 as u64), cat_w(v1036, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1036); stj_u32(v966, (lo::<2, 4>(v717)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1043 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(2u32 as u32))));
														{ let i = words2(v1043); stj_u32(v966, v719, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1049 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(3u32 as u32))));
														v1051 = add64(splat64(a1 as u64), cat_w(v1049, R([vdupq_n_u32(0); 2])));
														v1053 = orr_r(v962, R(core::array::from_fn(|r| vshlq_u32(v774.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words2(v1049); stj_u32(v966, orr_r(v1053, R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1059 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(4u32 as u32))));
														v1061 = add64(splat64(a1 as u64), cat_w(v1059, R([vdupq_n_u32(0); 2])));
														v1062 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														{ let i = words2(v1059); stj_u32(v966, (lo::<2, 4>(v1062)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1067 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(5u32 as u32))));
														v1069 = add64(splat64(a1 as u64), cat_w(v1067, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1067); stj_u32(v966, (lo::<2, 4>(v715)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1074 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(6u32 as u32))));
														{ let i = words2(v1074); stj_u32(v966, v1027, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1193, v1194, v1195) = (v966, 0u32, splat(0u32 as u32));
														'l220: loop {
															'b232: {
																v1196 = any(&v1193);
																if v1196 {
																	v1215 = clt_r(splat(v1194 as u32), v719);
																	v1216 = and_r(v1193, v1215);
																	v1217 = any(&v1216);
																	if v1217 {
																		'b243: {
																			v1220 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1222 = i1d99d4b713e9ce5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1216, a0, v72, v73, v1220, v715, ((v1194 as i64)));
																			v1223 = cat_w(v1222, R([vdupq_n_u32(0); 2]));
																			v1224 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1225 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1216, splat64(a0 as u64), v72, v1223, v1224);
																			v1226 = add_r(v740, splat(8u32 as u32));
																			v1228 = add_r(v1226, splat(4u32.wrapping_mul(v1194) as u32));
																			v1230 = add_r(a4, mul_r(splat(4u32 as u32), v1228));
																			v1232 = add64(splat64(a1 as u64), cat_w(v1230, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1230); stj_u32(v1216, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1235 = ceq_r(v1225, splat(1u32 as u32));
																			v1236 = and_r(v1216, v1235);
																			v1237 = any(&v1236);
																			if v1237 {
																				v1240 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1241 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1236, a1, a4, v1228, v1240);
																				v1242 = cne_r(v1241, splat(4294967295u32 as u32));
																				v1245 = and_r(v1242, cge_r(v1241, v740));
																				v1246 = and_r(v1236, v1245);
																				v1247 = bic_r(v1236, v1245);
																				v1248 = bsl_r(v1246, splat(3u32 as u32), v1225);
																				v1251 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1241, splat(1u32 as u32))));
																				v1253 = add64(splat64(a1 as u64), cat_w(v1251, R([vdupq_n_u32(0); 2])));
																				v1254 = ld_u32(base_on(&v1246, 0u64.wrapping_add((a1 as u64))), ix_on(v1246, v1251), 1);
																				v1255 = bsl_r(v1246, v1254, splat(0u32 as u32));
																				v1256 = any(&v1247);
																				if v1256 {
																					v1299 = v1242;
																					v1300 = and_r(v1247, v1299);
																					v1301 = bic_r(v1247, v1299);
																					v1302 = bsl_r(v1300, splat(2u32 as u32), v1248);
																					v1303 = ld_u32(base_on(&v1300, 0u64.wrapping_add((a1 as u64))), ix_on(v1300, v1251), 1);
																					v1304 = bsl_r(v1300, v1303, v1255);
																					v1305 = any(&v1301);
																					if v1305 {
																						'b255: {
																							v1309 = and_r(v75, cne_r(v863, splat(4294967295u32 as u32)));
																							v1312 = and_r(v1309, splat(if ((v1194 == 0u32)) { u32::MAX } else { 0 }));
																							v1313 = and_r(v1301, v1312);
																							v1314 = bic_r(v1301, v1312);
																							v1315 = any(&v1313);
																							if v1315 {
																								v1318 = bsl_r(v1313, splat(65535u32 as u32), v1304);
																								v1321 = v1318;
																								break 'b255;
																							} else {
																								v1321 = v1304;
																								break 'b255;
																							}
																						}
																						v1322 = any(&v1314);
																						if v1322 {
																							v1325 = ceq_r(v863, splat(4294967295u32 as u32));
																							v1326 = bic_r(v1314, v1325);
																							v1329 = orr_r(v1028, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1326, v863, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1332 = bsl_r(v1314, orr_r(v1329, splat(v1194.wrapping_shl(16u32 as u32) as u32)), v1321);
																							(v1259, v1260) = (v1302, v1332);
																							break 'b243;
																						} else {
																							(v1259, v1260) = (v1302, v1321);
																							break 'b243;
																						}
																					} else {
																						(v1259, v1260) = (v1302, v1304);
																						break 'b243;
																					}
																				} else {
																					(v1259, v1260) = (v1248, v1255);
																					break 'b243;
																				}
																			} else {
																				(v1259, v1260) = (v1225, splat(0u32 as u32));
																				break 'b243;
																			}
																		}
																		v1261 = ceq_r(v1259, splat(2u32 as u32));
																		v1263 = orr_r(v1261, ceq_r(v1259, splat(4u32 as u32)));
																		v1266 = orr_r(v1263, ceq_r(v1259, splat(5u32 as u32)));
																		v1267 = and_r(v1216, v1266);
																		v1270 = bsl_r(v1267, orr_r(v1195, splat(1u32.wrapping_shl(v1194 as u32) as u32)), v1195);
																		{ let i = words2(v1230); stj_u32(v1216, v1259, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1274 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1228, splat(1u32 as u32))));
																		{ let i = words2(v1274); stj_u32(v1216, v1260, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1280 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1228, splat(2u32 as u32))));
																		v1282 = add64(splat64(a1 as u64), cat_w(v1280, R([vdupq_n_u32(0); 2])));
																		v1283 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1280); stj_u32(v1216, (lo::<2, 4>(v1283)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1288 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1228, splat(3u32 as u32))));
																		v1290 = add64(splat64(a1 as u64), cat_w(v1288, R([vdupq_n_u32(0); 2])));
																		v1291 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words2(v1288); stj_u32(v1216, (lo::<2, 4>(shr64(v1291, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1296 = bic_r(v1216, v960);
																		v1297 = any(&v1296);
																		if v1297 {
																			v1335 = v1194.wrapping_add(1u32);
																			(v1193, v1194, v1195) = (v1296, v1335, v1270);
																			continue 'l220;
																		} else {
																			v1198 = v1270;
																			break 'b232;
																		}
																	} else {
																		v1198 = v1195;
																		break 'b232;
																	}
																} else {
																	v1198 = v1195;
																	break 'b232;
																}
															}
															v1201 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(7u32 as u32))));
															{ let i = words2(v1201); stj_u32(v966, v1198, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1208 = bsl_r(v966, add_r(v740, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v719))), v740);
															v1210 = ne64(v716, splat64(v78 as u64));
															v1211 = and_r(v966, v1210);
															v1212 = bsl_r(v1211, splat(if false { u32::MAX } else { 0 }), v425);
															(v748, v749, v750, v751, v752, v753) = (v960, v1208, v964, v961, v962, v1212);
															break 'b128;
														}
													} else {
														(v748, v749, v750, v751, v752, v753) = (v960, v740, v964, v961, v962, v425);
														break 'b128;
													}
												} else {
													(v748, v749, v750, v751, v752, v753) = (v785, v740, v786, v789, v424, v425);
													break 'b128;
												}
											}
										} else {
											(v748, v749, v750, v751, v752, v753) = (v739, v740, v741, v423, v424, v425);
											break 'b128;
										}
									}
									v754 = bic_r(v436, v748);
									v755 = any(&v754);
									if v755 {
										v1338 = v418.wrapping_add(1u32);
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v754, v1338, v461, v749, v748, v750, v751, v752, v753);
										continue 'l33;
									} else {
										(v428, v429, v430) = (v748, v749, v750);
										break 'b45;
									}
								} else {
									(v428, v429, v430) = (v421, v420, v422);
									break 'b45;
								}
							} else {
								(v428, v429, v430) = (v421, v420, v422);
								break 'b45;
							}
						}
						v431 = bic_r(v271, v428);
						v432 = any(&v431);
						if v432 {
							'b62: {
								v1341 = and_r(v431, v189);
								v1342 = any(&v1341);
								if v1342 {
									v1346 = add_r(a4, mul_r(splat(4u32 as u32), v429));
									{ let i = words2(v1346); stj_u32(v1341, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
									{ let i = words2(v1352); stj_u32(v1341, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1358 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
									{ let i = words2(v1358); stj_u32(v1341, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1364 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
									{ let i = words2(v1364); stj_u32(v1341, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1370 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
									{ let i = words2(v1370); stj_u32(v1341, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1376 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
									{ let i = words2(v1376); stj_u32(v1341, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1382 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
									{ let i = words2(v1382); stj_u32(v1341, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1388 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
									{ let i = words2(v1388); stj_u32(v1341, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1392 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
									{ let i = words2(v201); stj_u32(v1341, v1392, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1394 = bsl_r(v1341, splat(0u32 as u32), v430);
									v1395 = orr_r(v428, v1341);
									(v1398, v1399) = (v1395, v1394);
									break 'b62;
								} else {
									(v1398, v1399) = (v428, v430);
									break 'b62;
								}
							}
							v1400 = bic_r(v431, v1398);
							v1401 = any(&v1400);
							if v1401 {
								v1404 = add_r(a4, mul_r(splat(4u32 as u32), v429));
								{ let i = words2(v1404); stj_u32(v1400, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1410 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
								{ let i = words2(v1410); stj_u32(v1400, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1416 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
								{ let i = words2(v1416); stj_u32(v1400, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1422 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
								{ let i = words2(v1422); stj_u32(v1400, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1428 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
								{ let i = words2(v1428); stj_u32(v1400, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
								{ let i = words2(v1434); stj_u32(v1400, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1440 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
								{ let i = words2(v1440); stj_u32(v1400, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1446, v1447, v1448, v1449, v1450) = (v1400, 0u32, v1399, v1398, splat(0u32 as u32));
								'l71: loop {
									'b82: {
										v1451 = any(&v1446);
										if v1451 {
											v1460 = clt_r(splat(v1447 as u32), v111);
											v1461 = and_r(v1446, v1460);
											v1462 = any(&v1461);
											if v1462 {
												'b98: {
													v1466 = i8b1dbbe5de9a4d66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1461, a0, v72, v73, v110, v110, ((v1447 as i64)));
													v1468 = ceq_r(v1466, splat(4294967295u32 as u32));
													v1469 = and_r(v1461, v1468);
													v1470 = bsl_r(v1469, splat(8u32 as u32), v1448);
													v1471 = orr_r(v1449, v1469);
													v1472 = bic_r(v1461, v1471);
													v1473 = any(&v1472);
													if v1473 {
														'b106: {
															v1476 = cat_w(v1466, R([vdupq_n_u32(0); 2]));
															v1477 = fla((cx.fp as u64).wrapping_add(14080), 8);
															v1478 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1472, splat64(a0 as u64), v72, v1476, v1477);
															v1479 = add_r(v429, splat(8u32 as u32));
															v1481 = add_r(v1479, splat(4u32.wrapping_mul(v1447) as u32));
															v1483 = ceq_r(v1478, splat(1u32 as u32));
															v1484 = and_r(v1472, v1483);
															v1485 = bic_r(v1472, v1483);
															v1486 = any(&v1484);
															if v1486 {
																v1495 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v1496 = i9e14ef860a073d1a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1484, a1, a4, v429, v1495);
																v1498 = ceq_r(v1496, splat(4294967295u32 as u32));
																v1499 = and_r(v1484, v1498);
																v1500 = bsl_r(v1499, splat(6u32 as u32), v1470);
																v1501 = orr_r(v1471, v1499);
																v1502 = bic_r(v1484, v1501);
																v1503 = bsl_r(v1502, splat(2u32 as u32), v1478);
																v1506 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1496, splat(1u32 as u32))));
																v1509 = ld_u32(base_on(&v1502, 0u64.wrapping_add((a1 as u64))), ix_on(v1502, v1506), 1);
																v1510 = bsl_r(v1502, v1509, splat(0u32 as u32));
																(v1513, v1514, v1515, v1516) = (v1503, v1500, v1501, v1510);
																break 'b106;
															} else {
																(v1513, v1514, v1515, v1516) = (v1478, v1470, v1471, splat(0u32 as u32));
																break 'b106;
															}
														}
														v1518 = ceq_r(v1513, splat(6u32 as u32));
														v1519 = and_r(v1485, v1518);
														v1520 = bic_r(v1485, v1518);
														v1521 = bsl_r(v1519, splat(6u32 as u32), v1514);
														v1522 = orr_r(v1515, v1519);
														v1524 = ceq_r(v1513, splat(0u32 as u32));
														v1525 = and_r(v1520, v1524);
														v1526 = bsl_r(v1525, splat(8u32 as u32), v1521);
														v1527 = orr_r(v1522, v1525);
														v1528 = bic_r(v1472, v1527);
														v1529 = any(&v1528);
														if v1529 {
															v1533 = bsl_r(v1528, orr_r(v1450, splat(1u32.wrapping_shl(v1447 as u32) as u32)), v1450);
															v1535 = add_r(a4, mul_r(splat(4u32 as u32), v1481));
															{ let i = words2(v1535); stj_u32(v1528, v1513, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1541 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1481, splat(1u32 as u32))));
															{ let i = words2(v1541); stj_u32(v1528, v1516, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1547 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1481, splat(2u32 as u32))));
															v1549 = add64(splat64(a1 as u64), cat_w(v1547, R([vdupq_n_u32(0); 2])));
															v1550 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1547); stj_u32(v1528, (lo::<2, 4>(v1550)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1555 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1481, splat(3u32 as u32))));
															v1557 = add64(splat64(a1 as u64), cat_w(v1555, R([vdupq_n_u32(0); 2])));
															v1558 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words2(v1555); stj_u32(v1528, (lo::<2, 4>(shr64(v1558, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1489, v1490, v1491) = (v1527, v1526, v1533);
															break 'b98;
														} else {
															(v1489, v1490, v1491) = (v1527, v1526, v1450);
															break 'b98;
														}
													} else {
														(v1489, v1490, v1491) = (v1471, v1470, v1450);
														break 'b98;
													}
												}
												v1492 = bic_r(v1461, v1489);
												v1493 = any(&v1492);
												if v1493 {
													v1565 = v1447.wrapping_add(1u32);
													(v1446, v1447, v1448, v1449, v1450) = (v1492, v1565, v1490, v1489, v1491);
													continue 'l71;
												} else {
													(v1453, v1454, v1455) = (v1489, v1491, v1490);
													break 'b82;
												}
											} else {
												(v1453, v1454, v1455) = (v1449, v1450, v1448);
												break 'b82;
											}
										} else {
											(v1453, v1454, v1455) = (v1449, v1450, v1448);
											break 'b82;
										}
									}
									v1456 = bic_r(v1400, v1453);
									v1457 = any(&v1456);
									if v1457 {
										v1570 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
										{ let i = words2(v1570); stj_u32(v1456, v1454, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1574 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										{ let i = words2(v201); stj_u32(v1456, v1574, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1576 = bsl_r(v1456, splat(0u32 as u32), v1455);
										v90 = v1576;
										break 'b4;
									} else {
										v90 = v1455;
										break 'b4;
									}
								}
							} else {
								v90 = v1399;
								break 'b4;
							}
						} else {
							v90 = v430;
							break 'b4;
						}
					}
				} else {
					v90 = v269;
					break 'b4;
				}
			}
		} else {
			v90 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v90;
}

/// `pcol_whole`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ac6dbab1edc32e3(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = ib16e67b0c3fc5fb8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = ib16e67b0c3fc5fb8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1af4c090b687eadb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v156: u32;
	let mut v160: u32;
	let mut v164: u32;
	let mut v166: R<2>;
	let mut v169: u32;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v198: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v193: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v215: u64;
	let mut v216: bool;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v249: u32;
	let mut v251: u64;
	let mut v252: u32;
	let mut v256: u32;
	let mut v260: R<2>;
	let mut v261: u32;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v299: bool;
	let mut v264: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v278: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v334: u32;
	let mut v291: u32;
	let mut v294: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v132 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = i22776404fd3a6361(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = splat(if ((v137 < v133)) { u32::MAX } else { 0 });
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								'b22: {
									v156 = 2784u32.wrapping_add(16u32.wrapping_mul(v137));
									v160 = (((v132.wrapping_add(((v156.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = (((v132.wrapping_add(((v156.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v151, add_r(v138, splat(v160 as u32)), v138);
									v169 = (((v132.wrapping_add(((v156 as u64))) as u64)) as *const u32).read_unaligned();
									v172 = bsl_r(v151, add_r(v139, splat(v160.wrapping_mul(v169) as u32)), v139);
									v173 = (v160 > 0u32);
									if v173 {
										v178 = bsl_r(v151, cgt_r(splat(((v164 & 65535u32)) as u32), v140), splat(if v173 { u32::MAX } else { 0 }));
										v181 = v178;
										break 'b22;
									} else {
										v181 = splat(if v173 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								v182 = v181;
								v183 = and_r(v151, v182);
								v185 = bsl_r(v183, splat(((v164 & 65535u32)) as u32), v140);
								v189 = bsl_r(v151, add_r(v141, splat(v160.wrapping_mul(v164.wrapping_shr(16u32 as u32)) as u32)), v141);
								v190 = bic_r(v151, v125);
								v191 = any(&v190);
								if v191 {
									v193 = v137.wrapping_add(1u32);
									(v136, v137, v138, v139, v140, v141) = (v190, v193, v166, v172, v185, v189);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v189, v166, v172, v185);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v196, v197) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v198 = any(&v196);
							if v198 {
								v222 = clt_r(v197, mul_r(splat(2u32 as u32), add_r(v144, v145)));
								v223 = and_r(v196, v222);
								v224 = any(&v223);
								if v224 {
									v228 = bsl_r(v223, mul_r(v197, splat(2u32 as u32)), v197);
									v229 = bic_r(v223, v125);
									(v196, v197) = (v229, v228);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v202 = 2784u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v203 = (!7u32);
						v204 = (v202 & v203);
						v206 = add_r(splat(v204 as u32), mul_r(splat(8u32 as u32), v197));
						v207 = mul_r(splat(4u32 as u32), v145);
						v208 = add_r(v206, v207);
						v211 = and_r(add_r(add_r(v208, v207), splat(7u32 as u32)), splat(v203 as u32));
						v213 = add_r(v211, mul_r(splat(4u32 as u32), v146));
						v215 = (l64(cat_w(v213, R([vdupq_n_u32(0); 2])))[first(&v126) & 7] as u64);
						v216 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 11u32, v215);
						if ((!v216)) {
							return ;
						} else {
							if v127 {
								(v236, v237, v238, v239) = (v126, 0u32, splat(0u32 as u32), v211);
								'l34: loop {
									'b39: {
										v240 = any(&v236);
										if v240 {
											v243 = splat(if ((v237 < v133)) { u32::MAX } else { 0 });
											v244 = and_r(v236, v243);
											v245 = any(&v244);
											if v245 {
												v249 = 2784u32.wrapping_add(16u32.wrapping_mul(v237));
												v251 = v132.wrapping_add(((v249 as u64)));
												v252 = (((v251 as u64)) as *const u32).read_unaligned();
												v256 = (((v132.wrapping_add(((v249.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												(((v251 as u64)) as *mut u32).write_unaligned((words2(v238)[last(&v244)] as u32));
												(v260, v261, v262, v263) = (v244, 0u32, v238, v239);
												'l40: loop {
													'b50: {
														v264 = any(&v260);
														if v264 {
															v272 = splat(if ((v261 < v256)) { u32::MAX } else { 0 });
															v273 = and_r(v260, v272);
															v274 = any(&v273);
															if v274 {
																v278 = add_r(v206, mul_r(splat(4u32 as u32), v262));
																{ let i = words2(v278); stj_u32(v273, v263, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v283 = bsl_r(v273, add_r(v262, splat(1u32 as u32)), v262);
																v286 = bsl_r(v273, add_r(v263, splat(4u32.wrapping_mul(v252) as u32)), v263);
																v287 = bic_r(v273, v125);
																v288 = any(&v287);
																if v288 {
																	v291 = v261.wrapping_add(1u32);
																	(v260, v261, v262, v263) = (v287, v291, v283, v286);
																	continue 'l40;
																} else {
																	(v266, v267) = (v283, v286);
																	break 'b50;
																}
															} else {
																(v266, v267) = (v262, v263);
																break 'b50;
															}
														} else {
															(v266, v267) = (v262, v263);
															break 'b50;
														}
													}
													v268 = bic_r(v244, v125);
													v269 = any(&v268);
													if v269 {
														v294 = v237.wrapping_add(1u32);
														(v236, v237, v238, v239) = (v268, v294, v266, v267);
														continue 'l34;
													} else {
														(v297, v298) = (v126, 0u32);
														break 'b39;
													}
												}
											} else {
												(v297, v298) = (v126, 0u32);
												break 'b39;
											}
										} else {
											(v297, v298) = (v126, 0u32);
											break 'b39;
										}
									}
									'l39: loop {
										'b47: {
											v299 = any(&v297);
											if v299 {
												v320 = clt_r(splat(v298 as u32), mul_r(splat(2u32 as u32), v197));
												v321 = and_r(v297, v320);
												v322 = any(&v321);
												if v322 {
													(((v132.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v298)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v330 = bic_r(v321, v125);
													v331 = any(&v330);
													if v331 {
														v334 = v298.wrapping_add(1u32);
														(v297, v298) = (v330, v334);
														continue 'l39;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words2(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words2(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words2(v197)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v204);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words2(v206)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v208)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v213)[last(&v126)] as u32));
										return ;
									}
								}
							} else {
								return ;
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

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1b2bbf724bf07c5b(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i85c46825d9b46bf0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1b4716cfa58cd525(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = ic2f5eafc92fb50b9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

