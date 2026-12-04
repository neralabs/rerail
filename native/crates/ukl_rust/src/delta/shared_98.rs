//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `bloom_x`, called.
pub(super) unsafe fn ie7a688e623432f08(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u32;
	let mut v6: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v22: R<2>;
	let mut v55: R<2>;
	v1 = k;
	v5 = 0u32;
	v6 = R([vdupq_n_u32(0); 2]);
	(v12, v13, v14, v15, v16, v17) = (v1, splat(0u32 as u32), splat(v5 as u32), a1, splat(v5 as u32), v6);
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v26 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v28 = clt_r(v13, splat(v26 as u32));
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v34 = add_r(splat(64u32 as u32), mul_r(v13, splat(16u32 as u32)));
					v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v34), 1);
					v38 = bsl_r(v29, v37, v14);
					v39 = ceq_r(v38, splat(16u32 as u32));
					v40 = v39;
					v41 = and_r(v29, v40);
					v43 = bsl_r(v41, sub_r(v15, splat(1u32 as u32)), v15);
					v46 = bsl_r(v41, ceq_r(v15, splat(0u32 as u32)), v39);
					v47 = and_r(v29, v46);
					v48 = bsl_r(v47, v13, v16);
					v49 = orr_r(v17, v47);
					v50 = bic_r(v29, v49);
					v51 = any(&v50);
					if v51 {
						v55 = bsl_r(v50, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15, v16, v17) = (v50, v55, v38, v43, v48, v49);
						continue 'l1;
					} else {
						(v20, v21) = (v49, v48);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v1, v20);
		return bsl_r(v22, splat(4294967295u32 as u32), v21);
	}
}

/// `consolidate_count_items`'s chunk of every lane.
pub(super) unsafe fn ie7addfc4dfa81a05(cx: Cx) {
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
	i6ea100f95d2c704b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn ie7d2d0a979b8cd07(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v71: bool;
	let mut v88: u64;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v123: R<4>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v186: R<4>;
	let mut v190: u64;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v283: bool;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v292: R<2>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v346: bool;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v306: R<2>;
	let mut v311: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v318: u32;
	let mut v319: u32;
	let mut v320: u32;
	let mut v321: bool;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v405: bool;
	let mut v331: R<2>;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v379: bool;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v414: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v448: bool;
	let mut v340: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v470: R<2>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v400: R<2>;
	let mut v436: R<2>;
	let mut v483: u64;
	let mut v484: u32;
	let mut v485: u32;
	let mut v486: u32;
	let mut v487: bool;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v509: bool;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v659: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v632: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v522: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v676: R<2>;
	let mut v679: R<2>;
	let mut v683: R<2>;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: bool;
	let mut v552: R<2>;
	let mut v555: R<2>;
	let mut v695: R<2>;
	let mut v696: R<4>;
	let mut v697: R<2>;
	let mut v698: R<4>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<4>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: bool;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: bool;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v726: u64;
	let mut v727: u32;
	let mut v728: u32;
	let mut v729: u32;
	let mut v730: bool;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v1133: R<4>;
	let mut v1135: R<2>;
	let mut v1139: R<2>;
	let mut v1140: R<2>;
	let mut v1141: bool;
	let mut v598: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v609: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v758: bool;
	let mut v743: R<2>;
	let mut v744: bool;
	let mut v1143: R<4>;
	let mut v615: u64;
	let mut v616: u32;
	let mut v617: u32;
	let mut v618: u32;
	let mut v619: u32;
	let mut v620: bool;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v628: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v1091: R<2>;
	let mut v625: R<2>;
	let mut v766: R<2>;
	let mut v771: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v806: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: bool;
	let mut v818: R<4>;
	let mut v819: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v836: bool;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v864: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v838: R<2>;
	let mut v1087: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: bool;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v849: R<2>;
	let mut v852: R<4>;
	let mut v853: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v891: R<2>;
	let mut v895: R<2>;
	let mut v903: R<2>;
	let mut v904: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: bool;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v919: R<2>;
	let mut v927: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v928: bool;
	let mut v1007: bool;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: bool;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: bool;
	let mut v947: R<2>;
	let mut v1020: R<2>;
	let mut v1024: R<2>;
	let mut v1028: R<2>;
	let mut v1032: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<2>;
	let mut v1039: R<2>;
	let mut v1042: R<2>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: bool;
	let mut v953: u64;
	let mut v954: u32;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: bool;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v1051: R<2>;
	let mut v1052: u64;
	let mut v1053: u32;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: bool;
	let mut v1058: R<2>;
	let mut v1061: R<2>;
	let mut v1080: R<4>;
	let mut v1081: R<2>;
	let mut v963: R<2>;
	let mut v966: R<2>;
	let mut v974: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1065: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: bool;
	let mut v975: bool;
	let mut v1075: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: bool;
	let mut v983: R<2>;
	let mut v991: R<2>;
	let mut v992: bool;
	let mut v995: R<2>;
	v28 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v59 = 0u32;
	v71 = false;
	v88 = (l64(a3)[first(&v28)] as u64);
	v90 = eq64(a3, splat64(v88 as u64));
	v91 = bic_r(v28, v90);
	v92 = any(&v91);
	if v92 {
		v94 = (cx.fp as u64 + 7936);
		v95 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v97 = (cx.fp as u64 + 62464);
		{ let f = [(v97 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
		{ let f = [(v95 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
		v100 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
		v102 = ceq_r(v100, splat(4294967295u32 as u32));
		v103 = and_r(v28, v102);
		v104 = bic_r(v28, v103);
		v105 = any(&v104);
		if v105 {
			'b7: {
				v109 = (words2(v100)[first(&v104)] as u32);
				v110 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v104, a5, a3, v109);
				v112 = lda_u32(add64(a3, splat64(12u64 as u64)), v104);
				v117 = bsl_w(v104, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v100, v112), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v119 = lda_u32(add64(a3, splat64(16u64 as u64)), v104);
				v123 = bsl_w(v104, add64(splat64(a2 as u64), cat_w(mul_r(v100, v119), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v129 = mul64(cat_w(mul_r(v100, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v131 = bsl_w(v104, add64(splat64(a4 as u64), v129), splat64(a4 as u64));
				v133 = bsl_w(v104, add64(splat64(a5 as u64), v129), splat64(a5 as u64));
				v136 = add_r(mul_r(sub_r(splat(a27 as u32), v110), splat(8u32 as u32)), a28);
				v137 = lda_u32(a3, v104);
				v142 = lda_u32(add64(v131, mul64(cat_w(add_r(splat(0u32 as u32), v137), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v104);
				v143 = cge_r(v136, v142);
				v144 = v143;
				v145 = bic_r(v104, v144);
				v146 = any(&v145);
				if v146 {
					v150 = lda_u32(add64(v133, splat64(360u64 as u64)), v145);
					v151 = cne_r(v150, splat(0u32 as u32));
					v152 = v151;
					v153 = bic_r(v145, v152);
					v155 = lda_u32(add64(v133, splat64(364u64 as u64)), v153);
					v158 = bsl_r(v145, orr_r(v151, cne_r(v155, splat(0u32 as u32))), v143);
					v161 = v158;
					break 'b7;
				} else {
					v161 = v143;
					break 'b7;
				}
			}
			v162 = v161;
			v163 = and_r(v104, v162);
			v164 = orr_r(v103, v163);
			v165 = bic_r(v104, v164);
			v166 = any(&v165);
			if v166 {
				v169 = cne_r(v136, splat(0u32 as u32));
				v170 = and_r(v165, v169);
				v171 = orr_r(v164, v170);
				v172 = bic_r(v165, v171);
				v173 = any(&v172);
				if v173 {
					'b14: {
						v176 = fla(cx.fp as u64 + 19968, 208);
						v177 = fla(cx.fp as u64 + 26624, 208);
						v178 = (l64(v123)[first(&v172)] as u64);
						v180 = eq64(v123, splat64(v178 as u64));
						v181 = bic_r(v172, v180);
						v182 = any(&v181);
						if v182 {
							idd5bdbc1e25d0a65(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, splat64(v94 as u64), v123);
							v186 = fla(cx.fp as u64 + 59904, 208);
							cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 59904), &v172, 208);
							break 'b14;
						} else {
							ifeb16811ed7153c4(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, v94, v178);
							v190 = (cx.fp as u64 + 59904);
							cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v190 as u64); 8], &v172, 208);
							break 'b14;
						}
					}
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v172, 208);
					v195 = lda_u32(add64(v117, splat64(40u64 as u64)), v172);
					v196 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, v94, v195);
					v197 = i214590a63c154d55(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, splat64(v94 as u64), v123);
					v199 = lda_u32(add64(v196, splat64(484u64 as u64)), v172);
					v201 = lda_u32(add64(v196, splat64(480u64 as u64)), v172);
					v203 = lda_u32(add64(v196, splat64(488u64 as u64)), v172);
					v204 = add64(v196, splat64(504u64 as u64));
					v205 = lda_u32(v204, v172);
					(v207, v208, v209) = (v172, splat(0u32 as u32), splat(v59 as u32));
					'l15: loop {
						'b20: {
							v210 = any(&v207);
							if v210 {
								v213 = clt_r(v208, v197);
								v214 = and_r(v207, v213);
								v215 = any(&v214);
								if v215 {
									'b27: {
										v219 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v208));
										v222 = lda_u32(add64(v196, cat_w(v219, R([vdupq_n_u32(0); 2]))), v214);
										v226 = lda_u32(add64(v196, cat_w(add_r(v219, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v214);
										v230 = lda_u32(add64(v196, cat_w(add_r(v219, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v214);
										v231 = ceq_r(v230, splat(0u32 as u32));
										v234 = and_r(v231, cgt_r(v226, splat(0u32 as u32)));
										v235 = and_r(v214, v234);
										v236 = any(&v235);
										if v236 {
											'b31: {
												v243 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v222)), R([vdupq_n_u32(0); 2]))), v235);
												v247 = lda_u32(add64(v196, cat_w(add_r(v243, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v235);
												v248 = cne_r(v247, splat(0u32 as u32));
												v249 = v248;
												v250 = and_r(v235, v249);
												v251 = any(&v250);
												if v251 {
													v267 = (l64(v196)[first(&v250)] as u64);
													v268 = (words2(v243)[first(&v250)] as u32);
													v269 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v250, v267, v268);
													v270 = bsl_r(v250, splat(if v269 { u32::MAX } else { 0 }), v248);
													v273 = v270;
													break 'b31;
												} else {
													v273 = v248;
													break 'b31;
												}
											}
											v274 = bsl_r(v235, v273, splat(if false { u32::MAX } else { 0 }));
											v254 = v274;
											break 'b27;
										} else {
											v254 = splat(if false { u32::MAX } else { 0 });
											break 'b27;
										}
									}
									v257 = add64(v196, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
									v258 = v254;
									v259 = and_r(v214, v258);
									v260 = bic_r(v214, v258);
									v262 = bsl_r(v260, splat(0u32 as u32), bsl_r(v259, splat(1u32 as u32), v209));
									sta_u32(v257, v214, v262);
									v264 = bic_r(v214, v171);
									v265 = any(&v264);
									if v265 {
										v277 = bsl_r(v264, add_r(v208, splat(1u32 as u32)), v208);
										(v207, v208, v209) = (v264, v277, v262);
										continue 'l15;
									} else {
										(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
										break 'b20;
									}
								} else {
									(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
									break 'b20;
								}
							} else {
								(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
								break 'b20;
							}
						}
						'l20: loop {
							'b30: {
								v283 = any(&v280);
								if v283 {
									v286 = clt_r(v281, v197);
									v287 = and_r(v280, v286);
									v288 = any(&v287);
									if v288 {
										'b38: {
											v292 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v281));
											v295 = add64(v196, cat_w(add_r(v292, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
											v296 = lda_u32(v295, v287);
											v298 = cne_r(and_r(v296, splat(1u32 as u32)), splat(0u32 as u32));
											v299 = v298;
											v300 = and_r(v287, v299);
											v301 = any(&v300);
											if v301 {
												v306 = lda_u32(add64(v196, cat_w(v292, R([vdupq_n_u32(0); 2]))), v300);
												v311 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v306)), R([vdupq_n_u32(0); 2]))), v300);
												v315 = lda_u32(add64(v196, cat_w(add_r(v311, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v300);
												v316 = bsl_r(v300, v315, v282);
												v317 = (l64(v196)[first(&v300)] as u64);
												v318 = (words2(v197)[first(&v300)] as u32);
												v319 = (words2(v203)[first(&v300)] as u32);
												v320 = (words2(v316)[first(&v300)] as u32);
												v321 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v300, v317, v318, v319, v320, v320);
												v322 = bsl_r(v300, splat(if v321 { u32::MAX } else { 0 }), v298);
												(v325, v326) = (v322, v316);
												break 'b38;
											} else {
												(v325, v326) = (v298, v282);
												break 'b38;
											}
										}
										'b48: {
											v327 = v325;
											v328 = and_r(v287, v327);
											v329 = any(&v328);
											if v329 {
												v331 = lda_u32(v295, v328);
												sta_u32(v295, v328, orr_r(v331, splat(2u32 as u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v336 = bic_r(v287, v171);
										v337 = any(&v336);
										if v337 {
											v340 = bsl_r(v336, add_r(v281, splat(1u32 as u32)), v281);
											(v280, v281, v282) = (v336, v340, v326);
											continue 'l20;
										} else {
											(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
											break 'b30;
										}
									} else {
										(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b30;
									}
								} else {
									(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b30;
								}
							}
							'l30: loop {
								'b41: {
									v346 = any(&v343);
									if v346 {
										v349 = clt_r(v344, v197);
										v350 = and_r(v343, v349);
										v351 = any(&v350);
										if v351 {
											'b49: {
												v355 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v344));
												v359 = lda_u32(add64(v196, cat_w(add_r(v355, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v350);
												v360 = ceq_r(v359, splat(0u32 as u32));
												v361 = v360;
												v362 = and_r(v350, v361);
												v366 = lda_u32(add64(v196, cat_w(add_r(v355, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v362);
												v369 = bsl_r(v350, and_r(v360, cgt_r(v366, splat(0u32 as u32))), v345);
												v370 = v369;
												v371 = and_r(v350, v370);
												v372 = any(&v371);
												if v372 {
													v375 = (l64(v196)[first(&v371)] as u64);
													v376 = (words2(v197)[first(&v371)] as u32);
													v377 = (words2(v203)[first(&v371)] as u32);
													v378 = (words2(v344)[first(&v371)] as u32);
													v379 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v371, v375, v376, v377, v378);
													v380 = bsl_r(v371, splat(if v379 { u32::MAX } else { 0 }), v369);
													v383 = v380;
													break 'b49;
												} else {
													v383 = v369;
													break 'b49;
												}
											}
											'b61: {
												v384 = v383;
												v385 = and_r(v350, v384);
												v386 = any(&v385);
												if v386 {
													v390 = add64(v196, cat_w(add_r(v355, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
													v391 = lda_u32(v390, v385);
													sta_u32(v390, v385, orr_r(v391, splat(8u32 as u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v396 = bic_r(v350, v171);
											v397 = any(&v396);
											if v397 {
												v400 = bsl_r(v396, add_r(v344, splat(1u32 as u32)), v344);
												(v343, v344, v345) = (v396, v400, v369);
												continue 'l30;
											} else {
												(v403, v404) = (v172, splat(0u32 as u32));
												break 'b41;
											}
										} else {
											(v403, v404) = (v172, splat(0u32 as u32));
											break 'b41;
										}
									} else {
										(v403, v404) = (v172, splat(0u32 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b52: {
										v405 = any(&v403);
										if v405 {
											v408 = clt_r(v404, v197);
											v409 = and_r(v403, v408);
											v410 = any(&v409);
											if v410 {
												'b62: {
													v414 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v404));
													v418 = lda_u32(add64(v196, cat_w(add_r(v414, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v409);
													v421 = cne_r(and_r(v418, splat(8u32 as u32)), splat(0u32 as u32));
													v422 = and_r(v409, v421);
													v423 = any(&v422);
													if v423 {
														sta_u32(add64(v196, cat_w(add_r(v414, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v422, splat(9u32 as u32));
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v432 = bic_r(v409, v171);
												v433 = any(&v432);
												if v433 {
													v436 = bsl_r(v432, add_r(v404, splat(1u32 as u32)), v404);
													(v403, v404) = (v432, v436);
													continue 'l41;
												} else {
													(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v448 = any(&v439);
											if v448 {
												v457 = clt_r(v440, v197);
												v458 = and_r(v439, v457);
												v459 = any(&v458);
												if v459 {
													'b75: {
														v463 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v440));
														v466 = lda_u32(add64(v196, cat_w(v463, R([vdupq_n_u32(0); 2]))), v458);
														v470 = lda_u32(add64(v196, cat_w(add_r(v463, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v458);
														v474 = lda_u32(add64(v196, cat_w(add_r(v463, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v458);
														v476 = cne_r(v474, splat(0u32 as u32));
														v477 = and_r(v458, v476);
														v478 = bic_r(v458, v477);
														v479 = bic_r(v478, v171);
														v480 = any(&v479);
														if v480 {
															v483 = (l64(v196)[first(&v479)] as u64);
															v484 = (words2(v197)[first(&v479)] as u32);
															v485 = (words2(v203)[first(&v479)] as u32);
															v486 = (words2(v440)[first(&v479)] as u32);
															v487 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v479, v483, v484, v485, v486);
															(v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v479, splat(0u32 as u32), v441, v442, v443, v444, v445, v446, v447);
															'l74: loop {
																v509 = any(&v500);
																if v509 {
																	v512 = clt_r(v501, v470);
																	v513 = and_r(v500, v512);
																	v514 = any(&v513);
																	if v514 {
																		'b94: {
																			v522 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), add_r(v466, v501))), R([vdupq_n_u32(0); 2]))), v513);
																			v526 = lda_u32(add64(v196, cat_w(add_r(v522, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v513);
																			v528 = ceq_r(v526, splat(0u32 as u32));
																			v529 = and_r(v513, v528);
																			v530 = bsl_r(v529, splat(0u32 as u32), v502);
																			v531 = bic_r(v513, v529);
																			v533 = ceq_r(v526, splat(2u32 as u32));
																			v534 = and_r(v531, v533);
																			v535 = bsl_r(v534, splat(3u32 as u32), v530);
																			v536 = orr_r(v529, v534);
																			v537 = bic_r(v531, v536);
																			v541 = lda_u32(add64(v196, cat_w(add_r(v522, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v537);
																			v543 = ceq_r(v541, splat(4294967295u32 as u32));
																			v544 = and_r(v537, v543);
																			v545 = bic_r(v537, v543);
																			v547 = bsl_r(v545, splat(2u32 as u32), bsl_r(v544, splat(1u32 as u32), v503));
																			v548 = bsl_r(v537, v547, v535);
																			if v487 {
																				v552 = bsl_r(v513, ceq_r(v548, splat(3u32 as u32)), splat(if v487 { u32::MAX } else { 0 }));
																				v555 = v552;
																				break 'b94;
																			} else {
																				v555 = splat(if v487 { u32::MAX } else { 0 });
																				break 'b94;
																			}
																		}
																		'b105: {
																			v556 = v555;
																			v557 = and_r(v513, v556);
																			v558 = bic_r(v513, v557);
																			v559 = bic_r(v558, v171);
																			v560 = any(&v559);
																			if v560 {
																				'b112: {
																					v563 = ceq_r(v548, splat(0u32 as u32));
																					v564 = and_r(v559, v563);
																					v565 = bic_r(v559, v563);
																					v567 = bsl_r(v564, add_r(v504, splat(1u32 as u32)), v504);
																					v569 = ceq_r(v548, splat(1u32 as u32));
																					v570 = and_r(v565, v569);
																					v571 = bic_r(v565, v569);
																					v573 = bsl_r(v570, add_r(v505, splat(1u32 as u32)), v505);
																					v574 = ceq_r(v548, splat(2u32 as u32));
																					v575 = v574;
																					v576 = and_r(v571, v575);
																					v577 = bic_r(v571, v575);
																					v579 = bsl_r(v576, add_r(v506, splat(1u32 as u32)), v506);
																					v581 = bsl_r(v577, add_r(v507, splat(1u32 as u32)), v507);
																					v582 = and_r(v559, v575);
																					v583 = any(&v582);
																					if v583 {
																						'b119: {
																							v598 = lda_u32(add64(v196, cat_w(add_r(add_r(v522, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v582);
																							v602 = lda_u32(add64(v196, cat_w(add_r(v522, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v582);
																							v603 = ceq_r(v598, v602);
																							v604 = v603;
																							v605 = bic_r(v582, v604);
																							v606 = any(&v605);
																							if v606 {
																								v615 = (l64(v196)[first(&v605)] as u64);
																								v616 = (words2(v197)[first(&v605)] as u32);
																								v617 = (words2(v203)[first(&v605)] as u32);
																								v618 = (words2(v598)[first(&v605)] as u32);
																								v619 = (words2(v602)[first(&v605)] as u32);
																								v620 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v605, v615, v616, v617, v618, v619);
																								v621 = bsl_r(v605, splat(if v620 { u32::MAX } else { 0 }), v603);
																								v624 = v621;
																								break 'b119;
																							} else {
																								v624 = v603;
																								break 'b119;
																							}
																						}
																						v625 = bsl_r(v582, v624, v574);
																						v609 = v625;
																						break 'b112;
																					} else {
																						v609 = v574;
																						break 'b112;
																					}
																				}
																				v610 = v609;
																				v611 = and_r(v559, v610);
																				v613 = bsl_r(v611, add_r(v508, splat(1u32 as u32)), v508);
																				(v586, v587, v588, v589, v590) = (v567, v573, v579, v581, v613);
																				break 'b105;
																			} else {
																				(v586, v587, v588, v589, v590) = (v504, v505, v506, v507, v508);
																				break 'b105;
																			}
																		}
																		v591 = bic_r(v513, v171);
																		v592 = any(&v591);
																		if v592 {
																			v628 = bsl_r(v591, add_r(v501, splat(1u32 as u32)), v501);
																			(v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v591, v628, v548, v547, v586, v587, v588, v589, v590);
																			continue 'l74;
																		} else {
																			(v490, v491, v492, v493, v494, v495, v496) = (v548, v547, v586, v587, v588, v589, v590);
																			break 'b75;
																		}
																	} else {
																		(v490, v491, v492, v493, v494, v495, v496) = (v502, v503, v504, v505, v506, v507, v508);
																		break 'b75;
																	}
																} else {
																	(v490, v491, v492, v493, v494, v495, v496) = (v502, v503, v504, v505, v506, v507, v508);
																	break 'b75;
																}
															}
														} else {
															(v490, v491, v492, v493, v494, v495, v496) = (v441, v442, v443, v444, v445, v446, v447);
															break 'b75;
														}
													}
													v497 = bic_r(v458, v171);
													v498 = any(&v497);
													if v498 {
														v632 = bsl_r(v497, add_r(v440, splat(1u32 as u32)), v440);
														(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v497, v632, v490, v491, v492, v493, v494, v495, v496);
														continue 'l52;
													} else {
														(v450, v451, v452, v453, v454) = (v492, v493, v494, v496, v495);
														break 'b65;
													}
												} else {
													(v450, v451, v452, v453, v454) = (v443, v444, v445, v447, v446);
													break 'b65;
												}
											} else {
												(v450, v451, v452, v453, v454) = (v443, v444, v445, v447, v446);
												break 'b65;
											}
										}
										if v173 {
											v636 = add_r(v205, mul_r(splat(4u32 as u32), v450));
											v638 = add_r(v636, mul_r(splat(4u32 as u32), v451));
											v640 = add_r(v638, mul_r(splat(4u32 as u32), v452));
											(v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v172, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, splat(0u32 as u32), splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v659 = any(&v643);
													if v659 {
														v670 = clt_r(v644, v197);
														v671 = and_r(v643, v670);
														v672 = any(&v671);
														if v672 {
															'b95: {
																v676 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v644));
																v679 = lda_u32(add64(v196, cat_w(v676, R([vdupq_n_u32(0); 2]))), v671);
																v683 = lda_u32(add64(v196, cat_w(add_r(v676, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v671);
																v687 = lda_u32(add64(v196, cat_w(add_r(v676, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v671);
																v689 = cne_r(v687, splat(0u32 as u32));
																v690 = and_r(v671, v689);
																v691 = any(&v690);
																if v691 {
																	v695 = bsl_r(v690, add_r(v645, splat(1u32 as u32)), v645);
																	v696 = fla(cx.fp as u64 + 20144, 208);
																	v697 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																	v698 = id14eea7e26701062(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v690, v94, v697, v644, 0u32);
																	v699 = lo::<2, 4>(v698);
																	v700 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																	v701 = id14eea7e26701062(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v690, v94, v700, v644, 1u32);
																	v702 = lo::<2, 4>(v701);
																	v703 = ceq_r(v646, splat(0u32 as u32));
																	v705 = orr_r(v703, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v699.0[r]), vreinterpretq_s32_u32(v647.0[r])))));
																	v706 = ceq_r(v699, v647);
																	v710 = orr_r(v705, and_r(v706, clt_r(v702, v648)));
																	v711 = and_r(v690, v710);
																	v712 = bsl_r(v711, v699, v647);
																	v713 = bsl_r(v711, v702, v648);
																	v714 = bsl_r(v711, v687, v646);
																	(v717, v718, v719, v720, v721) = (v690, v695, v714, v712, v713);
																	break 'b95;
																} else {
																	(v717, v718, v719, v720, v721) = (v58, v645, v646, v647, v648);
																	break 'b95;
																}
															}
															'b107: {
																v722 = bic_r(v671, v717);
																v723 = bic_r(v722, v171);
																v724 = any(&v723);
																if v724 {
																	v726 = (l64(v196)[first(&v723)] as u64);
																	v727 = (words2(v197)[first(&v723)] as u32);
																	v728 = (words2(v203)[first(&v723)] as u32);
																	v729 = (words2(v644)[first(&v723)] as u32);
																	v730 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v723, v726, v727, v728, v729);
																	(v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757) = (v723, splat(0u32 as u32), v649, v650, v651, v652, v653, v654, v655, v656, v657, v658);
																	'l106: loop {
																		v758 = any(&v746);
																		if v758 {
																			v761 = clt_r(v747, v683);
																			v762 = and_r(v746, v761);
																			v763 = any(&v762);
																			if v763 {
																				'b124: {
																					v766 = add_r(v679, v747);
																					v771 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v766)), R([vdupq_n_u32(0); 2]))), v762);
																					v775 = lda_u32(add64(v196, cat_w(add_r(v771, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v762);
																					v776 = add_r(v771, splat(48u32 as u32));
																					v780 = lda_u32(add64(v196, cat_w(add_r(v771, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v762);
																					v782 = ceq_r(v780, splat(0u32 as u32));
																					v783 = and_r(v762, v782);
																					v784 = bsl_r(v783, splat(0u32 as u32), v748);
																					v785 = bic_r(v762, v783);
																					v787 = ceq_r(v780, splat(2u32 as u32));
																					v788 = and_r(v785, v787);
																					v789 = bsl_r(v788, splat(3u32 as u32), v784);
																					v790 = orr_r(v783, v788);
																					v791 = bic_r(v785, v790);
																					v795 = lda_u32(add64(v196, cat_w(add_r(v771, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v791);
																					v797 = ceq_r(v795, splat(4294967295u32 as u32));
																					v798 = and_r(v791, v797);
																					v799 = bic_r(v791, v797);
																					v801 = bsl_r(v799, splat(2u32 as u32), bsl_r(v798, splat(1u32 as u32), v749));
																					v802 = bsl_r(v791, v801, v789);
																					if v730 {
																						v806 = bsl_r(v762, ceq_r(v802, splat(3u32 as u32)), splat(if v730 { u32::MAX } else { 0 }));
																						v809 = v806;
																						break 'b124;
																					} else {
																						v809 = splat(if v730 { u32::MAX } else { 0 });
																						break 'b124;
																					}
																				}
																				'b128: {
																					v810 = v809;
																					v811 = and_r(v762, v810);
																					v812 = bic_r(v762, v811);
																					v813 = bic_r(v812, v171);
																					v814 = any(&v813);
																					if v814 {
																						v818 = add64(v196, cat_w(add_r(v771, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
																						v819 = lda_u32(v818, v813);
																						(v833, v834, v835) = (v813, splat(0u32 as u32), splat(4294967295u32 as u32));
																						'l127: loop {
																							'b135: {
																								v836 = any(&v833);
																								if v836 {
																									v864 = clt_r(v834, splat(8u32 as u32));
																									v867 = and_r(v864, ceq_r(v835, splat(4294967295u32 as u32)));
																									v868 = and_r(v833, v867);
																									v869 = any(&v868);
																									if v869 {
																										v872 = cne_r(v819, splat(0u32 as u32));
																										v873 = v872;
																										v874 = and_r(v868, v873);
																										v880 = lda_u32(add64(v196, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v834))), R([vdupq_n_u32(0); 2]))), v874);
																										v883 = and_r(v872, ceq_r(v880, v819));
																										v884 = and_r(v868, v883);
																										v885 = bsl_r(v884, v834, v835);
																										v886 = bic_r(v868, v171);
																										v887 = any(&v886);
																										if v887 {
																											v891 = bsl_r(v886, add_r(v834, splat(1u32 as u32)), v834);
																											(v833, v834, v835) = (v886, v891, v885);
																											continue 'l127;
																										} else {
																											v838 = v885;
																											break 'b135;
																										}
																									} else {
																										v838 = v835;
																										break 'b135;
																									}
																								} else {
																									v838 = v835;
																									break 'b135;
																								}
																							}
																							'b140: {
																								sta_u32(add64(v196, cat_w(add_r(v771, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v813, v838);
																								v843 = ceq_r(v838, splat(4294967295u32 as u32));
																								v844 = ceq_r(v802, splat(0u32 as u32));
																								v846 = and_r(v843, v844);
																								v847 = and_r(v813, v846);
																								v849 = bsl_r(v847, add_r(v750, splat(1u32 as u32)), v750);
																								v852 = add64(v196, cat_w(add_r(v771, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
																								v853 = lda_u32(v852, v813);
																								v855 = cgt_r(v853, v751);
																								v856 = and_r(v813, v855);
																								v857 = lda_u32(v852, v856);
																								v858 = bsl_r(v856, v857, v751);
																								v859 = v844;
																								v860 = and_r(v813, v859);
																								v861 = bic_r(v813, v859);
																								v862 = any(&v860);
																								if v862 {
																									v895 = bsl_r(v860, add_r(v752, splat(1u32 as u32)), v752);
																									sta_u32(add64(v196, cat_w(add_r(v205, mul_r(splat(4u32 as u32), v752)), R([vdupq_n_u32(0); 2]))), v860, v766);
																									v903 = v895;
																									break 'b140;
																								} else {
																									v903 = v752;
																									break 'b140;
																								}
																							}
																							'b145: {
																								v904 = any(&v861);
																								if v904 {
																									'b146: {
																										v907 = ceq_r(v802, splat(1u32 as u32));
																										v908 = and_r(v861, v907);
																										v909 = bic_r(v861, v907);
																										v910 = any(&v908);
																										if v910 {
																											v919 = bsl_r(v908, add_r(v753, splat(1u32 as u32)), v753);
																											sta_u32(add64(v196, cat_w(add_r(v636, mul_r(splat(4u32 as u32), v753)), R([vdupq_n_u32(0); 2]))), v908, v766);
																											v927 = v919;
																											break 'b146;
																										} else {
																											v927 = v753;
																											break 'b146;
																										}
																									}
																									v928 = any(&v909);
																									if v928 {
																										'b159: {
																											v930 = ceq_r(v802, splat(2u32 as u32));
																											v931 = v930;
																											v932 = and_r(v909, v931);
																											v933 = any(&v932);
																											if v933 {
																												'b164: {
																													v939 = lda_u32(add64(v196, cat_w(add_r(v776, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v932);
																													v940 = lda_u32(v818, v932);
																													v941 = ceq_r(v939, v940);
																													v942 = v941;
																													v943 = bic_r(v932, v942);
																													v944 = any(&v943);
																													if v944 {
																														v953 = (l64(v196)[first(&v943)] as u64);
																														v954 = (words2(v197)[first(&v943)] as u32);
																														v955 = (words2(v203)[first(&v943)] as u32);
																														v956 = (words2(v939)[first(&v943)] as u32);
																														v957 = (words2(v940)[first(&v943)] as u32);
																														v958 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v943, v953, v954, v955, v956, v957);
																														v959 = bsl_r(v943, splat(if v958 { u32::MAX } else { 0 }), v941);
																														v962 = v959;
																														break 'b164;
																													} else {
																														v962 = v941;
																														break 'b164;
																													}
																												}
																												v963 = bsl_r(v932, v962, v930);
																												v947 = v963;
																												break 'b159;
																											} else {
																												v947 = v930;
																												break 'b159;
																											}
																										}
																										'b168: {
																											v948 = v947;
																											v949 = and_r(v909, v948);
																											v950 = bic_r(v909, v948);
																											v951 = any(&v949);
																											if v951 {
																												v966 = bsl_r(v949, add_r(v754, splat(1u32 as u32)), v754);
																												sta_u32(add64(v196, cat_w(add_r(v638, mul_r(splat(4u32 as u32), v754)), R([vdupq_n_u32(0); 2]))), v949, v766);
																												v974 = v966;
																												break 'b168;
																											} else {
																												v974 = v754;
																												break 'b168;
																											}
																										}
																										v975 = any(&v950);
																										if v975 {
																											'b175: {
																												v977 = and_r(v950, v931);
																												v978 = bic_r(v950, v931);
																												v979 = any(&v977);
																												if v979 {
																													v983 = bsl_r(v977, add_r(v755, splat(1u32 as u32)), v755);
																													sta_u32(add64(v196, cat_w(add_r(v638, mul_r(splat(4u32 as u32), v755)), R([vdupq_n_u32(0); 2]))), v977, v766);
																													v991 = v983;
																													break 'b175;
																												} else {
																													v991 = v755;
																													break 'b175;
																												}
																											}
																											v992 = any(&v978);
																											if v992 {
																												v995 = bsl_r(v978, add_r(v756, splat(1u32 as u32)), v756);
																												sta_u32(add64(v196, cat_w(add_r(v640, mul_r(splat(4u32 as u32), v756)), R([vdupq_n_u32(0); 2]))), v978, v766);
																												(v913, v914, v915, v916) = (v927, v974, v991, v995);
																												break 'b145;
																											} else {
																												(v913, v914, v915, v916) = (v927, v974, v991, v756);
																												break 'b145;
																											}
																										} else {
																											(v913, v914, v915, v916) = (v927, v974, v755, v756);
																											break 'b145;
																										}
																									} else {
																										(v913, v914, v915, v916) = (v927, v754, v755, v756);
																										break 'b145;
																									}
																								} else {
																									(v913, v914, v915, v916) = (v753, v754, v755, v756);
																									break 'b145;
																								}
																							}
																							(v1003, v1004, v1005, v1006) = (v813, splat(0u32 as u32), v776, v757);
																							'l147: loop {
																								'b156: {
																									v1007 = any(&v1003);
																									if v1007 {
																										v1013 = clt_r(v1004, v775);
																										v1014 = and_r(v1003, v1013);
																										v1015 = any(&v1014);
																										if v1015 {
																											'b167: {
																												v1020 = lda_u32(add64(v196, cat_w(v1005, R([vdupq_n_u32(0); 2]))), v1014);
																												v1024 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1014);
																												v1028 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1014);
																												v1032 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1014);
																												v1036 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v1014);
																												v1037 = cne_r(v1020, splat(5u32 as u32));
																												v1039 = and_r(v1037, cne_r(v1020, splat(7u32 as u32)));
																												v1042 = and_r(v1039, ceq_r(and_r(v1032, splat(255u32 as u32)), splat(255u32 as u32)));
																												v1044 = and_r(v1042, cne_r(v1036, splat(0u32 as u32)));
																												v1045 = v1044;
																												v1046 = and_r(v1014, v1045);
																												v1047 = any(&v1046);
																												if v1047 {
																													v1051 = orr_r(v1028, R(core::array::from_fn(|r| vshlq_u32(v1036.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																													v1052 = (l64(v196)[first(&v1046)] as u64);
																													v1053 = (words2(v199)[first(&v1046)] as u32);
																													v1054 = (words2(v201)[first(&v1046)] as u32);
																													v1055 = (words2(v1024)[first(&v1046)] as u32);
																													v1056 = (words2(v1051)[first(&v1046)] as u32);
																													v1057 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1046, v1052, v1053, v1054, v1055, v1056);
																													v1058 = bsl_r(v1046, splat(if v1057 { u32::MAX } else { 0 }), v1044);
																													v1061 = v1058;
																													break 'b167;
																												} else {
																													v1061 = v1044;
																													break 'b167;
																												}
																											}
																											v1062 = v1061;
																											v1063 = and_r(v1014, v1062);
																											v1065 = bsl_r(v1063, add_r(v1006, splat(1u32 as u32)), v1006);
																											v1070 = bsl_r(v1014, add_r(v1005, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1028)))), v1005);
																											v1071 = bic_r(v1014, v171);
																											v1072 = any(&v1071);
																											if v1072 {
																												v1075 = bsl_r(v1071, add_r(v1004, splat(1u32 as u32)), v1004);
																												(v1003, v1004, v1005, v1006) = (v1071, v1075, v1070, v1065);
																												continue 'l147;
																											} else {
																												(v1009, v1010) = (v1070, v1065);
																												break 'b156;
																											}
																										} else {
																											(v1009, v1010) = (v1005, v1006);
																											break 'b156;
																										}
																									} else {
																										(v1009, v1010) = (v1005, v1006);
																										break 'b156;
																									}
																								}
																								if v730 {
																									v1080 = add64(v196, cat_w(add_r(v1009, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
																									v1081 = lda_u32(v1080, v813);
																									sta_u32(v1080, v813, orr_r(v1081, splat(16777216u32 as u32)));
																									(v822, v823, v824, v825, v826, v827, v828, v829) = (v849, v858, v903, v913, v914, v915, v916, v1010);
																									break 'b128;
																								} else {
																									(v822, v823, v824, v825, v826, v827, v828, v829) = (v849, v858, v903, v913, v914, v915, v916, v1010);
																									break 'b128;
																								}
																							}
																						}
																					} else {
																						(v822, v823, v824, v825, v826, v827, v828, v829) = (v750, v751, v752, v753, v754, v755, v756, v757);
																						break 'b128;
																					}
																				}
																				v830 = bic_r(v762, v171);
																				v831 = any(&v830);
																				if v831 {
																					v1087 = bsl_r(v830, add_r(v747, splat(1u32 as u32)), v747);
																					(v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757) = (v830, v1087, v802, v801, v822, v823, v824, v825, v826, v827, v828, v829);
																					continue 'l106;
																				} else {
																					(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v802, v801, v822, v823, v824, v825, v826, v827, v828, v829);
																					break 'b107;
																				}
																			} else {
																				(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v748, v749, v750, v751, v752, v753, v754, v755, v756, v757);
																				break 'b107;
																			}
																		} else {
																			(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v748, v749, v750, v751, v752, v753, v754, v755, v756, v757);
																			break 'b107;
																		}
																	}
																} else {
																	(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v649, v650, v651, v652, v653, v654, v655, v656, v657, v658);
																	break 'b107;
																}
															}
															v743 = bic_r(v671, v171);
															v744 = any(&v743);
															if v744 {
																v1091 = bsl_r(v743, add_r(v644, splat(1u32 as u32)), v644);
																(v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v743, v1091, v718, v719, v720, v721, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																continue 'l76;
															} else {
																(v661, v662, v663, v664, v665, v666, v667) = (v742, v718, v736, v735, v719, v720, v721);
																break 'b87;
															}
														} else {
															(v661, v662, v663, v664, v665, v666, v667) = (v658, v645, v652, v651, v646, v647, v648);
															break 'b87;
														}
													} else {
														(v661, v662, v663, v664, v665, v666, v667) = (v658, v645, v652, v651, v646, v647, v648);
														break 'b87;
													}
												}
												if v173 {
													'b102: {
														sta_u32(add64(v196, splat64(476u64 as u64)), v172, v661);
														sta_u32(add64(v196, splat64(460u64 as u64)), v172, v662);
														sta_u32(add64(v196, splat64(496u64 as u64)), v172, v663);
														sta_u32(add64(v196, splat64(500u64 as u64)), v172, v450);
														sta_u32(v204, v172, v205);
														sta_u32(add64(v196, splat64(512u64 as u64)), v172, v451);
														sta_u32(add64(v196, splat64(516u64 as u64)), v172, v636);
														sta_u32(add64(v196, splat64(520u64 as u64)), v172, v452);
														sta_u32(add64(v196, splat64(524u64 as u64)), v172, v638);
														sta_u32(add64(v196, splat64(528u64 as u64)), v172, v454);
														sta_u32(add64(v196, splat64(532u64 as u64)), v172, v640);
														sta_u32(add64(v196, splat64(508u64 as u64)), v172, v664);
														sta_u32(add64(v196, splat64(536u64 as u64)), v172, v453);
														v1120 = cne_r(v665, splat(0u32 as u32));
														v1121 = and_r(v172, v1120);
														v1122 = any(&v1121);
														if v1122 {
															sta_u32(add64(v196, splat64(464u64 as u64)), v1121, v665);
															sta_u32(add64(v196, splat64(468u64 as u64)), v1121, v666);
															sta_u32(add64(v196, splat64(472u64 as u64)), v1121, v667);
															break 'b102;
														} else {
															break 'b102;
														}
													}
													v1133 = add64(v133, splat64(408u64 as u64));
													v1135 = lda_u32(add64(v196, splat64(492u64 as u64)), v172);
													sta_u32(v1133, v172, sub_r(v1135, splat(320u32 as u32)));
													v1139 = cne_r(v662, splat(0u32 as u32));
													v1140 = and_r(v172, v1139);
													v1141 = any(&v1140);
													if v1141 {
														v1143 = add64(v133, splat64(360u64 as u64));
														sta_u32(v1143, v1140, orr_r(splat(2147483648u32 as u32), v665));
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
		} else {
			return ;
		}
	} else {
		i67e510b0ed12e685(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v28, a0, a1, a2, v88, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `chains_count_items_inner`, called.
pub(super) unsafe fn ie7fef108d4e9c3fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v102: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	v6 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (l64(a3)[first(&v6)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b9: {
				v64 = lda_u32(a3, v59);
				v66 = ceq_r(v64, splat(0u32 as u32));
				v67 = and_r(v59, v66);
				v68 = any(&v67);
				if v68 {
					v71 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v67, 176);
					v73 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v67, v71);
					v75 = ne64(v73, splat64(0u64 as u64));
					v76 = and_r(v67, v75);
					v77 = any(&v76);
					if v77 {
						sta_u32(v73, v76, splat(0u32 as u32));
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v83, v84, v85, v86) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v87 = any(&v83);
					if v87 {
						v92 = lda_u32(add64(a3, splat64(8u64 as u64)), v83);
						v94 = clt_r(v84, v92);
						v95 = and_r(v83, v94);
						v96 = any(&v95);
						if v96 {
							'b17: {
								v102 = mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v104 = mul64(cat_w(v102, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v105 = add64(splat64(a4 as u64), v104);
								v106 = add64(splat64(a5 as u64), v104);
								v107 = lda_u32(a3, v95);
								v112 = lda_u32(add64(v105, mul64(cat_w(add_r(splat(32u32 as u32), v107), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v95);
								v113 = cne_r(v112, splat(0u32 as u32));
								v114 = v113;
								v115 = and_r(v95, v114);
								v116 = any(&v115);
								if v116 {
									v120 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v115, v102), 4);
									v121 = cne_r(v120, splat(0u32 as u32));
									v122 = v121;
									v123 = bic_r(v115, v122);
									v125 = ld_u32(base_on(&v123, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v123, v102), 4);
									v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v85);
									v130 = bsl_r(v115, ceq_r(v128, R([vdupq_n_u32(0); 2])), v113);
									(v133, v134) = (v130, v128);
									break 'b17;
								} else {
									(v133, v134) = (v113, v85);
									break 'b17;
								}
							}
							'b20: {
								v135 = v133;
								v136 = and_r(v95, v135);
								v137 = any(&v136);
								if v137 {
									v139 = lda_u32(a3, v136);
									v143 = add64(v105, mul64(cat_w(add_r(splat(160u32 as u32), v139), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v144 = lda_u32(v143, v136);
									sta_u32(v143, v136, add_r(v144, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v149 = bic_r(v95, v135);
								if v137 {
									v152 = lda_u32(add64(a3, splat64(16u64 as u64)), v136);
									v155 = add64(splat64(a2 as u64), cat_w(mul_r(v84, v152), R([vdupq_n_u32(0); 2])));
									v156 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v136, 176);
									v158 = i66b51067c7999ae9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v136, v156, v155);
									v159 = bsl_r(v136, v158, v86);
									v162 = v159;
									break 'b23;
								} else {
									v162 = v86;
									break 'b23;
								}
							}
							v163 = bsl_r(v149, splat(0u32 as u32), v162);
							v164 = (l64(v105)[first(&v95)] as u64);
							v165 = (words2(v163)[first(&v95)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v164, a3, v165);
							v167 = bic_r(v95, v58);
							v168 = any(&v167);
							if v168 {
								v171 = bsl_r(v167, add_r(v84, splat(1u32 as u32)), v84);
								(v83, v84, v85, v86) = (v167, v171, v134, v163);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ic0ab125c75cc4b8c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe fn ie813978ce3be84b1(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v46: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<2, 4>(v17);
			v20 = lo::<2, 4>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 2]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `wv_step`, called.
pub(super) unsafe fn ie85d0b910bd45236(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, splat(0u32 as u32), v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(v35, a2);
					v42 = and_r(v39, clt_r(v35, v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v59 = bsl_r(v43, add_r(v35, splat(1u32 as u32)), v35);
							(v34, v35, v36) = (v43, v59, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i068f508edfe86a40(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `wv_val`, called.
pub(super) unsafe fn ie8778a66a45d5746(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a5), 1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v22 = add_r(a5, splat(4u32 as u32));
			v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v22), 1);
			v26 = ia4f035fa61eaf573(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v32 = add_r(a5, splat(8u32 as u32));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v32), 1);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 2]));
			v37 = add_r(a5, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v37), 1);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `work_of`, called.
pub(super) unsafe fn ie87e1bc2c60190ed(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: u32;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	v1 = k;
	v8 = fla(cx.fp as u64 + 512, 64);
	v9 = (!63u32);
	{ let i = words2(iota(0)); stj_u64(v1, add64(a0, splat64(((((623u32 & v9)) as u64)) as u64)), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 520, 64);
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla(cx.fp as u64 + 524, 64);
	{ let i = words2(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 528, 64);
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla(cx.fp as u64 + 532, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla(cx.fp as u64 + 536, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64 + 536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla(cx.fp as u64 + 540, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64 + 540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla(cx.fp as u64 + 544, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64 + 544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64 + 524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla(cx.fp as u64 + 548, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64 + 548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla(cx.fp as u64 + 552, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64 + 552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla(cx.fp as u64 + 556, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64 + 556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla(cx.fp as u64 + 560, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64 + 560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla(cx.fp as u64 + 564, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64 + 564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla(cx.fp as u64 + 568, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64 + 568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla(cx.fp as u64 + 572, 64);
	{ let i = words2(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64 + 572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla(cx.fp as u64 + 3072, 64);
	cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 512), &v1, 64);
	return ;
}

/// `wv_key_lowest`, called.
pub(super) unsafe fn ie88ad67c3e889237(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v156: R<4>;
	let mut v160: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v184: bool;
	let mut v129: bool;
	let mut v143: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v186: R<2>;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v187: R<2>;
	let mut v140: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v218: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v266: R<2>;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v298: R<2>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v308: R<4>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v315: bool;
	let mut v333: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v26 = (l64(a0)[first(&v4)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(a5, splat(4294967295u32 as u32));
			v34 = and_r(v4, v33);
			v35 = bic_r(v4, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v35, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v53 = any(&v44);
						if v53 {
							v61 = add64(a0, splat64(176u64 as u64));
							v62 = lda_u64(v61, v44);
							v66 = lda_u32(add64(v62, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
							v67 = bsl_r(v44, v66, v46);
							v68 = clt_r(v45, v67);
							v71 = and_r(v68, clt_r(v47, splat(2u32 as u32)));
							v72 = and_r(v44, v71);
							v73 = any(&v72);
							if v73 {
								'b16: {
									v76 = add64(a0, splat64(184u64 as u64));
									v77 = lda_u64(v76, v72);
									v78 = i23e58c204f74e21a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v72, v77, a2, v45);
									v79 = ceq_r(v78, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v72, v80);
									v82 = any(&v81);
									if v82 {
										v85 = lda_u64(v61, v81);
										v90 = bsl_r(v81, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v45)))), v48);
										v93 = lda_u32(add64(v85, cat_w(v90, R([vdupq_n_u32(0); 2]))), v81);
										v95 = bsl_r(v81, cne_r(v93, splat(1u32 as u32)), v79);
										(v98, v99) = (v95, v90);
										break 'b16;
									} else {
										(v98, v99) = (v79, v48);
										break 'b16;
									}
								}
								'b24: {
									v100 = v98;
									v101 = and_r(v72, v100);
									v102 = bic_r(v72, v101);
									v103 = bic_r(v102, v34);
									v104 = any(&v103);
									if v104 {
										'b26: {
											v107 = ceq_r(v47, splat(0u32 as u32));
											v108 = and_r(v103, v107);
											v109 = bic_r(v103, v107);
											v110 = any(&v108);
											if v110 {
												v121 = bsl_r(v108, v78, v49);
												v122 = lda_u64(v76, v108);
												v123 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v108, a0, v122, a2, a3, a4, v45);
												v124 = bsl_w(v108, v123, v50);
												(v127, v128) = (v121, v124);
												break 'b26;
											} else {
												(v127, v128) = (v49, v50);
												break 'b26;
											}
										}
										'b36: {
											v129 = any(&v109);
											if v129 {
												v131 = bsl_r(v109, v78, v51);
												v132 = lda_u64(v76, v109);
												v133 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, a0, v132, a2, a3, a4, v45);
												v134 = bsl_w(v109, v133, v52);
												(v137, v138) = (v131, v134);
												break 'b36;
											} else {
												(v137, v138) = (v51, v52);
												break 'b36;
											}
										}
										v140 = bsl_r(v103, add_r(v47, splat(1u32 as u32)), v47);
										(v113, v114, v115, v116, v117) = (v140, v127, v128, v137, v138);
										break 'b24;
									} else {
										(v113, v114, v115, v116, v117) = (v47, v49, v50, v51, v52);
										break 'b24;
									}
								}
								v118 = bic_r(v72, v34);
								v119 = any(&v118);
								if v119 {
									v143 = bsl_r(v118, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v118, v143, v67, v113, v99, v114, v115, v116, v117);
									continue 'l6;
								} else {
									(v55, v56, v57, v58, v59) = (v113, v114, v116, v115, v117);
									break 'b11;
								}
							} else {
								(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
								break 'b11;
							}
						} else {
							(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
							break 'b11;
						}
					}
					if v36 {
						'b21: {
							v146 = fla(cx.fp as u64 + 10752, 352);
							v147 = fla(cx.fp as u64 + 22016, 352);
							v148 = (l64(a0)[first(&v35)] as u64);
							v150 = eq64(a0, splat64(v148 as u64));
							v151 = bic_r(v35, v150);
							v152 = any(&v151);
							if v152 {
								i07963f1896fde1c1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, a0, a5);
								v156 = fla(cx.fp as u64 + 52736, 352);
								cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 52736), &v35, 352);
								break 'b21;
							} else {
								i8267b0ce0565af18(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v148, a5);
								v160 = fla(cx.fp as u64 + 52736, 352);
								cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 52736), &v35, 352);
								break 'b21;
							}
						}
						cpyb((cx.fp as u64 + 10752), (cx.fp as u64 + 22016), &v35, 352);
						v164 = fla(cx.fp as u64 + 11052, 352);
						{ let i = words2(iota(0)); stj_u32(v35, v55, |j| (((cx.fp as u64 + 11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v166 = fla(cx.fp as u64 + 11032, 352);
						v167 = cat_w(v56, R([vdupq_n_u32(0); 2]));
						{ let i = words2(iota(0)); stj_u64(v35, orr_r(v167, shl64(cat_w(v57, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v172 = fla(cx.fp as u64 + 11016, 352);
						{ let i = words2(iota(0)); stj_u64(v35, v58, |j| (((cx.fp as u64 + 11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v174 = fla(cx.fp as u64 + 11024, 352);
						{ let i = words2(iota(0)); stj_u64(v35, v59, |j| (((cx.fp as u64 + 11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v176 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v146);
						(v178, v179, v180, v181, v182, v183) = (v35, v176, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
						'l25: loop {
							'b35: {
								v184 = any(&v178);
								if v184 {
									v190 = cne_r(v179, splat(4294967295u32 as u32));
									v191 = and_r(v178, v190);
									v192 = any(&v191);
									if v192 {
										'b40: {
											v196 = cge_r(v179, v180);
											v197 = and_r(v191, v196);
											v198 = bic_r(v191, v197);
											v199 = bic_r(v198, v34);
											v200 = any(&v199);
											if v200 {
												(v212, v213, v214, v215, v216, v217) = (v199, splat(0u32 as u32), v181, splat(if true { u32::MAX } else { 0 }), v182, v183);
												'l39: loop {
													'b47: {
														v218 = any(&v212);
														if v218 {
															v228 = add64(a0, splat64(176u64 as u64));
															v229 = lda_u64(v228, v212);
															v233 = lda_u32(add64(v229, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v212);
															v234 = bsl_r(v212, v233, v214);
															v237 = and_r(clt_r(v213, v234), v215);
															v238 = and_r(v212, v237);
															v239 = any(&v238);
															if v239 {
																'b50: {
																	v246 = bsl_r(v238, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213)))), v216);
																	v247 = lda_u64(v228, v238);
																	v250 = lda_u32(add64(v247, cat_w(v246, R([vdupq_n_u32(0); 2]))), v238);
																	v252 = ceq_r(v250, splat(3u32 as u32));
																	v253 = and_r(v238, v252);
																	v254 = bic_r(v238, v252);
																	v255 = any(&v253);
																	if v255 {
																		v258 = add64(a0, splat64(184u64 as u64));
																		v259 = lda_u64(v258, v253);
																		v260 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v259, a2, a5, v179, v213);
																		v261 = lda_u64(v258, v253);
																		v262 = lda_u64(v228, v253);
																		v266 = lda_u32(add64(v262, cat_w(add_r(v246, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v253);
																		v269 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v261, a2, a5, v179, and_r(R(core::array::from_fn(|r| vshlq_u32(v266.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v271 = bsl_r(v253, eq64(v260, v269), v215);
																		v274 = v271;
																		break 'b50;
																	} else {
																		v274 = v215;
																		break 'b50;
																	}
																}
																'b55: {
																	v275 = any(&v254);
																	if v275 {
																		'b56: {
																			v277 = ceq_r(v250, splat(4u32 as u32));
																			v280 = orr_r(v277, ceq_r(v250, splat(5u32 as u32)));
																			v281 = and_r(v254, v280);
																			v282 = bic_r(v254, v280);
																			v283 = any(&v281);
																			if v283 {
																				v292 = lda_u64(add64(a0, splat64(184u64 as u64)), v281);
																				v293 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v281, a0, v292, a2, a5, v179, v213);
																				v294 = lda_u64(v228, v281);
																				v298 = lda_u32(add64(v294, cat_w(add_r(v246, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v281);
																				v299 = cat_w(v298, R([vdupq_n_u32(0); 2]));
																				v303 = lda_u32(add64(v294, cat_w(add_r(v246, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v281);
																				v308 = bsl_w(v281, orr_r(v299, shl64(cat_w(v303, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v217);
																				v310 = bsl_r(v281, eq64(v293, v308), v274);
																				(v313, v314) = (v310, v308);
																				break 'b56;
																			} else {
																				(v313, v314) = (v274, v217);
																				break 'b56;
																			}
																		}
																		v315 = any(&v282);
																		if v315 {
																			v318 = ceq_r(v250, splat(1u32 as u32));
																			v319 = and_r(v282, v318);
																			v320 = any(&v319);
																			if v320 {
																				v323 = add64(a0, splat64(184u64 as u64));
																				v324 = lda_u64(v323, v319);
																				v325 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v324, a2, a5, v179, v213);
																				v326 = lda_u64(v323, v319);
																				v327 = i794add7717236752(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v326, a2, a3, a4, v213);
																				v329 = bsl_r(v319, eq64(v325, v327), v313);
																				(v286, v287) = (v329, v314);
																				break 'b55;
																			} else {
																				(v286, v287) = (v313, v314);
																				break 'b55;
																			}
																		} else {
																			(v286, v287) = (v313, v314);
																			break 'b55;
																		}
																	} else {
																		(v286, v287) = (v274, v217);
																		break 'b55;
																	}
																}
																v288 = bic_r(v238, v34);
																v289 = any(&v288);
																if v289 {
																	v333 = bsl_r(v288, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214, v215, v216, v217) = (v288, v333, v234, v286, v246, v287);
																	continue 'l39;
																} else {
																	(v220, v221, v222, v223) = (v286, v234, v246, v287);
																	break 'b47;
																}
															} else {
																(v220, v221, v222, v223) = (v215, v234, v216, v217);
																break 'b47;
															}
														} else {
															(v220, v221, v222, v223) = (v215, v214, v216, v217);
															break 'b47;
														}
													}
													v224 = v220;
													v225 = and_r(v199, v224);
													v226 = bsl_r(v225, v179, v180);
													(v205, v206, v207, v208) = (v226, v221, v222, v223);
													break 'b40;
												}
											} else {
												(v205, v206, v207, v208) = (v180, v181, v182, v183);
												break 'b40;
											}
										}
										v209 = bic_r(v191, v34);
										v210 = any(&v209);
										if v210 {
											v336 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v146);
											v337 = bsl_r(v209, v336, v179);
											(v178, v179, v180, v181, v182, v183) = (v209, v337, v205, v206, v207, v208);
											continue 'l25;
										} else {
											v186 = v205;
											break 'b35;
										}
									} else {
										v186 = v180;
										break 'b35;
									}
								} else {
									v186 = v180;
									break 'b35;
								}
							}
							v187 = bsl_r(v35, v186, splat(4294967295u32 as u32));
							v40 = v187;
							break 'b5;
						}
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v38 = ib83acc404cee14a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, a1, a2, a3, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `ranged_get`, called.
pub(super) unsafe fn ie8aab85537dbd3d5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v53: R<4>;
	let mut v74: R<4>;
	let mut v55: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v72: R<4>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v64 = i9f831067ca339887(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `consolidate_passes_items`'s chunk of every lane.
pub(super) unsafe fn ie8bc64a77acb48a0(cx: Cx) {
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
	ia1fbcfca7431b9d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_row`, called.
pub(super) unsafe fn ie8c3e05777a2a518(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `text_utf8`, called.
pub(super) unsafe fn ie8ec2fb628c396a6(cx: Cx, k: R<2>, a0: R<2>, a1: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words2(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words2(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `k0_relation`, called.
pub(super) unsafe fn ie8fd468321002e1e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a3)[first(&v0)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = i125562016da45159(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
				v28 = ceq_r(v26, splat(4294967295u32 as u32));
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					sta_u32(a3, v29, a1);
					(v39, v40) = (v29, 3u32);
					break 'b6;
				} else {
					(v39, v40) = (v5, v7);
					break 'b6;
				}
			}
			v41 = bic_r(v0, v39);
			v42 = any(&v41);
			if v42 {
				v44 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v41, a0, v26);
				sta_u64(a2, v41, v44);
				v46 = bsl_r(v41, splat(4294967295u32 as u32), splat(v40 as u32));
				v34 = v46;
				break 'b5;
			} else {
				v34 = splat(v40 as u32);
				break 'b5;
			}
		} else {
			v32 = icfb88b11b2768e7b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, v14, v19);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

