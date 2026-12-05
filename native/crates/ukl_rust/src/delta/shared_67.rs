//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_seed_seed`'s chunk of every lane.
pub(super) unsafe fn iea3b85858ba80db1(cx: Cx) {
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
	ib6118f3e54a2a5d0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xwalk`, called.
pub(super) unsafe fn iea44d1ce03829e03(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v331: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v356: R<4>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v374: bool;
	let mut v434: R<4>;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v454: R<4>;
	let mut v455: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<4>;
	let mut v472: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v389: R<4>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v491: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v397: R<2>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v204: R<4>;
	let mut v208: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v518: R<4>;
	let mut v522: R<4>;
	let mut v585: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v409: R<4>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v592: R<2>;
	let mut v595: R<2>;
	let mut v220: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v533: bool;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v431: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v603: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v624: R<2>;
	let mut v673: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: bool;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v688: bool;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v643: R<2>;
	let mut v645: R<2>;
	let mut v648: R<2>;
	let mut v703: R<4>;
	let mut v704: u64;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v712: R<4>;
	let mut v716: R<4>;
	let mut v724: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v738: bool;
	let mut v730: R<2>;
	let mut v731: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v670: R<2>;
	let mut v750: R<4>;
	let mut v751: R<4>;
	let mut v752: u64;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v868: bool;
	let mut v760: R<4>;
	let mut v764: R<4>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v775: bool;
	let mut v889: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: bool;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v780: R<2>;
	let mut v781: R<4>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v798: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: bool;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v907: R<2>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v809: R<4>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v813: R<2>;
	let mut v816: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v922: R<2>;
	let mut v821: R<2>;
	let mut v823: R<2>;
	let mut v826: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: bool;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: bool;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v836: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: bool;
	let mut v944: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v858: R<2>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v31 = (l64(a0)[first(&v3) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = (l64(a3)[first(&v3) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v3);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v3);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v50 = i1cd38c58c7b913f5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v3, v52);
			v54 = bic_r(v3, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v70);
							v94 = i16398f17bf726739(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = i3d8ceed777f0ecdd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = if431d43a0991c62f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v14 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v14 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = i3d8ceed777f0ecdd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b56: {
									v195 = fla((cx.fp as u64).wrapping_add(12288), 368);
									v196 = fla((cx.fp as u64).wrapping_add(24064), 368);
									v197 = (l64(a0)[first(&v150) & 7] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										i69ff50df548f54d8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla((cx.fp as u64).wrapping_add(71680), 368);
										cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(71680), &v150, 368);
										break 'b56;
									} else {
										idbe17bd5b7f16c6c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla((cx.fp as u64).wrapping_add(71680), 368);
										cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(71680), &v150, 368);
										break 'b56;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(24064), &v150, 368);
								i1fa098e7f1d0d9d5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, a0, v195, v50, v166);
								v213 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v150, v195);
								(v215, v216, v217, v218, v219) = (v150, v213, v149, splat(0u32 as u32), v148);
								'l62: loop {
									'b77: {
										v220 = any(&v215);
										if v220 {
											v229 = cne_r(v216, splat(4294967295u32 as u32));
											v230 = and_r(v215, v229);
											v231 = any(&v230);
											if v231 {
												'b94: {
													v234 = and_r(v230, v154);
													v235 = any(&v234);
													if v235 {
														'b102: {
															v238 = cge_r(v216, v164);
															v239 = v238;
															v240 = bic_r(v234, v239);
															v241 = any(&v240);
															if v241 {
																v251 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v240, a0, v143, v216);
																v253 = bsl_r(v240, ceq_r(v251, R([vdupq_n_u32(0); 2])), v238);
																v256 = v253;
																break 'b102;
															} else {
																v256 = v238;
																break 'b102;
															}
														}
														v257 = bsl_r(v234, v256, v135);
														v244 = v257;
														break 'b94;
													} else {
														v244 = v135;
														break 'b94;
													}
												}
												'b113: {
													v245 = v244;
													v246 = and_r(v230, v245);
													v247 = bic_r(v230, v246);
													v248 = bic_r(v247, v217);
													v249 = any(&v248);
													if v249 {
														v259 = i7ab970ed91da3b3c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v248, a0, a1, v50, v94, v216);
														v261 = ceq_r(v259, R([vdupq_n_u32(0); 2]));
														v262 = and_r(v248, v261);
														v263 = orr_r(v246, v262);
														v264 = bic_r(v248, v263);
														v265 = bic_r(v264, v217);
														v266 = any(&v265);
														if v266 {
															'b129: {
																v275 = cne_r(v166, splat(4294967295u32 as u32));
																v276 = v275;
																v277 = and_r(v265, v276);
																v278 = any(&v277);
																if v278 {
																	v281 = lda_u64(v42, v277);
																	v282 = ie9bc8d0f8c6eaaf5(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, a0, v281, v96, v50, v166, v94, v216, v194);
																	v284 = bsl_r(v277, ceq_r(v282, R([vdupq_n_u32(0); 2])), v275);
																	v287 = v284;
																	break 'b129;
																} else {
																	v287 = v275;
																	break 'b129;
																}
															}
															v288 = v287;
															v289 = and_r(v265, v288);
															v290 = orr_r(v263, v289);
															v291 = bic_r(v265, v290);
															v292 = bic_r(v291, v217);
															v293 = any(&v292);
															if v293 {
																v295 = ia3d990f34a1b4a15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v292, a0, a1, v216, splat((1i64 as i32) as u32), a3, a4, v218);
																v296 = bsl_r(v292, v295, v218);
																if a2 {
																	v299 = bsl_r(v292, v295, v219);
																	v300 = orr_r(v217, v292);
																	(v269, v270, v271) = (v300, v296, v299);
																	break 'b113;
																} else {
																	(v269, v270, v271) = (v217, v296, v219);
																	break 'b113;
																}
															} else {
																(v269, v270, v271) = (v217, v218, v219);
																break 'b113;
															}
														} else {
															(v269, v270, v271) = (v217, v218, v219);
															break 'b113;
														}
													} else {
														(v269, v270, v271) = (v217, v218, v219);
														break 'b113;
													}
												}
												v272 = bic_r(v230, v269);
												v273 = any(&v272);
												if v273 {
													v303 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v272, v195);
													v304 = bsl_r(v272, v303, v216);
													(v215, v216, v217, v218, v219) = (v272, v304, v269, v270, v271);
													continue 'l62;
												} else {
													(v222, v223, v224) = (v269, v270, v271);
													break 'b77;
												}
											} else {
												(v222, v223, v224) = (v217, v218, v219);
												break 'b77;
											}
										} else {
											(v222, v223, v224) = (v217, v218, v219);
											break 'b77;
										}
									}
									v225 = bic_r(v150, v222);
									v226 = any(&v225);
									if v226 {
										'b105: {
											v308 = cne_r(v166, splat(4294967295u32 as u32));
											v309 = and_r(v225, v308);
											v310 = bic_r(v225, v308);
											v311 = any(&v309);
											if v311 {
												v314 = if431d43a0991c62f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v309, a0, a1, v166, a2, a3, a4, v223);
												v317 = v314;
												break 'b105;
											} else {
												v317 = splat(v14 as u32);
												break 'b105;
											}
										}
										v319 = bsl_r(v225, bsl_r(v310, v223, v317), v224);
										v320 = orr_r(v222, v225);
										(v104, v105, v106) = (v320, v319, v223);
										break 'b10;
									} else {
										(v104, v105, v106) = (v222, v224, v223);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v322 = lda_u64(v42, v107);
						v323 = add64(a0, splat64(208u64 as u64));
						v324 = if8fc57d5d928fb98(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v322, v323, v50);
						v326 = cne_r(v324, splat(4294967295u32 as u32));
						v327 = and_r(v107, v326);
						v328 = any(&v327);
						if v328 {
							v331 = fla((cx.fp as u64).wrapping_add(36864), 48);
							cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 48), l64(v323), &v327, 48);
							v333 = fla((cx.fp as u64).wrapping_add(36872), 48);
							v334 = ld_u64(((cx.fp as u64).wrapping_add(36872)) as *const u8, iota(0), 48);
							v339 = lda_u32(add64(v334, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v324)), R([vdupq_n_u32(0); 2]))), v327);
							v340 = i6e59dbec7861e889(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v327, v323, v324);
							v342 = cge_r(v339, v340);
							v343 = and_r(v327, v342);
							v344 = bsl_r(v343, splat(0u32 as u32), v105);
							v345 = orr_r(v104, v343);
							v346 = bic_r(v327, v345);
							v347 = any(&v346);
							if v347 {
								v356 = fla((cx.fp as u64).wrapping_add(42496), 48);
								cpy(at((cx.fp as u64).wrapping_add(42496), iota(0), 48), l64(v323), &v346, 48);
								v358 = ld_u64(((cx.fp as u64).wrapping_add(42496)) as *const u8, iota(0), 48);
								v359 = fla((cx.fp as u64).wrapping_add(42520), 48);
								v360 = ld_u32(((cx.fp as u64).wrapping_add(42520)) as *const u8, iota(0), 48);
								v365 = lda_u32(add64(v358, mul64(cat_w(add_r(v360, v324), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v346);
								v366 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v346, a0, v365);
								(v369, v370, v371, v372, v373) = (v346, v339, v345, v106, v344);
								'l28: loop {
									'b40: {
										v374 = any(&v369);
										if v374 {
											v384 = clt_r(v370, v340);
											v385 = and_r(v369, v384);
											v386 = any(&v385);
											if v386 {
												'b51: {
													v389 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v385, a0);
													v391 = ne64(v389, splat64(0u64 as u64));
													v392 = and_r(v385, v391);
													v393 = any(&v392);
													if v393 {
														{ let a = l64(add64(v389, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v392); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b51;
													} else {
														break 'b51;
													}
												}
												'b65: {
													v400 = i27c08e095c017ff4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v385, a0, a1, v366, v370);
													v402 = ceq_r(v400, R([vdupq_n_u32(0); 2]));
													v403 = and_r(v385, v402);
													v404 = bic_r(v385, v403);
													v405 = bic_r(v404, v371);
													v406 = any(&v405);
													if v406 {
														v409 = lda_u64(add64(v366, splat64(600u64 as u64)), v405);
														v415 = lda_u32(add64(v366, add64(v409, cat_w(mul_r(splat(4u32 as u32), v370), R([vdupq_n_u32(0); 2])))), v405);
														v416 = ia3d990f34a1b4a15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v405, a0, a1, v370, v415, a3, a4, v372);
														v417 = bsl_r(v405, v416, v372);
														if a2 {
															v426 = bsl_r(v405, v416, v373);
															v427 = orr_r(v371, v405);
															(v420, v421, v422) = (v427, v417, v426);
															break 'b65;
														} else {
															(v420, v421, v422) = (v371, v417, v373);
															break 'b65;
														}
													} else {
														(v420, v421, v422) = (v371, v372, v373);
														break 'b65;
													}
												}
												v423 = bic_r(v385, v420);
												v424 = any(&v423);
												if v424 {
													v431 = bsl_r(v423, add_r(v370, splat(1u32 as u32)), v370);
													(v369, v370, v371, v372, v373) = (v423, v431, v420, v421, v422);
													continue 'l28;
												} else {
													(v376, v377, v378) = (v420, v421, v422);
													break 'b40;
												}
											} else {
												(v376, v377, v378) = (v371, v372, v373);
												break 'b40;
											}
										} else {
											(v376, v377, v378) = (v371, v372, v373);
											break 'b40;
										}
									}
									v379 = bic_r(v346, v376);
									v380 = bsl_r(v379, v377, v378);
									v381 = orr_r(v376, v379);
									(v350, v351, v352) = (v381, v380, v377);
									break 'b25;
								}
							} else {
								(v350, v351, v352) = (v345, v344, v106);
								break 'b25;
							}
						} else {
							(v350, v351, v352) = (v104, v105, v106);
							break 'b25;
						}
					}
					v353 = bic_r(v107, v350);
					v354 = any(&v353);
					if v354 {
						v434 = fla((cx.fp as u64).wrapping_add(36864), 48);
						cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 48), l64(v323), &v353, 48);
						v436 = fla((cx.fp as u64).wrapping_add(36896), 48);
						v437 = ld_u32(((cx.fp as u64).wrapping_add(36896)) as *const u8, iota(0), 48);
						v438 = cle_r(v437, splat(1u32 as u32));
						v439 = v438;
						v440 = bic_r(v353, v439);
						v441 = fla((cx.fp as u64).wrapping_add(36900), 48);
						v442 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 48);
						v446 = ceq_r(orr_r(v438, ceq_r(v442, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v447 = and_r(v353, v446);
						v448 = bsl_r(v447, splat(0u32 as u32), v351);
						v449 = orr_r(v350, v447);
						v450 = bic_r(v353, v449);
						v451 = any(&v450);
						if v451 {
							'b48: {
								v454 = lda_u64(v42, v450);
								v455 = mul_r(splat(8u32 as u32), v50);
								v461 = lda_u32(add64(v454, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v450);
								v462 = lda_u64(v42, v450);
								v468 = lda_u32(add64(v462, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v450);
								v469 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0, v461);
								v470 = lda_u64(v44, v450);
								v472 = lda_u32(add64(v470, v63), v450);
								v476 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v472.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v477 = bic_r(v450, v476);
								v479 = bsl_r(v477, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v480 = ifa47d674f29c8980(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, a0);
								v481 = v479;
								v482 = i5d84bf4936e10531(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v323, v481, v480);
								v483 = sub_r(R([vdupq_n_u32(0); 2]), v481);
								v484 = i5d84bf4936e10531(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v450, v323, v483, v480);
								v486 = ceq_r(v468, splat(4294967295u32 as u32));
								v487 = and_r(v450, v486);
								v488 = any(&v487);
								if v488 {
									v491 = ceq_r(v461, splat(4294967295u32 as u32));
									v494 = orr_r(v491, ceq_r(v484, R([vdupq_n_u32(0); 2])));
									v495 = and_r(v487, v494);
									v496 = bsl_r(v495, splat(0u32 as u32), v448);
									v497 = orr_r(v449, v495);
									v498 = bic_r(v487, v497);
									v499 = any(&v498);
									if v499 {
										'b59: {
											v508 = fla((cx.fp as u64).wrapping_add(12544), 368);
											v509 = fla((cx.fp as u64).wrapping_add(24320), 368);
											v510 = (l64(a0)[first(&v498) & 7] as u64);
											v512 = eq64(a0, splat64(v510 as u64));
											v513 = bic_r(v498, v512);
											v514 = any(&v513);
											if v514 {
												i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, a0, v461);
												v518 = fla((cx.fp as u64).wrapping_add(54784), 368);
												cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(54784), &v498, 368);
												break 'b59;
											} else {
												ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, v510, v461);
												v522 = fla((cx.fp as u64).wrapping_add(54784), 368);
												cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(54784), &v498, 368);
												break 'b59;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v498, 368);
										v526 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v498, v508);
										(v528, v529, v530, v531, v532) = (v498, v526, v497, v352, v496);
										'l66: loop {
											'b80: {
												v533 = any(&v528);
												if v533 {
													v543 = cne_r(v529, splat(4294967295u32 as u32));
													v544 = and_r(v528, v543);
													v545 = any(&v544);
													if v545 {
														'b97: {
															v548 = i7ab970ed91da3b3c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v544, a0, a1, v50, v461, v529);
															v549 = ceq_r(v548, R([vdupq_n_u32(0); 2]));
															v550 = v549;
															v551 = bic_r(v544, v550);
															v552 = any(&v551);
															if v552 {
																v555 = ie01e7c7ef9197ca1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v551, a0, a1, v50, v529, (-1i64 as i32));
																v557 = bsl_r(v551, ceq_r(v555, R([vdupq_n_u32(0); 2])), v549);
																v560 = v557;
																break 'b97;
															} else {
																v560 = v549;
																break 'b97;
															}
														}
														'b116: {
															v561 = v560;
															v562 = and_r(v544, v561);
															v563 = bic_r(v544, v562);
															v564 = bic_r(v563, v530);
															v565 = any(&v564);
															if v565 {
																v567 = ia3d990f34a1b4a15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v564, a0, a1, v529, v483, a3, a4, v531);
																v568 = bsl_r(v564, v567, v531);
																if a2 {
																	v577 = bsl_r(v564, v567, v532);
																	v578 = orr_r(v530, v564);
																	(v571, v572, v573) = (v578, v568, v577);
																	break 'b116;
																} else {
																	(v571, v572, v573) = (v530, v568, v532);
																	break 'b116;
																}
															} else {
																(v571, v572, v573) = (v530, v531, v532);
																break 'b116;
															}
														}
														v574 = bic_r(v544, v571);
														v575 = any(&v574);
														if v575 {
															v581 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v574, v508);
															v582 = bsl_r(v574, v581, v529);
															(v528, v529, v530, v531, v532) = (v574, v582, v571, v572, v573);
															continue 'l66;
														} else {
															(v535, v536, v537) = (v571, v572, v573);
															break 'b80;
														}
													} else {
														(v535, v536, v537) = (v530, v531, v532);
														break 'b80;
													}
												} else {
													(v535, v536, v537) = (v530, v531, v532);
													break 'b80;
												}
											}
											v538 = bic_r(v498, v535);
											v539 = bsl_r(v538, v536, v537);
											v540 = orr_r(v535, v538);
											(v502, v503, v504) = (v540, v536, v539);
											break 'b48;
										}
									} else {
										(v502, v503, v504) = (v497, v352, v496);
										break 'b48;
									}
								} else {
									(v502, v503, v504) = (v449, v352, v448);
									break 'b48;
								}
							}
							v505 = bic_r(v450, v502);
							v506 = any(&v505);
							if v506 {
								'b67: {
									v585 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v505, a0);
									v586 = v482;
									v587 = and_r(v505, v586);
									v588 = bic_r(v505, v586);
									v589 = any(&v587);
									if v589 {
										v592 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v587, a0, v468);
										v595 = v592;
										break 'b67;
									} else {
										v595 = splat(v14 as u32);
										break 'b67;
									}
								}
								v596 = bsl_r(v588, v469, v595);
								(v598, v599, v600, v601, v602) = (v505, v469, v502, v503, v504);
								'l74: loop {
									'b91: {
										v603 = any(&v598);
										if v603 {
											v612 = clt_r(v599, v596);
											v613 = and_r(v598, v612);
											v614 = any(&v613);
											if v614 {
												'b108: {
													v618 = ne64(v585, splat64(0u64 as u64));
													v619 = and_r(v613, v618);
													v620 = any(&v619);
													if v620 {
														{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v619); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b108;
													} else {
														break 'b108;
													}
												}
												'b126: {
													v627 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v613, a0, v468, v599);
													v628 = ceq_r(v627, R([vdupq_n_u32(0); 2]));
													v629 = v628;
													v630 = bic_r(v613, v629);
													v631 = any(&v630);
													if v631 {
														v633 = i7ab970ed91da3b3c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v630, a0, a1, v50, v468, v599);
														v635 = bsl_r(v630, ceq_r(v633, R([vdupq_n_u32(0); 2])), v628);
														v638 = v635;
														break 'b126;
													} else {
														v638 = v628;
														break 'b126;
													}
												}
												'b137: {
													v639 = v638;
													v640 = bic_r(v613, v639);
													v641 = any(&v640);
													if v641 {
														v643 = ie01e7c7ef9197ca1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v640, a0, a1, v50, v599, (1i64 as i32));
														v645 = bsl_r(v640, ceq_r(v643, R([vdupq_n_u32(0); 2])), v638);
														v648 = v645;
														break 'b137;
													} else {
														v648 = v638;
														break 'b137;
													}
												}
												'b151: {
													v649 = v648;
													v650 = and_r(v613, v649);
													v651 = bic_r(v613, v650);
													v652 = bic_r(v651, v600);
													v653 = any(&v652);
													if v653 {
														v655 = ia3d990f34a1b4a15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v652, a0, a1, v599, v481, a3, a4, v601);
														v656 = bsl_r(v652, v655, v601);
														if a2 {
															v665 = bsl_r(v652, v655, v602);
															v666 = orr_r(v600, v652);
															(v659, v660, v661) = (v666, v656, v665);
															break 'b151;
														} else {
															(v659, v660, v661) = (v600, v656, v602);
															break 'b151;
														}
													} else {
														(v659, v660, v661) = (v600, v601, v602);
														break 'b151;
													}
												}
												v662 = bic_r(v613, v659);
												v663 = any(&v662);
												if v663 {
													v670 = bsl_r(v662, add_r(v599, splat(1u32 as u32)), v599);
													(v598, v599, v600, v601, v602) = (v662, v670, v659, v660, v661);
													continue 'l74;
												} else {
													(v605, v606, v607) = (v659, v660, v661);
													break 'b91;
												}
											} else {
												(v605, v606, v607) = (v600, v601, v602);
												break 'b91;
											}
										} else {
											(v605, v606, v607) = (v600, v601, v602);
											break 'b91;
										}
									}
									v608 = bic_r(v505, v605);
									v609 = any(&v608);
									if v609 {
										v673 = ceq_r(v461, splat(4294967295u32 as u32));
										v676 = orr_r(v673, ceq_r(v484, R([vdupq_n_u32(0); 2])));
										v677 = and_r(v608, v676);
										v678 = bsl_r(v677, v606, v607);
										v679 = orr_r(v605, v677);
										v680 = bic_r(v608, v679);
										v681 = any(&v680);
										if v681 {
											(v686, v687) = (v680, v468);
											'l119: loop {
												'b134: {
													v688 = any(&v686);
													if v688 {
														v695 = cne_r(v687, splat(4294967295u32 as u32));
														v698 = and_r(v695, cne_r(v687, v461));
														v699 = and_r(v686, v698);
														v700 = any(&v699);
														if v700 {
															'b146: {
																v703 = fla((cx.fp as u64).wrapping_add(13056), 80);
																v704 = (l64(a0)[first(&v699) & 7] as u64);
																v706 = eq64(a0, splat64(v704 as u64));
																v707 = bic_r(v699, v706);
																v708 = any(&v707);
																if v708 {
																	i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v699, a0, v687);
																	v712 = fla((cx.fp as u64).wrapping_add(45568), 80);
																	cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(45568), &v699, 80);
																	break 'b146;
																} else {
																	ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v699, v704, v687);
																	v716 = fla((cx.fp as u64).wrapping_add(45568), 80);
																	cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(45568), &v699, 80);
																	break 'b146;
																}
															}
															v720 = ld_u32(((cx.fp as u64).wrapping_add(13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v721 = bsl_r(v699, v720, v687);
															v722 = bic_r(v699, v679);
															(v686, v687) = (v722, v721);
															continue 'l119;
														} else {
															break 'b134;
														}
													} else {
														break 'b134;
													}
												}
												'b148: {
													v691 = ceq_r(v687, v461);
													v692 = and_r(v680, v691);
													v693 = any(&v692);
													if v693 {
														v724 = bsl_r(v692, v468, v687);
														(v733, v734, v735, v736, v737) = (v692, v724, v679, v606, v678);
														'l147: loop {
															'b160: {
																v738 = any(&v733);
																if v738 {
																	v745 = cne_r(v734, v461);
																	v746 = and_r(v733, v745);
																	v747 = any(&v746);
																	if v747 {
																		'b166: {
																			v750 = fla((cx.fp as u64).wrapping_add(13056), 80);
																			v751 = fla((cx.fp as u64).wrapping_add(15616), 80);
																			v752 = (l64(a0)[first(&v746) & 7] as u64);
																			v754 = eq64(a0, splat64(v752 as u64));
																			v755 = bic_r(v746, v754);
																			v756 = any(&v755);
																			if v756 {
																				i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, a0, v734);
																				v760 = fla((cx.fp as u64).wrapping_add(45568), 80);
																				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(45568), &v746, 80);
																				break 'b166;
																			} else {
																				ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, v752, v734);
																				v764 = fla((cx.fp as u64).wrapping_add(45568), 80);
																				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(45568), &v746, 80);
																				break 'b166;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13056), (cx.fp as u64).wrapping_add(15616), &v746, 80);
																		v768 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v746, v750);
																		(v770, v771, v772, v773, v774) = (v746, splat(0u32 as u32), v735, v736, v737);
																		'l170: loop {
																			'b178: {
																				v775 = any(&v770);
																				if v775 {
																					v786 = clt_r(v771, v768);
																					v787 = and_r(v770, v786);
																					v788 = any(&v787);
																					if v788 {
																						'b184: {
																							v792 = ne64(v585, splat64(0u64 as u64));
																							v793 = and_r(v787, v792);
																							v794 = any(&v793);
																							if v794 {
																								{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v793); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																								break 'b184;
																							} else {
																								break 'b184;
																							}
																						}
																						'b190: {
																							v801 = id64e04f2e31d6926(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v787, a0, v750, v771);
																							v802 = ceq_r(v801, splat(4294967295u32 as u32));
																							v804 = orr_r(v802, cge_r(v801, v469));
																							v805 = v804;
																							v806 = bic_r(v787, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = fla((cx.fp as u64).wrapping_add(13108), 80);
																								v810 = ld_u32(((cx.fp as u64).wrapping_add(13108)) as *const u8, iota(0), 80);
																								v811 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v806, a0, v810, v801);
																								v813 = bsl_r(v806, ceq_r(v811, R([vdupq_n_u32(0); 2])), v804);
																								v816 = v813;
																								break 'b190;
																							} else {
																								v816 = v804;
																								break 'b190;
																							}
																						}
																						'b196: {
																							v817 = v816;
																							v818 = bic_r(v787, v817);
																							v819 = any(&v818);
																							if v819 {
																								v821 = i7ab970ed91da3b3c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v50, v461, v801);
																								v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 2])), v816);
																								v826 = v823;
																								break 'b196;
																							} else {
																								v826 = v816;
																								break 'b196;
																							}
																						}
																						'b204: {
																							v827 = v826;
																							v828 = bic_r(v787, v827);
																							v829 = any(&v828);
																							if v829 {
																								v831 = ie01e7c7ef9197ca1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v50, v801, (-1i64 as i32));
																								v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 2])), v826);
																								v836 = v833;
																								break 'b204;
																							} else {
																								v836 = v826;
																								break 'b204;
																							}
																						}
																						'b211: {
																							v837 = v836;
																							v838 = and_r(v787, v837);
																							v839 = bic_r(v787, v838);
																							v840 = bic_r(v839, v772);
																							v841 = any(&v840);
																							if v841 {
																								v843 = ia3d990f34a1b4a15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, a0, a1, v801, v483, a3, a4, v773);
																								v844 = bsl_r(v840, v843, v773);
																								if a2 {
																									v853 = bsl_r(v840, v843, v774);
																									v854 = orr_r(v772, v840);
																									(v847, v848, v849) = (v854, v844, v853);
																									break 'b211;
																								} else {
																									(v847, v848, v849) = (v772, v844, v774);
																									break 'b211;
																								}
																							} else {
																								(v847, v848, v849) = (v772, v773, v774);
																								break 'b211;
																							}
																						}
																						v850 = bic_r(v787, v847);
																						v851 = any(&v850);
																						if v851 {
																							v858 = bsl_r(v850, add_r(v771, splat(1u32 as u32)), v771);
																							(v770, v771, v772, v773, v774) = (v850, v858, v847, v848, v849);
																							continue 'l170;
																						} else {
																							(v777, v778, v779) = (v847, v848, v849);
																							break 'b178;
																						}
																					} else {
																						(v777, v778, v779) = (v772, v773, v774);
																						break 'b178;
																					}
																				} else {
																					(v777, v778, v779) = (v772, v773, v774);
																					break 'b178;
																				}
																			}
																			v780 = bic_r(v746, v777);
																			v781 = fla((cx.fp as u64).wrapping_add(13108), 80);
																			v782 = ld_u32(((cx.fp as u64).wrapping_add(13108)) as *const u8, iota(0), 80);
																			v783 = bsl_r(v780, v782, v734);
																			(v733, v734, v735, v736, v737) = (v780, v783, v777, v778, v779);
																			continue 'l147;
																		}
																	} else {
																		break 'b160;
																	}
																} else {
																	break 'b160;
																}
															}
															v740 = bic_r(v692, v735);
															v741 = bsl_r(v740, v736, v737);
															v742 = orr_r(v735, v740);
															(v727, v728, v729) = (v742, v736, v741);
															break 'b148;
														}
													} else {
														(v727, v728, v729) = (v679, v606, v678);
														break 'b148;
													}
												}
												v730 = bic_r(v680, v727);
												v731 = any(&v730);
												if v731 {
													(v863, v864, v865, v866, v867) = (v730, splat(0u32 as u32), v727, v728, v729);
													'l161: loop {
														'b169: {
															v868 = any(&v863);
															if v868 {
																v877 = clt_r(v864, v469);
																v878 = and_r(v863, v877);
																v879 = any(&v878);
																if v879 {
																	'b175: {
																		v883 = ne64(v585, splat64(0u64 as u64));
																		v884 = and_r(v878, v883);
																		v885 = any(&v884);
																		if v885 {
																			{ let a = l64(add64(v585, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v884); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b175;
																		} else {
																			break 'b175;
																		}
																	}
																	'b183: {
																		v892 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v878, a0, v461, v864);
																		v893 = ceq_r(v892, R([vdupq_n_u32(0); 2]));
																		v894 = v893;
																		v895 = bic_r(v878, v894);
																		v896 = any(&v895);
																		if v896 {
																			v898 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v895, a0, v468, v864);
																			v899 = bsl_r(v895, v898, v893);
																			v902 = v899;
																			break 'b183;
																		} else {
																			v902 = v893;
																			break 'b183;
																		}
																	}
																	'b189: {
																		v903 = v902;
																		v904 = bic_r(v878, v903);
																		v905 = any(&v904);
																		if v905 {
																			v907 = i7ab970ed91da3b3c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v904, a0, a1, v50, v461, v864);
																			v909 = bsl_r(v904, ceq_r(v907, R([vdupq_n_u32(0); 2])), v902);
																			v912 = v909;
																			break 'b189;
																		} else {
																			v912 = v902;
																			break 'b189;
																		}
																	}
																	'b195: {
																		v913 = v912;
																		v914 = bic_r(v878, v913);
																		v915 = any(&v914);
																		if v915 {
																			v917 = ie01e7c7ef9197ca1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v914, a0, a1, v50, v864, (-1i64 as i32));
																			v919 = bsl_r(v914, ceq_r(v917, R([vdupq_n_u32(0); 2])), v912);
																			v922 = v919;
																			break 'b195;
																		} else {
																			v922 = v912;
																			break 'b195;
																		}
																	}
																	'b203: {
																		v923 = v922;
																		v924 = and_r(v878, v923);
																		v925 = bic_r(v878, v924);
																		v926 = bic_r(v925, v865);
																		v927 = any(&v926);
																		if v927 {
																			v929 = ia3d990f34a1b4a15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v926, a0, a1, v864, v483, a3, a4, v866);
																			v930 = bsl_r(v926, v929, v866);
																			if a2 {
																				v939 = bsl_r(v926, v929, v867);
																				v940 = orr_r(v865, v926);
																				(v933, v934, v935) = (v940, v930, v939);
																				break 'b203;
																			} else {
																				(v933, v934, v935) = (v865, v930, v867);
																				break 'b203;
																			}
																		} else {
																			(v933, v934, v935) = (v865, v866, v867);
																			break 'b203;
																		}
																	}
																	v936 = bic_r(v878, v933);
																	v937 = any(&v936);
																	if v937 {
																		v944 = bsl_r(v936, add_r(v864, splat(1u32 as u32)), v864);
																		(v863, v864, v865, v866, v867) = (v936, v944, v933, v934, v935);
																		continue 'l161;
																	} else {
																		(v870, v871, v872) = (v933, v934, v935);
																		break 'b169;
																	}
																} else {
																	(v870, v871, v872) = (v865, v866, v867);
																	break 'b169;
																}
															} else {
																(v870, v871, v872) = (v865, v866, v867);
																break 'b169;
															}
														}
														v873 = bic_r(v730, v870);
														v874 = bsl_r(v873, v871, v872);
														v59 = v874;
														break 'b5;
													}
												} else {
													v59 = v729;
													break 'b5;
												}
											}
										} else {
											v59 = v678;
											break 'b5;
										}
									} else {
										v59 = v607;
										break 'b5;
									}
								}
							} else {
								v59 = v504;
								break 'b5;
							}
						} else {
							v59 = v448;
							break 'b5;
						}
					} else {
						v59 = v351;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = i9f290faf0eba5648(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `perm_span`, called.
pub(super) unsafe fn iea66201b4a70aec3(cx: Cx, k: R<2>, a0: u64, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i3c4f8265be5a379c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `k0_pass_stmts_items_inner`, called.
pub(super) unsafe fn iea7fad5451689677(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i479feec092b333db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sort_items`, called.
pub(super) unsafe fn ieaadd553797743c2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	let mut v46: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	'b3: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v18 = i8b9be9f1b01ad867(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		v20 = ceq_r(v18, R([vdupq_n_u32(0); 2]));
		v21 = and_r(v8, v20);
		v22 = any(&v21);
		if v22 {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			(v28, v29) = (v21, 0u32);
			break 'b3;
		} else {
			(v28, v29) = (v12, v15);
			break 'b3;
		}
	}
	'b6: {
		v30 = bic_r(v8, v28);
		v31 = any(&v30);
		if v31 {
			v33 = lda_u64(a1, v30);
			sta_u32(add64(v33, splat64(8u64 as u64)), v30, splat(0u32 as u32));
			v36 = lda_u64(a1, v30);
			sta_u32(add64(v36, splat64(12u64 as u64)), v30, splat(64u32 as u32));
			sta_u32(add64(v36, splat64(16u64 as u64)), v30, splat(0u32 as u32));
			v41 = lda_u64(a1, v30);
			sta_u32(add64(v41, splat64(24u64 as u64)), v30, splat(64u32 as u32));
			sta_u32(add64(v41, splat64(28u64 as u64)), v30, splat(0u32 as u32));
			v46 = lda_u64(a1, v30);
			sta_u32(add64(v46, splat64(32u64 as u64)), v30, splat(64u32 as u32));
			sta_u32(add64(v46, splat64(36u64 as u64)), v30, splat(0u32 as u32));
			v52 = lda_u32(add64(a0, splat64(212u64 as u64)), v30);
			v53 = bsl_r(v30, v52, splat(v29 as u32));
			v56 = v53;
			break 'b6;
		} else {
			v56 = splat(v29 as u32);
			break 'b6;
		}
	}
	return v56;
}

/// `fx_rounds_own`, called.
pub(super) unsafe fn ieadd1a37dcd540f4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = i9b8910276b3dc34b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v16, splat(if ((v12 != 0u32)) { u32::MAX } else { 0 }));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = add_r(splat(v14.wrapping_mul(8u32) as u32), v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(add_r(splat(v26 as u32), mul_r(splat(128u32 as u32), v24)), splat(8u32 as u32));
			v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v29), 1);
			v34 = bsl_r(v20, cne_r(v32, splat(0u32 as u32)), v18);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v18;
			break 'b3;
		}
	}
	v38 = v37;
	v39 = bic_r(v1, v38);
	return bsl_r(v39, splat(4294967295u32 as u32), v15);
}

/// `clif_f16_start`, called.
pub(super) unsafe fn ieb02bd6eb773d1ac(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i2dd9bbd4aedee6c6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i03c719ff9d8ba8cc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `order_seal_inner`, called.
pub(super) unsafe fn ieb04d14b30467fb1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v108 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i3d72772757c8c659(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v95, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = v115.wrapping_add(352u64);
			v117 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			(((v116 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v118, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v95)] as u64));
			v122 = fla((cx.fp as u64).wrapping_add(20084), 144);
			v123 = ld_u32(((cx.fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
			v124 = (((cx.fp as u64).wrapping_add(20084).wrapping_add(first(&v95) as u64 * 144)) as *const u32).read_unaligned();
			i4e71891ebb460fff(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v115, v124);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_doc`, called.
pub(super) unsafe fn ieb32a0d349008fac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a3);
	v17 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32))));
	v20 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v20)));
	v25 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32))));
	v28 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v25), 1);
	v31 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32))));
	v34 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v31), 1);
	v36 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v34)));
	v39 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32))));
	v42 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v39), 1);
	v45 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32))));
	v48 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v45), 1);
	v51 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32))));
	v54 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v51), 1);
	v56 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<2, 4>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words2(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words2(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i87dee815de6aeb53(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `text_utf8`, called.
pub(super) unsafe fn iebc01e41d9d9f186(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wv_known_mask`, called.
pub(super) unsafe fn iebc7af6948950cc6(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	v0 = k;
	(v10, v11, v12) = (v0, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v17 = add_r(a1, splat(8u32 as u32));
				v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v10, v17), 1);
				v22 = clt_r(v11, v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v30 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v11))));
					v33 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v23, v30), 1);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v11.0[r], vdupq_n_u32(31))))))), v12);
					if v24 {
						v47 = bsl_r(v23, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v23, v47, v43);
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

/// `wv_xbound`, called.
pub(super) unsafe fn iec36bf5f74e8ff66(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v74: bool;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v168: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v266: u64;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v274: R<4>;
	let mut v278: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v331: R<4>;
	let mut v332: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v340: R<4>;
	let mut v344: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v357: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v359: R<2>;
	let mut v377: R<4>;
	let mut v381: R<4>;
	let mut v385: R<2>;
	let mut v387: R<2>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v24 = (l64(a0)[first(&v1) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = add64(a0, splat64(184u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = add64(a0, splat64(176u64 as u64));
			v33 = lda_u64(v32, v1);
			v37 = lda_u32(add64(v33, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v38 = i1cd38c58c7b913f5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v31, v37);
			v39 = lda_u64(v32, v1);
			v41 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
			v43 = lda_u32(add64(v39, v41), v1);
			v45 = and_r(R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v47 = ceq_r(v38, splat(4294967295u32 as u32));
			v48 = and_r(v1, v47);
			v49 = bic_r(v1, v48);
			v50 = any(&v49);
			if v50 {
				'b10: {
					v57 = ceq_r(v45, splat(2u32 as u32));
					v58 = and_r(v49, v57);
					v59 = bic_r(v49, v57);
					v60 = any(&v58);
					if v60 {
						'b11: {
							v63 = lda_u64(v30, v58);
							v64 = add64(a0, splat64(208u64 as u64));
							v65 = if8fc57d5d928fb98(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v58, v63, v64, v38);
							v67 = cne_r(v65, splat(4294967295u32 as u32));
							v68 = and_r(v58, v67);
							v69 = any(&v68);
							if v69 {
								v76 = fla((cx.fp as u64).wrapping_add(35840), 48);
								cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 48), l64(v64), &v68, 48);
								v78 = fla((cx.fp as u64).wrapping_add(35848), 48);
								v79 = ld_u64(((cx.fp as u64).wrapping_add(35848)) as *const u8, iota(0), 48);
								v84 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v65)), R([vdupq_n_u32(0); 2]))), v68);
								v85 = i6e59dbec7861e889(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v68, v64, v65);
								v87 = clt_r(v84, v85);
								v88 = bic_r(v68, v87);
								v91 = bsl_r(v68, bsl_r(v88, splat(0u32 as u32), sub_r(v85, v84)), splat(0u32 as u32));
								v92 = orr_r(v48, v68);
								(v95, v96) = (v92, v91);
								break 'b11;
							} else {
								(v95, v96) = (v48, splat(0u32 as u32));
								break 'b11;
							}
						}
						v97 = bic_r(v58, v95);
						v98 = any(&v97);
						if v98 {
							v100 = fla((cx.fp as u64).wrapping_add(35840), 48);
							cpy(at((cx.fp as u64).wrapping_add(35840), iota(0), 48), l64(v64), &v97, 48);
							v102 = fla((cx.fp as u64).wrapping_add(35872), 48);
							v103 = ld_u32(((cx.fp as u64).wrapping_add(35872)) as *const u8, iota(0), 48);
							v104 = cle_r(v103, splat(1u32 as u32));
							v105 = v104;
							v106 = bic_r(v97, v105);
							v107 = fla((cx.fp as u64).wrapping_add(35876), 48);
							v108 = ld_u32(((cx.fp as u64).wrapping_add(35876)) as *const u8, iota(0), 48);
							v112 = ceq_r(orr_r(v104, ceq_r(v108, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
							v113 = and_r(v97, v112);
							v114 = bsl_r(v113, splat(0u32 as u32), v96);
							v115 = orr_r(v95, v113);
							(v72, v73) = (v114, v115);
							break 'b10;
						} else {
							(v72, v73) = (v96, v95);
							break 'b10;
						}
					} else {
						(v72, v73) = (splat(0u32 as u32), v48);
						break 'b10;
					}
				}
				'b18: {
					v74 = any(&v59);
					if v74 {
						'b19: {
							v118 = add64(a0, splat64(192u64 as u64));
							v119 = lda_u64(v118, v59);
							v120 = lda_u64(v118, v59);
							v122 = lda_u32(add64(a0, splat64(200u64 as u64)), v59);
							v124 = lda_u32(add64(v120, splat64(324u64 as u64)), v59);
							v131 = lda_u32(add64(v119, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v124, v122), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v59);
							v133 = i16398f17bf726739(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, a0, v38, v45, v131);
							v134 = lda_u64(v30, v59);
							v136 = i3d8ceed777f0ecdd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v59, v134, add64(a0, splat64(208u64 as u64)), v38);
							v138 = cne_r(v136, splat(4294967295u32 as u32));
							v139 = and_r(v59, v138);
							v140 = bic_r(v59, v138);
							v141 = any(&v139);
							if v141 {
								v149 = i0802154052cb9ca8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v139, a0, a1, v136);
								v152 = v149;
								break 'b19;
							} else {
								v152 = splat(v12 as u32);
								break 'b19;
							}
						}
						v153 = bsl_r(v140, splat(0u32 as u32), v152);
						v155 = ceq_r(v133, splat(4294967295u32 as u32));
						v156 = and_r(v59, v155);
						v157 = bsl_r(v156, v153, v72);
						v158 = orr_r(v73, v156);
						v159 = bic_r(v59, v158);
						v160 = any(&v159);
						if v160 {
							'b31: {
								v162 = ceq_r(v45, splat(4u32 as u32));
								v163 = v162;
								v164 = and_r(v159, v163);
								v165 = any(&v164);
								if v165 {
									v168 = lda_u64(v30, v164);
									v175 = lda_u32(add64(v168, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v164);
									v177 = bsl_r(v164, ceq_r(v175, splat(4294967295u32 as u32)), v162);
									v180 = v177;
									break 'b31;
								} else {
									v180 = v162;
									break 'b31;
								}
							}
							v181 = v180;
							v182 = and_r(v159, v181);
							v183 = bsl_r(v182, splat(0u32 as u32), v157);
							v184 = orr_r(v158, v182);
							v185 = bic_r(v159, v184);
							v186 = any(&v185);
							if v186 {
								'b44: {
									v188 = fla((cx.fp as u64).wrapping_add(10496), 368);
									v189 = fla((cx.fp as u64).wrapping_add(22272), 368);
									v190 = (l64(a0)[first(&v185) & 7] as u64);
									v192 = eq64(a0, splat64(v190 as u64));
									v193 = bic_r(v185, v192);
									v194 = any(&v193);
									if v194 {
										i69ff50df548f54d8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, a1, v38, v133);
										v198 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									} else {
										idbe17bd5b7f16c6c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v190, a1, v38, v133);
										v202 = fla((cx.fp as u64).wrapping_add(70656), 368);
										cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(70656), &v185, 368);
										break 'b44;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(22272), &v185, 368);
								i1fa098e7f1d0d9d5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, a0, v188, v38, v136);
								v207 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v185, v188);
								v209 = bsl_r(v185, add_r(v207, v153), v183);
								v210 = orr_r(v184, v185);
								(v144, v145) = (v210, v209);
								break 'b18;
							} else {
								(v144, v145) = (v184, v183);
								break 'b18;
							}
						} else {
							(v144, v145) = (v158, v157);
							break 'b18;
						}
					} else {
						(v144, v145) = (v73, v72);
						break 'b18;
					}
				}
				v146 = bic_r(v49, v144);
				v147 = any(&v146);
				if v147 {
					'b30: {
						v212 = lda_u64(v30, v146);
						v213 = mul_r(splat(8u32 as u32), v38);
						v219 = lda_u32(add64(v212, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v146);
						v220 = lda_u64(v30, v146);
						v226 = lda_u32(add64(v220, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v213, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v146);
						v227 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0, v219);
						v228 = lda_u64(v32, v146);
						v230 = lda_u32(add64(v228, v41), v146);
						v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v235 = bic_r(v146, v234);
						v236 = bsl_r(v235, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
						v237 = ifa47d674f29c8980(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, a0);
						v238 = add64(a0, splat64(208u64 as u64));
						v239 = i5d84bf4936e10531(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, v236, v237);
						v241 = i5d84bf4936e10531(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v146, v238, sub_r(R([vdupq_n_u32(0); 2]), v236), v237);
						v243 = ceq_r(v226, splat(4294967295u32 as u32));
						v244 = and_r(v146, v243);
						v245 = any(&v244);
						if v245 {
							v248 = ceq_r(v219, splat(4294967295u32 as u32));
							v251 = orr_r(v248, ceq_r(v241, R([vdupq_n_u32(0); 2])));
							v252 = and_r(v244, v251);
							v253 = bsl_r(v252, splat(0u32 as u32), v145);
							v254 = orr_r(v144, v252);
							v255 = bic_r(v244, v254);
							v256 = any(&v255);
							if v256 {
								'b38: {
									v264 = fla((cx.fp as u64).wrapping_add(11520), 368);
									v265 = fla((cx.fp as u64).wrapping_add(23296), 368);
									v266 = (l64(a0)[first(&v255) & 7] as u64);
									v268 = eq64(a0, splat64(v266 as u64));
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v219);
										v274 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									} else {
										ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v266, v219);
										v278 = fla((cx.fp as u64).wrapping_add(53760), 368);
										cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(53760), &v255, 368);
										break 'b38;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(23296), &v255, 368);
								v282 = i53da41001cc52009(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, v264);
								v283 = bsl_r(v255, v282, v253);
								v284 = orr_r(v254, v255);
								(v259, v260) = (v284, v283);
								break 'b30;
							} else {
								(v259, v260) = (v254, v253);
								break 'b30;
							}
						} else {
							(v259, v260) = (v144, v145);
							break 'b30;
						}
					}
					v261 = bic_r(v146, v259);
					v262 = any(&v261);
					if v262 {
						'b43: {
							v286 = v239;
							v287 = and_r(v261, v286);
							v288 = bic_r(v261, v286);
							v289 = any(&v287);
							if v289 {
								v292 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v287, a0, v226);
								v293 = sub_r(v292, v227);
								v296 = v293;
								break 'b43;
							} else {
								v296 = splat(v12 as u32);
								break 'b43;
							}
						}
						v297 = bsl_r(v288, splat(0u32 as u32), v296);
						v298 = ceq_r(v219, splat(4294967295u32 as u32));
						v301 = orr_r(v298, ceq_r(v241, R([vdupq_n_u32(0); 2])));
						v302 = and_r(v261, v301);
						v303 = bsl_r(v302, v297, v260);
						v304 = orr_r(v259, v302);
						v305 = bic_r(v261, v304);
						v306 = any(&v305);
						if v306 {
							(v310, v311) = (v305, v226);
							'l47: loop {
								'b52: {
									v312 = any(&v310);
									if v312 {
										v323 = cne_r(v311, splat(4294967295u32 as u32));
										v326 = and_r(v323, cne_r(v311, v219));
										v327 = and_r(v310, v326);
										v328 = any(&v327);
										if v328 {
											'b57: {
												v331 = fla((cx.fp as u64).wrapping_add(12032), 80);
												v332 = (l64(a0)[first(&v327) & 7] as u64);
												v334 = eq64(a0, splat64(v332 as u64));
												v335 = bic_r(v327, v334);
												v336 = any(&v335);
												if v336 {
													i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, a0, v311);
													v340 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												} else {
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v327, v332, v311);
													v344 = fla((cx.fp as u64).wrapping_add(44544), 80);
													cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44544), &v327, 80);
													break 'b57;
												}
											}
											v348 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
											v349 = bsl_r(v327, v348, v311);
											v350 = bic_r(v327, v304);
											(v310, v311) = (v350, v349);
											continue 'l47;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								}
								v315 = cne_r(v311, v219);
								v316 = and_r(v305, v315);
								v318 = bsl_r(v316, add_r(v297, v227), v303);
								v319 = orr_r(v304, v316);
								v320 = bic_r(v305, v319);
								v321 = any(&v320);
								if v321 {
									(v354, v355, v356) = (v320, v226, v297);
									'l58: loop {
										'b63: {
											v357 = any(&v354);
											if v357 {
												v362 = cne_r(v355, v219);
												v363 = and_r(v354, v362);
												v364 = any(&v363);
												if v364 {
													'b66: {
														v367 = fla((cx.fp as u64).wrapping_add(12032), 80);
														v368 = fla((cx.fp as u64).wrapping_add(14592), 80);
														v369 = (l64(a0)[first(&v363) & 7] as u64);
														v371 = eq64(a0, splat64(v369 as u64));
														v372 = bic_r(v363, v371);
														v373 = any(&v372);
														if v373 {
															i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, a0, v355);
															v377 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														} else {
															ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v369, v355);
															v381 = fla((cx.fp as u64).wrapping_add(44544), 80);
															cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44544), &v363, 80);
															break 'b66;
														}
													}
													cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v363, 80);
													v385 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v363, v367);
													v387 = bsl_r(v363, add_r(v356, v385), v356);
													v388 = fla((cx.fp as u64).wrapping_add(12084), 80);
													v389 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
													v390 = bsl_r(v363, v389, v355);
													v391 = bic_r(v363, v319);
													(v354, v355, v356) = (v391, v390, v387);
													continue 'l58;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										v359 = bsl_r(v320, v356, v318);
										v54 = v359;
										break 'b5;
									}
								} else {
									v54 = v318;
									break 'b5;
								}
							}
						} else {
							v54 = v303;
							break 'b5;
						}
					} else {
						v54 = v260;
						break 'b5;
					}
				} else {
					v54 = v145;
					break 'b5;
				}
			} else {
				v54 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v52 = ic0f7b65114352136(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe fn iecbcddca0ff7b630(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = if8131b52555c6f5e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_retract_write`'s chunk of every lane.
pub(super) unsafe fn iecbd3f43ee4934a4(cx: Cx) {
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
	i739b91db26debfaf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

