//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcd699d0d9ead8f0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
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
														v193 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v188, a0, a1, v148, v149, v192);
														v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(16 * r))));
														v195 = ceq_r(v194, splat(0u32 as u32));
														v196 = v195;
														v197 = bic_r(v188, v196);
														v198 = any(&v197);
														if v198 {
															v214 = i895f13009ab90995(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v197, a0, a1, v148, v149);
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
																i3ad8af7df260b477(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v224, a0, a1, v148, v149);
																v242 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v224, 48);
																break 'b63;
															} else {
																ia85bd76b85080ab2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v224, v229, v233, v148, v149);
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
																v261 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v258, v227, v152, v153);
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
																	v287 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v274, shr64(v283, (16u64 as u32) % 64), v285);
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
																	v401 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v397, a0, a1, v377);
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
																	v410 = i895f13009ab90995(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v407, a0, a1, v377, v163);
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
																		v486 = i0bf2f15f21f64387(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v482, a0, a1, v473);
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
																				v516 = i895f13009ab90995(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v499, a0, a1, v473, v163);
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
																					i3ad8af7df260b477(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v526, a0, a1, v473, v163);
																					v544 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v526, 48);
																					break 'b113;
																				} else {
																					ia85bd76b85080ab2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v526, v531, v535, v473, v163);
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
																					v564 = id89e75de3eea390e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, a0, a1, v473, v163, v563);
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
																												v626 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v611, v625, 65536u64);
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
																												v639 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v611, v638, 65536u64);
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
																v702 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v693, v360, v165, v166);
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
																	v727 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v714, shr64(v723, (16u64 as u32) % 64), v725);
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
			v82 = i7921f3fe0e2b5763(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v38, v42, a2, a3, v47, v52, v57, a7, v62);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0228e56226f6a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd1406391c881159(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v28: i32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v283: u64;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v335: bool;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v350: u64;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v355: R<1>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v182: bool;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v478: bool;
	let mut v530: u64;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v367: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v537: R<1>;
	let mut v540: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v391: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v548: bool;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v566: R<1>;
	let mut v615: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v630: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v645: R<2>;
	let mut v647: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v655: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v669: bool;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v612: R<1>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v785: bool;
	let mut v695: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v803: R<1>;
	let mut v715: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v726: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v733: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: bool;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v836: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v753: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v858: R<1>;
	let mut v775: R<1>;
	'b5: {
		v3 = k;
		v12 = 0u32;
		v28 = 0i32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v3, v33, v43);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = ibc81dab9e75a94d3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, a0, v44, v67, ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v59, v33, v79, v44);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i0e6fa313db619bcb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v95, a0, a1, v80, a2, a3, a4, 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v12 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v126 = and_r(v116, ceq_r(v123, splat(4294967295u32 as u32)));
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b29: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v135, a0, v123);
									v143 = v140;
									break 'b29;
								} else {
									v143 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v144 = bsl_r(v136, splat(0u32 as u32), v143);
								v145 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v33, v79, v44);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v149 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v130, v150);
								v152 = any(&v151);
								if v152 {
									v154 = (((v68 as u64)) as *const u32).read_unaligned();
									v161 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v151, splat(if ((((v161 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v149);
									v167 = v164;
									break 'b41;
								} else {
									v167 = v149;
									break 'b41;
								}
							}
							v168 = fla(cx.fp as u64 + 12288, 368);
							v169 = fla(cx.fp as u64 + 24064, 368);
							i15f513885b63d7df(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, a0, a1, v44, v78);
							v171 = fla(cx.fp as u64 + 71680, 368);
							cpy(at((cx.fp as u64 + 24064), iota(0), 368), at((cx.fp as u64 + 71680), iota(0), 368), &v130, 368);
							cpy(at((cx.fp as u64 + 12288), iota(0), 368), at((cx.fp as u64 + 24064), iota(0), 368), &v130, 368);
							i72a523f69dd97823(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, splat64(a0 as u64), v168, v44, v145);
							v175 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v130, v168);
							(v177, v178, v179, v180, v181) = (v130, v175, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b62: {
									v182 = any(&v177);
									if v182 {
										v191 = cne_r(v178, splat(4294967295u32 as u32));
										v192 = and_r(v177, v191);
										v193 = any(&v192);
										if v193 {
											'b81: {
												v196 = and_r(v192, v134);
												v197 = any(&v196);
												if v197 {
													'b87: {
														v200 = cge_r(v178, v144);
														v201 = v200;
														v202 = bic_r(v196, v201);
														v203 = any(&v202);
														if v203 {
															v213 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v202, a0, v123, v178);
															v215 = bsl_r(v202, ceq_r(v213, R([vdupq_n_u32(0); 1])), v200);
															v218 = v215;
															break 'b87;
														} else {
															v218 = v200;
															break 'b87;
														}
													}
													v219 = bsl_r(v196, v218, v116);
													v206 = v219;
													break 'b81;
												} else {
													v206 = v116;
													break 'b81;
												}
											}
											'b98: {
												v207 = v206;
												v208 = and_r(v192, v207);
												v209 = bic_r(v192, v208);
												v210 = bic_r(v209, v179);
												v211 = any(&v210);
												if v211 {
													v221 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v210, a0, a1, v44, v78, v178);
													v223 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
													v224 = and_r(v210, v223);
													v225 = orr_r(v208, v224);
													v226 = bic_r(v210, v225);
													v227 = bic_r(v226, v179);
													v228 = any(&v227);
													if v228 {
														'b115: {
															v237 = cne_r(v145, splat(4294967295u32 as u32));
															v238 = v237;
															v239 = and_r(v227, v238);
															v240 = any(&v239);
															if v240 {
																v243 = i7367a6d8f30c67c8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v239, a0, v33, v79, v44, v145, v78, v178, v167);
																v245 = bsl_r(v239, ceq_r(v243, R([vdupq_n_u32(0); 1])), v237);
																v248 = v245;
																break 'b115;
															} else {
																v248 = v237;
																break 'b115;
															}
														}
														v249 = v248;
														v250 = and_r(v227, v249);
														v251 = orr_r(v225, v250);
														v252 = bic_r(v227, v251);
														v253 = bic_r(v252, v179);
														v254 = any(&v253);
														if v254 {
															v256 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v253, splat64(a0 as u64), a1, v178, splat((1i64 as i32) as u32), splat64(a3 as u64), a4, v180);
															v257 = bsl_r(v253, v256, v180);
															if a2 {
																v260 = bsl_r(v253, v256, v181);
																v261 = orr_r(v179, v253);
																(v231, v232, v233) = (v261, v257, v260);
																break 'b98;
															} else {
																(v231, v232, v233) = (v179, v257, v181);
																break 'b98;
															}
														} else {
															(v231, v232, v233) = (v179, v180, v181);
															break 'b98;
														}
													} else {
														(v231, v232, v233) = (v179, v180, v181);
														break 'b98;
													}
												} else {
													(v231, v232, v233) = (v179, v180, v181);
													break 'b98;
												}
											}
											v234 = bic_r(v192, v231);
											v235 = any(&v234);
											if v235 {
												v264 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v234, v168);
												v265 = bsl_r(v234, v264, v178);
												(v177, v178, v179, v180, v181) = (v234, v265, v231, v232, v233);
												continue 'l47;
											} else {
												(v184, v185, v186) = (v231, v232, v233);
												break 'b62;
											}
										} else {
											(v184, v185, v186) = (v179, v180, v181);
											break 'b62;
										}
									} else {
										(v184, v185, v186) = (v179, v180, v181);
										break 'b62;
									}
								}
								v187 = bic_r(v130, v184);
								v188 = any(&v187);
								if v188 {
									'b90: {
										v269 = cne_r(v145, splat(4294967295u32 as u32));
										v270 = and_r(v187, v269);
										v271 = bic_r(v187, v269);
										v272 = any(&v270);
										if v272 {
											v275 = i4fead568397dbb48(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v270, a0, a1, v145, a2, a3, a4, v185);
											v278 = v275;
											break 'b90;
										} else {
											v278 = splat(v12 as u32);
											break 'b90;
										}
									}
									v280 = bsl_r(v187, bsl_r(v271, v185, v278), v186);
									v281 = orr_r(v184, v187);
									(v87, v88, v89) = (v281, v280, v185);
									break 'b8;
								} else {
									(v87, v88, v89) = (v184, v186, v185);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v283 = a0.wrapping_add(208u64);
					v284 = id687ab86a2f283ec(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v90, v33, v283, v44);
					v286 = cne_r(v284, splat(4294967295u32 as u32));
					v287 = and_r(v90, v286);
					v288 = any(&v287);
					if v288 {
						v291 = fla(cx.fp as u64 + 36864, 48);
						cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 16], &v287, 48);
						v293 = fla(cx.fp as u64 + 36872, 48);
						v294 = ld_u64(((cx.fp as u64 + 36872)) as *const u8, iota(0), 48);
						v299 = lda_u32(add64(v294, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v284)), R([vdupq_n_u32(0); 1]))), v287);
						v300 = i4b9c873d0007d9cd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v287, v283, v284);
						v302 = cge_r(v299, v300);
						v303 = and_r(v287, v302);
						v304 = bsl_r(v303, splat(0u32 as u32), v88);
						v305 = orr_r(v87, v303);
						v306 = bic_r(v287, v305);
						v307 = any(&v306);
						if v307 {
							v316 = fla(cx.fp as u64 + 42496, 48);
							cpy(at((cx.fp as u64 + 42496), iota(0), 48), [(v283 as u64); 16], &v306, 48);
							v318 = ld_u64(((cx.fp as u64 + 42496)) as *const u8, iota(0), 48);
							v319 = fla(cx.fp as u64 + 42520, 48);
							v320 = ld_u32(((cx.fp as u64 + 42520)) as *const u8, iota(0), 48);
							v325 = lda_u32(add64(v318, mul64(cat_w(add_r(v320, v284), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v306);
							v326 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v306, a0, v325);
							(v329, v330, v331, v332, v333, v334) = (v306, v299, v305, splat(v28 as u32), v89, v304);
							'l26: loop {
								'b38: {
									v335 = any(&v329);
									if v335 {
										v345 = clt_r(v330, v300);
										v346 = and_r(v329, v345);
										v347 = any(&v346);
										if v347 {
											'b48: {
												v350 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, a0);
												if ((v350 != 0u64)) {
													{ let b = bits(&v346); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v350.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v358 = i407dc66f9060a77c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v346, splat64(a0 as u64), a1, v326, v330);
												v360 = ceq_r(v358, R([vdupq_n_u32(0); 1]));
												v361 = and_r(v346, v360);
												v362 = bic_r(v346, v361);
												v363 = bic_r(v362, v331);
												v364 = any(&v363);
												if v364 {
													v367 = lda_u64(add64(v326, splat64(600u64 as u64)), v363);
													v373 = lda_u32(add64(v326, add64(v367, cat_w(mul_r(splat(4u32 as u32), v330), R([vdupq_n_u32(0); 1])))), v363);
													v374 = bsl_r(v363, v373, v332);
													v375 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v363, splat64(a0 as u64), a1, v330, v374, splat64(a3 as u64), a4, v333);
													v376 = bsl_r(v363, v375, v333);
													if a2 {
														v386 = bsl_r(v363, v375, v334);
														v387 = orr_r(v331, v363);
														(v379, v380, v381, v382) = (v387, v374, v376, v386);
														break 'b65;
													} else {
														(v379, v380, v381, v382) = (v331, v374, v376, v334);
														break 'b65;
													}
												} else {
													(v379, v380, v381, v382) = (v331, v332, v333, v334);
													break 'b65;
												}
											}
											v383 = bic_r(v346, v379);
											v384 = any(&v383);
											if v384 {
												v391 = bsl_r(v383, add_r(v330, splat(1u32 as u32)), v330);
												(v329, v330, v331, v332, v333, v334) = (v383, v391, v379, v380, v381, v382);
												continue 'l26;
											} else {
												(v337, v338, v339) = (v379, v381, v382);
												break 'b38;
											}
										} else {
											(v337, v338, v339) = (v331, v333, v334);
											break 'b38;
										}
									} else {
										(v337, v338, v339) = (v331, v333, v334);
										break 'b38;
									}
								}
								v340 = bic_r(v306, v337);
								v341 = bsl_r(v340, v338, v339);
								v342 = orr_r(v337, v340);
								(v310, v311, v312) = (v342, v341, v338);
								break 'b23;
							}
						} else {
							(v310, v311, v312) = (v305, v304, v89);
							break 'b23;
						}
					} else {
						(v310, v311, v312) = (v87, v88, v89);
						break 'b23;
					}
				}
				v313 = bic_r(v90, v310);
				v314 = any(&v313);
				if v314 {
					v394 = fla(cx.fp as u64 + 36864, 48);
					cpy(at((cx.fp as u64 + 36864), iota(0), 48), [(v283 as u64); 16], &v313, 48);
					v396 = fla(cx.fp as u64 + 36896, 48);
					v397 = ld_u32(((cx.fp as u64 + 36896)) as *const u8, iota(0), 48);
					v398 = cle_r(v397, splat(1u32 as u32));
					v399 = v398;
					v400 = bic_r(v313, v399);
					v401 = fla(cx.fp as u64 + 36900, 48);
					v402 = ld_u32(((cx.fp as u64 + 36900)) as *const u8, iota(0), 48);
					v406 = ceq_r(orr_r(v398, ceq_r(v402, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v407 = and_r(v313, v406);
					v408 = bsl_r(v407, splat(0u32 as u32), v311);
					v409 = orr_r(v310, v407);
					v410 = bic_r(v313, v409);
					v411 = any(&v410);
					if v411 {
						'b46: {
							v414 = mul_r(splat(8u32 as u32), v44);
							v417 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(2u32 as u32))));
							v420 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v417), 1);
							v423 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v414, splat(3u32 as u32))));
							v426 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v410, v423), 1);
							v427 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0, v420);
							v428 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v410, v51), 1);
							v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v433 = bic_r(v410, v432);
							v435 = bsl_r(v433, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v436 = if544e18a5841112f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, a0);
							v437 = v435;
							v438 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v437, splat(if v436 { u32::MAX } else { 0 }));
							v439 = sub_r(R([vdupq_n_u32(0); 1]), v437);
							v440 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v410, v283, v439, splat(if v436 { u32::MAX } else { 0 }));
							v442 = ceq_r(v426, splat(4294967295u32 as u32));
							v443 = and_r(v410, v442);
							v444 = any(&v443);
							if v444 {
								v447 = ceq_r(v420, splat(4294967295u32 as u32));
								v450 = orr_r(v447, ceq_r(v440, R([vdupq_n_u32(0); 1])));
								v451 = and_r(v443, v450);
								v452 = bsl_r(v451, splat(0u32 as u32), v408);
								v453 = orr_r(v409, v451);
								v454 = bic_r(v443, v453);
								v455 = any(&v454);
								if v455 {
									v464 = fla(cx.fp as u64 + 12544, 368);
									v465 = fla(cx.fp as u64 + 24320, 368);
									i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, a0, v420);
									v467 = fla(cx.fp as u64 + 54784, 368);
									cpy(at((cx.fp as u64 + 24320), iota(0), 368), at((cx.fp as u64 + 54784), iota(0), 368), &v454, 368);
									cpy(at((cx.fp as u64 + 12544), iota(0), 368), at((cx.fp as u64 + 24320), iota(0), 368), &v454, 368);
									v470 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v454, v464);
									(v473, v474, v475, v476, v477) = (v454, v470, v453, v312, v452);
									'l49: loop {
										'b68: {
											v478 = any(&v473);
											if v478 {
												v488 = cne_r(v474, splat(4294967295u32 as u32));
												v489 = and_r(v473, v488);
												v490 = any(&v489);
												if v490 {
													'b84: {
														v493 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v489, a0, a1, v44, v420, v474);
														v494 = ceq_r(v493, R([vdupq_n_u32(0); 1]));
														v495 = v494;
														v496 = bic_r(v489, v495);
														v497 = any(&v496);
														if v497 {
															v500 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v496, a0, a1, v44, v474, (-1i64 as i32));
															v502 = bsl_r(v496, ceq_r(v500, R([vdupq_n_u32(0); 1])), v494);
															v505 = v502;
															break 'b84;
														} else {
															v505 = v494;
															break 'b84;
														}
													}
													'b101: {
														v506 = v505;
														v507 = and_r(v489, v506);
														v508 = bic_r(v489, v507);
														v509 = bic_r(v508, v475);
														v510 = any(&v509);
														if v510 {
															v512 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v509, splat64(a0 as u64), a1, v474, v439, splat64(a3 as u64), a4, v476);
															v513 = bsl_r(v509, v512, v476);
															if a2 {
																v522 = bsl_r(v509, v512, v477);
																v523 = orr_r(v475, v509);
																(v516, v517, v518) = (v523, v513, v522);
																break 'b101;
															} else {
																(v516, v517, v518) = (v475, v513, v477);
																break 'b101;
															}
														} else {
															(v516, v517, v518) = (v475, v476, v477);
															break 'b101;
														}
													}
													v519 = bic_r(v489, v516);
													v520 = any(&v519);
													if v520 {
														v526 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v519, v464);
														v527 = bsl_r(v519, v526, v474);
														(v473, v474, v475, v476, v477) = (v519, v527, v516, v517, v518);
														continue 'l49;
													} else {
														(v480, v481, v482) = (v516, v517, v518);
														break 'b68;
													}
												} else {
													(v480, v481, v482) = (v475, v476, v477);
													break 'b68;
												}
											} else {
												(v480, v481, v482) = (v475, v476, v477);
												break 'b68;
											}
										}
										v483 = bic_r(v454, v480);
										v484 = bsl_r(v483, v481, v482);
										v485 = orr_r(v480, v483);
										(v458, v459, v460) = (v485, v481, v484);
										break 'b46;
									}
								} else {
									(v458, v459, v460) = (v453, v312, v452);
									break 'b46;
								}
							} else {
								(v458, v459, v460) = (v409, v312, v408);
								break 'b46;
							}
						}
						v461 = bic_r(v410, v458);
						v462 = any(&v461);
						if v462 {
							'b69: {
								v530 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v461, a0);
								v531 = v438;
								v532 = and_r(v461, v531);
								v533 = bic_r(v461, v531);
								v534 = any(&v532);
								if v534 {
									v537 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v532, a0, v426);
									v540 = v537;
									break 'b69;
								} else {
									v540 = splat(v12 as u32);
									break 'b69;
								}
							}
							v541 = bsl_r(v533, v427, v540);
							(v543, v544, v545, v546, v547) = (v461, v427, v458, v459, v460);
							'l78: loop {
								'b95: {
									v548 = any(&v543);
									if v548 {
										v557 = clt_r(v544, v541);
										v558 = and_r(v543, v557);
										v559 = any(&v558);
										if v559 {
											'b112: {
												if ((v530 != 0u64)) {
													{ let b = bits(&v558); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v569 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v558, a0, v426, v544);
												v570 = ceq_r(v569, R([vdupq_n_u32(0); 1]));
												v571 = v570;
												v572 = bic_r(v558, v571);
												v573 = any(&v572);
												if v573 {
													v575 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v572, a0, a1, v44, v426, v544);
													v577 = bsl_r(v572, ceq_r(v575, R([vdupq_n_u32(0); 1])), v570);
													v580 = v577;
													break 'b121;
												} else {
													v580 = v570;
													break 'b121;
												}
											}
											'b131: {
												v581 = v580;
												v582 = bic_r(v558, v581);
												v583 = any(&v582);
												if v583 {
													v585 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v582, a0, a1, v44, v544, (1i64 as i32));
													v587 = bsl_r(v582, ceq_r(v585, R([vdupq_n_u32(0); 1])), v580);
													v590 = v587;
													break 'b131;
												} else {
													v590 = v580;
													break 'b131;
												}
											}
											'b140: {
												v591 = v590;
												v592 = and_r(v558, v591);
												v593 = bic_r(v558, v592);
												v594 = bic_r(v593, v545);
												v595 = any(&v594);
												if v595 {
													v597 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v594, splat64(a0 as u64), a1, v544, v437, splat64(a3 as u64), a4, v546);
													v598 = bsl_r(v594, v597, v546);
													if a2 {
														v607 = bsl_r(v594, v597, v547);
														v608 = orr_r(v545, v594);
														(v601, v602, v603) = (v608, v598, v607);
														break 'b140;
													} else {
														(v601, v602, v603) = (v545, v598, v547);
														break 'b140;
													}
												} else {
													(v601, v602, v603) = (v545, v546, v547);
													break 'b140;
												}
											}
											v604 = bic_r(v558, v601);
											v605 = any(&v604);
											if v605 {
												v612 = bsl_r(v604, add_r(v544, splat(1u32 as u32)), v544);
												(v543, v544, v545, v546, v547) = (v604, v612, v601, v602, v603);
												continue 'l78;
											} else {
												(v550, v551, v552) = (v601, v602, v603);
												break 'b95;
											}
										} else {
											(v550, v551, v552) = (v545, v546, v547);
											break 'b95;
										}
									} else {
										(v550, v551, v552) = (v545, v546, v547);
										break 'b95;
									}
								}
								v553 = bic_r(v461, v550);
								v554 = any(&v553);
								if v554 {
									v615 = ceq_r(v420, splat(4294967295u32 as u32));
									v618 = orr_r(v615, ceq_r(v440, R([vdupq_n_u32(0); 1])));
									v619 = and_r(v553, v618);
									v620 = bsl_r(v619, v551, v552);
									v621 = orr_r(v550, v619);
									v622 = bic_r(v553, v621);
									v623 = any(&v622);
									if v623 {
										(v628, v629) = (v622, v426);
										'l118: loop {
											'b130: {
												v630 = any(&v628);
												if v630 {
													v637 = cne_r(v629, splat(4294967295u32 as u32));
													v640 = and_r(v637, cne_r(v629, v420));
													v641 = and_r(v628, v640);
													v642 = any(&v641);
													if v642 {
														v645 = fla(cx.fp as u64 + 13056, 80);
														i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v641, a0, v629);
														v647 = fla(cx.fp as u64 + 45568, 80);
														cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v641, 80);
														v650 = ld_u32(((cx.fp as u64 + 13056).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v651 = bsl_r(v641, v650, v629);
														v652 = bic_r(v641, v621);
														(v628, v629) = (v652, v651);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v633 = ceq_r(v629, v420);
												v634 = and_r(v622, v633);
												v635 = any(&v634);
												if v635 {
													v655 = bsl_r(v634, v426, v629);
													(v664, v665, v666, v667, v668) = (v634, v655, v621, v551, v620);
													'l136: loop {
														'b149: {
															v669 = any(&v664);
															if v669 {
																v676 = cne_r(v665, v420);
																v677 = and_r(v664, v676);
																v678 = any(&v677);
																if v678 {
																	v681 = fla(cx.fp as u64 + 13056, 80);
																	v682 = fla(cx.fp as u64 + 15616, 80);
																	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, a0, v665);
																	v684 = fla(cx.fp as u64 + 45568, 80);
																	cpy(at((cx.fp as u64 + 15616), iota(0), 80), at((cx.fp as u64 + 45568), iota(0), 80), &v677, 80);
																	cpy(at((cx.fp as u64 + 13056), iota(0), 80), at((cx.fp as u64 + 15616), iota(0), 80), &v677, 80);
																	v687 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v677, v681);
																	(v690, v691, v692, v693, v694) = (v677, splat(0u32 as u32), v666, v667, v668);
																	'l151: loop {
																		'b161: {
																			v695 = any(&v690);
																			if v695 {
																				v706 = clt_r(v691, v687);
																				v707 = and_r(v690, v706);
																				v708 = any(&v707);
																				if v708 {
																					'b167: {
																						if ((v530 != 0u64)) {
																							{ let b = bits(&v707); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v718 = i5ca103bc46c13b46(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v707, splat64(a0 as u64), v681, v691);
																						v719 = ceq_r(v718, splat(4294967295u32 as u32));
																						v721 = orr_r(v719, cge_r(v718, v427));
																						v722 = v721;
																						v723 = bic_r(v707, v722);
																						v724 = any(&v723);
																						if v724 {
																							v726 = fla(cx.fp as u64 + 13108, 80);
																							v727 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																							v728 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v723, a0, v727, v718);
																							v730 = bsl_r(v723, ceq_r(v728, R([vdupq_n_u32(0); 1])), v721);
																							v733 = v730;
																							break 'b173;
																						} else {
																							v733 = v721;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v734 = v733;
																						v735 = bic_r(v707, v734);
																						v736 = any(&v735);
																						if v736 {
																							v738 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v735, a0, a1, v44, v420, v718);
																							v740 = bsl_r(v735, ceq_r(v738, R([vdupq_n_u32(0); 1])), v733);
																							v743 = v740;
																							break 'b179;
																						} else {
																							v743 = v733;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v744 = v743;
																						v745 = bic_r(v707, v744);
																						v746 = any(&v745);
																						if v746 {
																							v748 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v745, a0, a1, v44, v718, (-1i64 as i32));
																							v750 = bsl_r(v745, ceq_r(v748, R([vdupq_n_u32(0); 1])), v743);
																							v753 = v750;
																							break 'b185;
																						} else {
																							v753 = v743;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v754 = v753;
																						v755 = and_r(v707, v754);
																						v756 = bic_r(v707, v755);
																						v757 = bic_r(v756, v692);
																						v758 = any(&v757);
																						if v758 {
																							v760 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v757, splat64(a0 as u64), a1, v718, v439, splat64(a3 as u64), a4, v693);
																							v761 = bsl_r(v757, v760, v693);
																							if a2 {
																								v770 = bsl_r(v757, v760, v694);
																								v771 = orr_r(v692, v757);
																								(v764, v765, v766) = (v771, v761, v770);
																								break 'b195;
																							} else {
																								(v764, v765, v766) = (v692, v761, v694);
																								break 'b195;
																							}
																						} else {
																							(v764, v765, v766) = (v692, v693, v694);
																							break 'b195;
																						}
																					}
																					v767 = bic_r(v707, v764);
																					v768 = any(&v767);
																					if v768 {
																						v775 = bsl_r(v767, add_r(v691, splat(1u32 as u32)), v691);
																						(v690, v691, v692, v693, v694) = (v767, v775, v764, v765, v766);
																						continue 'l151;
																					} else {
																						(v697, v698, v699) = (v764, v765, v766);
																						break 'b161;
																					}
																				} else {
																					(v697, v698, v699) = (v692, v693, v694);
																					break 'b161;
																				}
																			} else {
																				(v697, v698, v699) = (v692, v693, v694);
																				break 'b161;
																			}
																		}
																		v700 = bic_r(v677, v697);
																		v701 = fla(cx.fp as u64 + 13108, 80);
																		v702 = ld_u32(((cx.fp as u64 + 13108)) as *const u8, iota(0), 80);
																		v703 = bsl_r(v700, v702, v665);
																		(v664, v665, v666, v667, v668) = (v700, v703, v697, v698, v699);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v671 = bic_r(v634, v666);
														v672 = bsl_r(v671, v667, v668);
														v673 = orr_r(v666, v671);
														(v658, v659, v660) = (v673, v667, v672);
														break 'b137;
													}
												} else {
													(v658, v659, v660) = (v621, v551, v620);
													break 'b137;
												}
											}
											v661 = bic_r(v622, v658);
											v662 = any(&v661);
											if v662 {
												(v780, v781, v782, v783, v784) = (v661, splat(0u32 as u32), v658, v659, v660);
												'l150: loop {
													'b158: {
														v785 = any(&v780);
														if v785 {
															v794 = clt_r(v781, v427);
															v795 = and_r(v780, v794);
															v796 = any(&v795);
															if v796 {
																'b166: {
																	if ((v530 != 0u64)) {
																		{ let b = bits(&v795); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v530.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v806 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v795, a0, v420, v781);
																	v807 = ceq_r(v806, R([vdupq_n_u32(0); 1]));
																	v808 = v807;
																	v809 = bic_r(v795, v808);
																	v810 = any(&v809);
																	if v810 {
																		v812 = i3388e3b4e7fd4526(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v809, a0, v426, v781);
																		v813 = bsl_r(v809, v812, v807);
																		v816 = v813;
																		break 'b172;
																	} else {
																		v816 = v807;
																		break 'b172;
																	}
																}
																'b178: {
																	v817 = v816;
																	v818 = bic_r(v795, v817);
																	v819 = any(&v818);
																	if v819 {
																		v821 = ic1d9480fbcbc1417(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v818, a0, a1, v44, v420, v781);
																		v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 1])), v816);
																		v826 = v823;
																		break 'b178;
																	} else {
																		v826 = v816;
																		break 'b178;
																	}
																}
																'b184: {
																	v827 = v826;
																	v828 = bic_r(v795, v827);
																	v829 = any(&v828);
																	if v829 {
																		v831 = i6a90769b73a85f24(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v828, a0, a1, v44, v781, (-1i64 as i32));
																		v833 = bsl_r(v828, ceq_r(v831, R([vdupq_n_u32(0); 1])), v826);
																		v836 = v833;
																		break 'b184;
																	} else {
																		v836 = v826;
																		break 'b184;
																	}
																}
																'b192: {
																	v837 = v836;
																	v838 = and_r(v795, v837);
																	v839 = bic_r(v795, v838);
																	v840 = bic_r(v839, v782);
																	v841 = any(&v840);
																	if v841 {
																		v843 = i809bec20d52f37cb(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v840, splat64(a0 as u64), a1, v781, v439, splat64(a3 as u64), a4, v783);
																		v844 = bsl_r(v840, v843, v783);
																		if a2 {
																			v853 = bsl_r(v840, v843, v784);
																			v854 = orr_r(v782, v840);
																			(v847, v848, v849) = (v854, v844, v853);
																			break 'b192;
																		} else {
																			(v847, v848, v849) = (v782, v844, v784);
																			break 'b192;
																		}
																	} else {
																		(v847, v848, v849) = (v782, v783, v784);
																		break 'b192;
																	}
																}
																v850 = bic_r(v795, v847);
																v851 = any(&v850);
																if v851 {
																	v858 = bsl_r(v850, add_r(v781, splat(1u32 as u32)), v781);
																	(v780, v781, v782, v783, v784) = (v850, v858, v847, v848, v849);
																	continue 'l150;
																} else {
																	(v787, v788, v789) = (v847, v848, v849);
																	break 'b158;
																}
															} else {
																(v787, v788, v789) = (v782, v783, v784);
																break 'b158;
															}
														} else {
															(v787, v788, v789) = (v782, v783, v784);
															break 'b158;
														}
													}
													v790 = bic_r(v661, v787);
													v791 = bsl_r(v790, v788, v789);
													v63 = v791;
													break 'b5;
												}
											} else {
												v63 = v660;
												break 'b5;
											}
										}
									} else {
										v63 = v620;
										break 'b5;
									}
								} else {
									v63 = v552;
									break 'b5;
								}
							}
						} else {
							v63 = v460;
							break 'b5;
						}
					} else {
						v63 = v408;
						break 'b5;
					}
				} else {
					v63 = v311;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd1806fb44d64bd1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
									v172 = i6bddf1bf74b6ac76(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib69203382515ac0d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `merge_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd2b88b76e558206(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd50385545e8a73f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = fla(cx.fp as u64 + 19968, 368);
			i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 63488, 368);
			cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v0, 368);
			v28 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 1]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda98ac68ce6d201(cx: Cx, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, splat(0u32 as u32), v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(v15, a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v25, v15), 8);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<1, 2>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<1, 2>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v46 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v46, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

