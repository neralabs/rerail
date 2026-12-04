//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i896a4f2e462ad63a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v17: R<1>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v36: bool;
	let mut v37: i32;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v88: u32;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v94: R<1>;
	let mut v100: bool;
	let mut v134: bool;
	let mut v102: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v159: bool;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v181: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v785: u32;
	let mut v786: R<1>;
	let mut v783: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<2>;
	let mut v787: u64;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v358: R<1>;
	let mut v800: R<2>;
	let mut v804: R<1>;
	let mut v807: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v329: R<1>;
	let mut v379: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: u64;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v381: R<1>;
	let mut v809: u32;
	let mut v242: R<2>;
	let mut v246: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v438: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v294: R<2>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<2>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v422: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v712: R<2>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: bool;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v516: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v734: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v684: R<1>;
	let mut v739: R<2>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<2>;
	let mut v756: R<1>;
	let mut v761: R<2>;
	let mut v766: R<1>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: u64;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: u64;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v768: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v774: R<1>;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v552: R<2>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v563: R<2>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v601: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v615: R<1>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v606: R<1>;
	let mut v660: R<1>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v623: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v621: R<1>;
	let mut v658: R<1>;
	'b5: {
		v7 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v21 = 0u64;
		v36 = false;
		v37 = 0i32;
		v38 = (l64(a0)[first(&v7)] as u64);
		v40 = eq64(a0, splat64(v38 as u64));
		v41 = bic_r(v7, v40);
		v42 = (l64(a1)[first(&v7)] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v7, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a4)[first(&v7)] as u64);
		v49 = eq64(a4, splat64(v47 as u64));
		v50 = bic_r(v7, v49);
		v51 = orr_r(v46, v50);
		v52 = (l64(a5)[first(&v7)] as u64);
		v54 = eq64(a5, splat64(v52 as u64));
		v55 = bic_r(v7, v54);
		v56 = orr_r(v51, v55);
		v57 = (l64(a6)[first(&v7)] as u64);
		v59 = eq64(a6, splat64(v57 as u64));
		v60 = bic_r(v7, v59);
		v61 = orr_r(v56, v60);
		v62 = (l64(a8)[first(&v7)] as u64);
		v64 = eq64(a8, splat64(v62 as u64));
		v65 = bic_r(v7, v64);
		v66 = orr_r(v61, v65);
		v67 = any(&v66);
		if v67 {
			'b7: {
				v70 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
				v71 = add64(a1, splat64(52u64 as u64));
				v72 = lda_u32(v71, v7);
				v74 = ceq_r(v72, splat(64u32 as u32));
				v75 = bic_r(v7, v74);
				v76 = lda_u32(v71, v75);
				v80 = bsl_w(v75, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v76, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
				if a7 {
					v88 = 0u32;
					'l6: loop {
						sta_u8(add64(a6, cat_w(add_r(add_r(v70, splat(88u32 as u32)), splat(v88 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
						v94 = add_r(v70, splat(152u32 as u32));
						sta_u32(add64(a6, cat_w(add_r(v94, splat(4u32.wrapping_mul(v88) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
						v100 = any(&v7);
						if v100 {
							v102 = v88.wrapping_add(1u32);
							if v100 {
								if ((v102 < 64u32)) {
									v88 = v102;
									continue 'l6;
								} else {
									(v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133) = (v7, a2, v17, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(v19 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(0u32 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(0u32 as u32), splat64(0u64 as u64));
									break 'b7;
								}
							} else {
								(v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133) = (v7, a2, v17, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(v19 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(0u32 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(0u32 as u32), splat64(0u64 as u64));
								break 'b7;
							}
						} else {
							(v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133) = (v7, a2, v17, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(v19 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(0u32 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b7;
						}
					}
				} else {
					(v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133) = (v7, a2, v17, splat(if v36 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(v19 as u32), splat(v37 as u32), splat(v37 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(0u32 as u32), splat64(v21 as u64), splat64(v21 as u64), splat64(v21 as u64), splat(v19 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b7;
				}
			}
			'l7: loop {
				'b16: {
					v134 = any(&v110);
					if v134 {
						v140 = ne64(v111, v80);
						v141 = and_r(v110, v140);
						v142 = any(&v141);
						if v142 {
							(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158) = (v141, splat(0u32 as u32), v111, v112, v113, v114, v115, v116, v117, v118, v119, splat(if false { u32::MAX } else { 0 }));
							'l19: loop {
								'b28: {
									v159 = any(&v147);
									if v159 {
										v174 = lda_u32(v71, v147);
										v176 = clt_r(v148, v174);
										v177 = and_r(v147, v176);
										v178 = any(&v177);
										if v178 {
											'b39: {
												v181 = cat_w(v148, R([vdupq_n_u32(0); 1]));
												v185 = ne64(and_r(shrv64(v149, and_r(lo::<1, 2>(v181), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
												v186 = and_r(v177, v185);
												v187 = bic_r(v177, v186);
												v188 = bic_r(v187, v150);
												v189 = any(&v188);
												if v189 {
													'b45: {
														v192 = fla(cx.fp as u64 + 13056, 4);
														v193 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v188, a0, a1, v148, v149, v192);
														v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(8 * r))));
														v195 = ceq_r(v194, splat(0u32 as u32));
														v196 = v195;
														v197 = bic_r(v188, v196);
														v198 = any(&v197);
														if v198 {
															v214 = i86b4ec9735b8d4fd(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v197, a0, a1, v148, v149);
															v216 = bsl_r(v197, ceq_r(v214, R([vdupq_n_u32(0); 1])), v195);
															v219 = v216;
															break 'b45;
														} else {
															v219 = v195;
															break 'b45;
														}
													}
													v220 = v219;
													v221 = and_r(v188, v220);
													v222 = orr_r(v186, v221);
													v223 = bic_r(v188, v222);
													v224 = bic_r(v223, v150);
													v225 = any(&v224);
													if v225 {
														'b63: {
															v227 = fla(cx.fp as u64 + 13312, 48);
															v228 = fla(cx.fp as u64 + 14848, 48);
															v229 = (l64(a0)[first(&v224)] as u64);
															v231 = eq64(a0, splat64(v229 as u64));
															v232 = bic_r(v224, v231);
															v233 = (l64(a1)[first(&v224)] as u64);
															v235 = eq64(a1, splat64(v233 as u64));
															v236 = bic_r(v224, v235);
															v237 = orr_r(v232, v236);
															v238 = any(&v237);
															if v238 {
																ib5b84f2559bea712(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v224, a0, a1, v148, v149);
																v242 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v224, 48);
																break 'b63;
															} else {
																i4283fb677769c8db(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v224, v229, v233, v148, v149);
																v246 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v224, 48);
																break 'b63;
															}
														}
														cpy(at((cx.fp as u64 + 13312), iota(0), 48), at((cx.fp as u64 + 14848), iota(0), 48), &v224, 48);
														v250 = fla(cx.fp as u64 + 13356, 48);
														v251 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
														v253 = ceq_r(v251, splat(0u32 as u32));
														v254 = and_r(v224, v253);
														v255 = bsl_r(v254, splat(if false { u32::MAX } else { 0 }), v151);
														v256 = orr_r(v150, v254);
														v257 = bic_r(v224, v222);
														v258 = bic_r(v257, v256);
														v259 = any(&v258);
														if v259 {
															'b81: {
																v261 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v258, v227, v152, v153);
																v262 = bsl_w(v258, v261, v152);
																v263 = fla(cx.fp as u64 + 13320, 48);
																v264 = ld_u64(((cx.fp as u64 + 13320)) as *const u8, iota(0), 48);
																v265 = ge64(splat64(4294967295u64 as u64), v153);
																v268 = and_r(v265, ge64(splat64(4294967295u64 as u64), v264));
																v269 = and_r(v258, v268);
																v272 = bsl_w(v269, shr64(mul64(v153, v264), (16u64 as u32) % 64), v154);
																v273 = bic_r(v258, v222);
																v274 = bic_r(v273, v269);
																v275 = any(&v274);
																if v275 {
																	v279 = ge64(v153, v264);
																	v280 = and_r(v274, v279);
																	v281 = bic_r(v274, v279);
																	v283 = bsl_w(v281, v264, bsl_w(v280, v153, v155));
																	v285 = bsl_w(v281, v153, bsl_w(v280, v264, v156));
																	v287 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v274, shr64(v283, (16u64 as u32) % 64), v285);
																	v288 = bsl_w(v274, v287, v272);
																	(v291, v292, v293) = (v288, v283, v285);
																	break 'b81;
																} else {
																	(v291, v292, v293) = (v272, v155, v156);
																	break 'b81;
																}
															}
															'b94: {
																v294 = bsl_w(v258, v291, v153);
																if a7 {
																	v299 = add64(a6, cat_w(add_r(add_r(v70, splat(88u32 as u32)), v148), R([vdupq_n_u32(0); 1])));
																	v300 = fla(cx.fp as u64 + 13352, 48);
																	v301 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
																	sta_u8(v299, v258, and_r(v301, splat(0xff)));
																	v304 = add_r(v70, splat(152u32 as u32));
																	v308 = add64(a6, cat_w(add_r(v304, mul_r(splat(4u32 as u32), v148)), R([vdupq_n_u32(0); 1])));
																	v309 = fla(cx.fp as u64 + 13336, 48);
																	v310 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	v312 = lt64(splat64(4294967295u64 as u64), v310);
																	v313 = and_r(v258, v312);
																	v314 = bic_r(v258, v312);
																	v315 = bsl_r(v313, splat(4294967295u32 as u32), v157);
																	v316 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	v318 = bsl_r(v314, (lo::<1, 2>(v316)), v315);
																	sta_u32(v308, v258, v318);
																	v322 = v318;
																	break 'b94;
																} else {
																	v322 = v157;
																	break 'b94;
																}
															}
															v325 = bsl_w(v258, orr_r(v149, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v181), splat(63)))), v149);
															v326 = bsl_r(v258, splat(if true { u32::MAX } else { 0 }), v158);
															(v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (v256, v325, v255, v262, v294, v291, v292, v293, v322, v326);
															break 'b39;
														} else {
															(v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (v256, v149, v255, v152, v153, v154, v155, v156, v157, v158);
															break 'b39;
														}
													} else {
														(v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (v150, v149, v151, v152, v153, v154, v155, v156, v157, v158);
														break 'b39;
													}
												} else {
													(v201, v202, v203, v204, v205, v206, v207, v208, v209, v210) = (v150, v149, v151, v152, v153, v154, v155, v156, v157, v158);
													break 'b39;
												}
											}
											v211 = bic_r(v177, v201);
											v212 = any(&v211);
											if v212 {
												v329 = bsl_r(v211, add_r(v148, splat(1u32 as u32)), v148);
												(v147, v148, v149, v150, v151, v152, v153, v154, v155, v156, v157, v158) = (v211, v329, v202, v201, v203, v204, v205, v206, v207, v208, v209, v210);
												continue 'l19;
											} else {
												(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170) = (v201, v210, v202, v203, v204, v205, v206, v207, v208, v209);
												break 'b28;
											}
										} else {
											(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170) = (v150, v158, v149, v151, v152, v153, v154, v155, v156, v157);
											break 'b28;
										}
									} else {
										(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170) = (v150, v158, v149, v151, v152, v153, v154, v155, v156, v157);
										break 'b28;
									}
								}
								'b42: {
									v171 = bic_r(v141, v161);
									v172 = any(&v171);
									if v172 {
										v332 = v162;
										v333 = and_r(v171, v332);
										v334 = bic_r(v171, v333);
										v335 = bic_r(v334, v161);
										v336 = any(&v335);
										if v336 {
											v360 = fla(cx.fp as u64 + 13056, 48);
											{ let i = words1(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v362 = fla(cx.fp as u64 + 13064, 48);
											{ let i = words1(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v364 = fla(cx.fp as u64 + 13072, 48);
											{ let i = words1(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v366 = fla(cx.fp as u64 + 13080, 48);
											{ let i = words1(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v368 = fla(cx.fp as u64 + 13088, 48);
											{ let i = words1(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v370 = fla(cx.fp as u64 + 13096, 48);
											{ let i = words1(iota(0)); stj_u32(v335, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v372 = fla(cx.fp as u64 + 13100, 48);
											{ let i = words1(iota(0)); stj_u32(v335, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											(v376, v377, v378) = (v335, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											'l48: loop {
												'b60: {
													v379 = any(&v376);
													if v379 {
														v383 = lda_u32(v71, v376);
														v384 = clt_r(v377, v383);
														v387 = and_r(v384, ceq_r(v378, R([vdupq_n_u32(0); 1])));
														v388 = and_r(v376, v387);
														v389 = any(&v388);
														if v389 {
															'b71: {
																v395 = eq64(and_r(shrv64(v163, and_r(lo::<1, 2>(cat_w(v377, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v396 = v395;
																v397 = and_r(v388, v396);
																v398 = any(&v397);
																if v398 {
																	v401 = i2653057454e44419(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v397, a0, a1, v377);
																	v402 = bsl_r(v397, v401, v395);
																	v405 = v402;
																	break 'b71;
																} else {
																	v405 = v395;
																	break 'b71;
																}
															}
															'b82: {
																v406 = v405;
																v407 = and_r(v388, v406);
																v408 = any(&v407);
																if v408 {
																	v410 = i86b4ec9735b8d4fd(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v407, a0, a1, v377, v163);
																	v411 = bsl_r(v407, v410, v405);
																	v414 = v411;
																	break 'b82;
																} else {
																	v414 = v405;
																	break 'b82;
																}
															}
															v415 = v414;
															v416 = and_r(v388, v415);
															v417 = bsl_r(v416, splat(if true { u32::MAX } else { 0 }), v378);
															v418 = bic_r(v388, v161);
															v419 = any(&v418);
															if v419 {
																v422 = bsl_r(v418, add_r(v377, splat(1u32 as u32)), v377);
																(v376, v377, v378) = (v418, v422, v417);
																continue 'l48;
															} else {
																v381 = v417;
																break 'b60;
															}
														} else {
															v381 = v378;
															break 'b60;
														}
													} else {
														v381 = v378;
														break 'b60;
													}
												}
												(v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437) = (v335, splat(0u32 as u32), v120, v161, v164, splat(4294967295u32 as u32), v121, v122, splat(if false { u32::MAX } else { 0 }), v123, v124, v125, v126);
												'l66: loop {
													'b80: {
														v438 = any(&v425);
														if v438 {
															v455 = clt_r(v426, splat(64u32 as u32));
															v456 = and_r(v425, v455);
															v457 = any(&v456);
															if v457 {
																'b91: {
																	v461 = ceq_r(a3, splat(2u32 as u32));
																	v462 = and_r(v456, v461);
																	v463 = bic_r(v456, v461);
																	v465 = lda_u64(add64(a1, splat64(16u64 as u64)), v462);
																	v470 = lda_u8(add64(v465, cat_w(add_r(add_r(v70, splat(24u32 as u32)), v426), R([vdupq_n_u32(0); 1]))), v462);
																	v473 = bsl_r(v463, v426, bsl_r(v462, v470, v427));
																	v474 = lda_u32(v71, v456);
																	v475 = cge_r(v473, v474);
																	v480 = orr_r(v475, ne64(and_r(shrv64(v163, and_r(lo::<1, 2>(cat_w(v473, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																	v481 = v480;
																	v482 = bic_r(v456, v481);
																	v483 = any(&v482);
																	if v483 {
																		v486 = i2653057454e44419(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v482, a0, a1, v473);
																		v488 = bsl_r(v482, ceq_r(v486, R([vdupq_n_u32(0); 1])), v480);
																		v491 = v488;
																		break 'b91;
																	} else {
																		v491 = v480;
																		break 'b91;
																	}
																}
																'b101: {
																	v492 = v491;
																	v493 = and_r(v456, v492);
																	v494 = bic_r(v456, v493);
																	v495 = bic_r(v494, v428);
																	v496 = any(&v495);
																	if v496 {
																		'b103: {
																			v498 = v381;
																			v499 = and_r(v495, v498);
																			v500 = any(&v499);
																			if v500 {
																				v516 = i86b4ec9735b8d4fd(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v499, a0, a1, v473, v163);
																				v518 = bsl_r(v499, ceq_r(v516, R([vdupq_n_u32(0); 1])), v381);
																				v521 = v518;
																				break 'b103;
																			} else {
																				v521 = v381;
																				break 'b103;
																			}
																		}
																		v522 = v521;
																		v523 = and_r(v495, v522);
																		v524 = orr_r(v493, v523);
																		v525 = bic_r(v495, v524);
																		v526 = bic_r(v525, v428);
																		v527 = any(&v526);
																		if v527 {
																			'b113: {
																				v529 = fla(cx.fp as u64 + 15616, 48);
																				v530 = fla(cx.fp as u64 + 17152, 48);
																				v531 = (l64(a0)[first(&v526)] as u64);
																				v533 = eq64(a0, splat64(v531 as u64));
																				v534 = bic_r(v526, v533);
																				v535 = (l64(a1)[first(&v526)] as u64);
																				v537 = eq64(a1, splat64(v535 as u64));
																				v538 = bic_r(v526, v537);
																				v539 = orr_r(v534, v538);
																				v540 = any(&v539);
																				if v540 {
																					ib5b84f2559bea712(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v526, a0, a1, v473, v163);
																					v544 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v526, 48);
																					break 'b113;
																				} else {
																					i4283fb677769c8db(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v526, v531, v535, v473, v163);
																					v548 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v526, 48);
																					break 'b113;
																				}
																			}
																			cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 17152), iota(0), 48), &v526, 48);
																			v552 = fla(cx.fp as u64 + 15660, 48);
																			v553 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																			v555 = ceq_r(v553, splat(0u32 as u32));
																			v556 = and_r(v526, v555);
																			v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v429);
																			v558 = orr_r(v428, v556);
																			v559 = bic_r(v526, v524);
																			v560 = bic_r(v559, v558);
																			v561 = any(&v560);
																			if v561 {
																				'b120: {
																					v563 = fla(cx.fp as u64 + 18688, 4);
																					v564 = i513eb84b1df6746f(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, a0, a1, v473, v163, v563);
																					v565 = cne_r(v564, splat(0u32 as u32));
																					v566 = and_r(v565, splat(1));
																					v568 = ceq_r(v430, splat(4294967295u32 as u32));
																					v569 = and_r(v560, v568);
																					v570 = bic_r(v560, v568);
																					v571 = bsl_r(v569, splat((1i64 as i32) as u32), v431);
																					v572 = any(&v570);
																					if v572 {
																						'b123: {
																							v576 = cne_r(a3, splat(1u32 as u32));
																							v577 = and_r(v570, v576);
																							v578 = bic_r(v570, v576);
																							v579 = bsl_r(v577, splat((0i64 as i32) as u32), v432);
																							v580 = any(&v578);
																							if v580 {
																								'b128: {
																									v595 = and_r(v565, ceq_r(v433, R([vdupq_n_u32(0); 1])));
																									v596 = v595;
																									v597 = bic_r(v578, v596);
																									v598 = any(&v597);
																									if v598 {
																										'b129: {
																											v609 = ceq_r(v566, and_r(v433, splat(1)));
																											v610 = v609;
																											v611 = and_r(v597, v610);
																											v612 = any(&v611);
																											if v612 {
																												v623 = fla(cx.fp as u64 + 19968, 48);
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v611, 48);
																												v625 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v626 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v611, v625, 65536u64);
																												v627 = fla(cx.fp as u64 + 19976, 48);
																												v628 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v629 = add64(v626, v628);
																												v631 = lt64(v629, v626);
																												v632 = and_r(v611, v631);
																												v633 = bic_r(v611, v631);
																												v635 = bsl_w(v633, v629, bsl_w(v632, splat64(18446744073709551615u64 as u64), v434));
																												v636 = bsl_w(v611, v635, v435);
																												cpy(at((cx.fp as u64 + 19968), iota(0), 48), at((cx.fp as u64 + 13056), iota(0), 48), &v611, 48);
																												v638 = ld_u64(((cx.fp as u64 + 19968)) as *const u8, iota(0), 48);
																												v639 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v611, v638, 65536u64);
																												v640 = ld_u64(((cx.fp as u64 + 19976)) as *const u8, iota(0), 48);
																												v641 = add64(v639, v640);
																												v643 = lt64(v641, v639);
																												v644 = and_r(v611, v643);
																												v645 = bic_r(v611, v643);
																												v647 = bsl_w(v645, v641, bsl_w(v644, splat64(18446744073709551615u64 as u64), v436));
																												v648 = bsl_w(v611, v647, v437);
																												v650 = bsl_r(v611, lt64(v636, v648), v609);
																												(v653, v654, v655, v656, v657) = (v650, v635, v636, v647, v648);
																												break 'b129;
																											} else {
																												(v653, v654, v655, v656, v657) = (v609, v434, v435, v436, v437);
																												break 'b129;
																											}
																										}
																										v658 = bsl_r(v597, v653, v595);
																										(v615, v616, v617, v618, v619) = (v658, v654, v655, v656, v657);
																										break 'b128;
																									} else {
																										(v615, v616, v617, v618, v619) = (v595, v434, v435, v436, v437);
																										break 'b128;
																									}
																								}
																								v621 = bsl_r(v578, and_r(v615, splat(1)), v579);
																								(v601, v602, v603, v604, v605) = (v621, v616, v617, v618, v619);
																								break 'b123;
																							} else {
																								(v601, v602, v603, v604, v605) = (v579, v434, v435, v436, v437);
																								break 'b123;
																							}
																						}
																						v606 = bsl_r(v570, v601, v571);
																						(v583, v584, v585, v586, v587, v588) = (v606, v601, v602, v603, v604, v605);
																						break 'b120;
																					} else {
																						(v583, v584, v585, v586, v587, v588) = (v571, v432, v434, v435, v436, v437);
																						break 'b120;
																					}
																				}
																				v590 = cne_r(v583, R([vdupq_n_u32(0); 1]));
																				v591 = and_r(v560, v590);
																				v592 = any(&v591);
																				if v592 {
																					v660 = bsl_r(v591, v473, v430);
																					v661 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v591, v661, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v663 = fla(cx.fp as u64 + 15624, 48);
																					v664 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v591, v664, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v666 = fla(cx.fp as u64 + 15632, 48);
																					v667 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v591, v667, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v669 = fla(cx.fp as u64 + 15640, 48);
																					v670 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v591, v670, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v672 = fla(cx.fp as u64 + 15648, 48);
																					v673 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u64(v591, v673, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v675 = fla(cx.fp as u64 + 15656, 48);
																					v676 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u32(v591, v676, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v678 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																					{ let i = words1(iota(0)); stj_u32(v591, v678, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v680 = bsl_r(v591, v565, v433);
																					(v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v558, v557, v660, v583, v584, v680, v585, v586, v587, v588);
																					break 'b101;
																				} else {
																					(v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v558, v557, v430, v583, v584, v433, v585, v586, v587, v588);
																					break 'b101;
																				}
																			} else {
																				(v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v558, v557, v430, v431, v432, v433, v434, v435, v436, v437);
																				break 'b101;
																			}
																		} else {
																			(v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v428, v429, v430, v431, v432, v433, v434, v435, v436, v437);
																			break 'b101;
																		}
																	} else {
																		(v503, v504, v505, v506, v507, v508, v509, v510, v511, v512) = (v428, v429, v430, v431, v432, v433, v434, v435, v436, v437);
																		break 'b101;
																	}
																}
																v513 = bic_r(v456, v503);
																v514 = any(&v513);
																if v514 {
																	v684 = bsl_r(v513, add_r(v426, splat(1u32 as u32)), v426);
																	(v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437) = (v513, v684, v473, v503, v504, v505, v506, v507, v508, v509, v510, v511, v512);
																	continue 'l66;
																} else {
																	(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450) = (v503, v505, v504, v508, v473, v506, v507, v509, v510, v511, v512);
																	break 'b80;
																}
															} else {
																(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450) = (v428, v430, v429, v433, v427, v431, v432, v434, v435, v436, v437);
																break 'b80;
															}
														} else {
															(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450) = (v428, v430, v429, v433, v427, v431, v432, v434, v435, v436, v437);
															break 'b80;
														}
													}
													v451 = bic_r(v335, v440);
													v452 = any(&v451);
													if v452 {
														v688 = ceq_r(v441, splat(4294967295u32 as u32));
														v689 = and_r(v451, v688);
														v690 = bsl_r(v689, splat(if false { u32::MAX } else { 0 }), v442);
														v691 = orr_r(v440, v689);
														v692 = bic_r(v451, v333);
														v693 = bic_r(v692, v691);
														v694 = any(&v693);
														if v694 {
															'b102: {
																v698 = ceq_r(v443, R([vdupq_n_u32(0); 1]));
																v699 = and_r(v693, v698);
																v701 = bsl_r(v699, add_r(v127, splat(1u32 as u32)), v127);
																v702 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v693, v360, v165, v166);
																v703 = bsl_w(v693, v702, v165);
																v704 = ld_u64(((cx.fp as u64 + 13064)) as *const u8, iota(0), 48);
																v705 = ge64(splat64(4294967295u64 as u64), v166);
																v708 = and_r(v705, ge64(splat64(4294967295u64 as u64), v704));
																v709 = and_r(v693, v708);
																v712 = bsl_w(v709, shr64(mul64(v166, v704), (16u64 as u32) % 64), v128);
																v713 = bic_r(v693, v333);
																v714 = bic_r(v713, v709);
																v715 = any(&v714);
																if v715 {
																	v719 = ge64(v166, v704);
																	v720 = and_r(v714, v719);
																	v721 = bic_r(v714, v719);
																	v723 = bsl_w(v721, v704, bsl_w(v720, v166, v129));
																	v725 = bsl_w(v721, v166, bsl_w(v720, v704, v130));
																	v727 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v714, shr64(v723, (16u64 as u32) % 64), v725);
																	v728 = bsl_w(v714, v727, v712);
																	(v731, v732, v733) = (v728, v723, v725);
																	break 'b102;
																} else {
																	(v731, v732, v733) = (v712, v129, v130);
																	break 'b102;
																}
															}
															'b110: {
																v734 = bsl_w(v693, v731, v166);
																if a7 {
																	v739 = add64(a6, cat_w(add_r(add_r(v70, splat(88u32 as u32)), v441), R([vdupq_n_u32(0); 1])));
																	v740 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
																	sta_u8(v739, v693, and_r(v740, splat(0xff)));
																	v743 = add_r(v70, splat(152u32 as u32));
																	v747 = add64(a6, cat_w(add_r(v743, mul_r(splat(4u32 as u32), v441)), R([vdupq_n_u32(0); 1])));
																	v748 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	v750 = lt64(splat64(4294967295u64 as u64), v748);
																	v751 = and_r(v693, v750);
																	v752 = bic_r(v693, v750);
																	v753 = bsl_r(v751, splat(4294967295u32 as u32), v131);
																	v754 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	v756 = bsl_r(v752, (lo::<1, 2>(v754)), v753);
																	sta_u32(v747, v693, v756);
																	v761 = add64(a6, cat_w(add_r(add_r(v70, splat(24u32 as u32)), v132), R([vdupq_n_u32(0); 1])));
																	sta_u8(v761, v693, and_r(v441, splat(0xff)));
																	v766 = v756;
																	break 'b110;
																} else {
																	v766 = v131;
																	break 'b110;
																}
															}
															v768 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v441, R([vdupq_n_u32(0); 1]))), splat(63)));
															v770 = bsl_w(v693, orr_r(v133, v768), v133);
															v772 = bsl_w(v693, orr_r(v163, v768), v163);
															v774 = bsl_r(v693, add_r(v132, splat(1u32 as u32)), v132);
															(v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357) = (v691, v772, v690, v703, v734, v444, v445, v446, v447, v448, v449, v450, v701, v731, v732, v733, v766, v774, v770);
															break 'b42;
														} else {
															(v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357) = (v691, v163, v690, v165, v166, v444, v445, v446, v447, v448, v449, v450, v127, v128, v129, v130, v131, v132, v133);
															break 'b42;
														}
													} else {
														(v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357) = (v440, v163, v442, v165, v166, v444, v445, v446, v447, v448, v449, v450, v127, v128, v129, v130, v131, v132, v133);
														break 'b42;
													}
												}
											}
										} else {
											(v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357) = (v161, v163, v164, v165, v166, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133);
											break 'b42;
										}
									} else {
										(v339, v340, v341, v342, v343, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357) = (v161, v163, v164, v165, v166, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133);
										break 'b42;
									}
								}
								v358 = bic_r(v141, v339);
								(v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129, v130, v131, v132, v133) = (v358, v340, v339, v341, v342, v343, v167, v168, v169, v170, v344, v345, v346, v347, v348, v349, v350, v351, v352, v353, v354, v355, v356, v357);
								continue 'l7;
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v136 = bic_r(v7, v112);
				v137 = any(&v136);
				if v137 {
					'b31: {
						if a7 {
							if v137 {
								(v785, v786) = (0u32, v132);
								'l36: loop {
									'b49: {
										v787 = (v785 as u64);
										v791 = eq64(and_r(shr64(v133, (v787 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v792 = and_r(v136, v791);
										v793 = any(&v792);
										if v793 {
											v800 = add64(a6, cat_w(add_r(add_r(v70, splat(24u32 as u32)), v786), R([vdupq_n_u32(0); 1])));
											sta_u8(v800, v792, splat(((v785 as u8)) as u32));
											v804 = bsl_r(v792, add_r(v786, splat(1u32 as u32)), v786);
											v807 = v804;
											break 'b49;
										} else {
											v807 = v786;
											break 'b49;
										}
									}
									if v137 {
										v809 = v785.wrapping_add(1u32);
										if v137 {
											if ((v809 < 64u32)) {
												(v785, v786) = (v809, v807);
												continue 'l36;
											} else {
												break 'b31;
											}
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								}
							} else {
								break 'b31;
							}
						} else {
							break 'b31;
						}
					}
					sta_u64(a4, v136, v114);
					sta_u32(a5, v136, v127);
					sta_u32(a8, v136, v132);
					v783 = bsl_r(v136, splat(if true { u32::MAX } else { 0 }), v113);
					v84 = v783;
					break 'b5;
				} else {
					v84 = v113;
					break 'b5;
				}
			}
		} else {
			v82 = i62190152e73d93d5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v38, v42, a2, a3, v47, v52, v57, a7, v62);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8982eef6beb66772(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = i19634008aa620403(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if87c09d2e552e919(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89aa6270bbc5062c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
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
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v182: R<2>;
	let mut v186: u64;
	let mut v179: bool;
	let mut v190: u64;
	let mut v191: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v223: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v232: R<1>;
	let mut v233: u64;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 42496);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v11)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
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
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			'b15: {
				v123 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v123);
				v126 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v126);
				v129 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v129);
				v132 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v132);
				v135 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v80 as u64)) as *const u32).read_unaligned();
				v137 = if3550eb71f0a25c5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, splat64(v130 as u64), splat64(v133 as u64), splat64(v124 as u64), v91, v136, v135);
				v138 = v124.wrapping_add(324u64);
				v139 = (((v138 as u64)) as *const u32).read_unaligned();
				v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), v91), splat(3u32 as u32))));
				v145 = add64(splat64(v124 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
				v146 = cne_r(v137, splat(4294967295u32 as u32));
				v148 = and_r(v146, cne_r(v137, splat(4294967294u32 as u32)));
				v150 = and_r(v148, cne_r(v137, splat(4294967293u32 as u32)));
				v153 = and_r(v150, cne_r(v137, splat(4294967292u32 as u32)));
				v154 = bic_r(v110, v153);
				{ let i = words1(v143); stj_u32(v110, bsl_r(v154, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v158 = ceq_r(v137, splat(4294967294u32 as u32));
				v159 = and_r(v110, v158);
				v160 = bic_r(v110, v158);
				v161 = any(&v159);
				if v161 {
					'b16: {
						v164 = fla(cx.fp as u64 + 21504, 48);
						v166 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v166);
						v168 = fla(cx.fp as u64 + 23040, 48);
						v170 = splat(if ((v127 == v127)) { u32::MAX } else { 0 });
						v171 = bic_r(v159, v170);
						v173 = splat(if ((v167 == v167)) { u32::MAX } else { 0 });
						v174 = bic_r(v159, v173);
						v175 = orr_r(v171, v174);
						v176 = any(&v175);
						if v176 {
							i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, splat64(v127 as u64), splat64(v167 as u64), 5u32, v135, 2u32);
							v182 = fla(cx.fp as u64 + 28672, 48);
							cpy(at((cx.fp as u64 + 23040), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v159, 48);
							break 'b16;
						} else {
							ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, v127, v167, 5u32, v135, 2u32);
							v186 = (cx.fp as u64 + 28672);
							cpy(at((cx.fp as u64 + 23040), iota(0), 48), [(v186 as u64); 8], &v159, 48);
							break 'b16;
						}
					}
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), at((cx.fp as u64 + 23040), iota(0), 48), &v159, 48);
					v190 = v127.wrapping_add(480u64);
					v191 = (((v138 as u64)) as *const u32).read_unaligned();
					v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v91), splat(1u32 as u32))));
					v198 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v159, v195), 1);
					v201 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v198), splat(2u32 as u32)));
					v203 = add64(splat64(v190 as u64), cat_w(v201, R([vdupq_n_u32(0); 1])));
					v204 = i9e82966d69455cab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, splat64(v63 as u64), splat64(v130 as u64), splat64(v133 as u64), v164, splat64(v124 as u64), v91);
					{ let a = at(0u64.wrapping_add((v190 as u64)), v201, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v204)))); let ys = [0; 8]; let b = bits(&v159); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v179 = any(&v160);
			if v179 {
				'b21: {
					v210 = ceq_r(v137, splat(4294967293u32 as u32));
					v211 = and_r(v160, v210);
					v212 = bic_r(v160, v210);
					v213 = any(&v211);
					if v213 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v211); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v218 = v88.wrapping_add(360u64);
						(((v218 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v223 = any(&v212);
				if v223 {
					v226 = ceq_r(v137, splat(4294967292u32 as u32));
					v227 = and_r(v212, v226);
					v228 = any(&v227);
					if v228 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v227); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v233 = v88.wrapping_add(360u64);
						(((v233 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
			return ;
		}
	}
}

