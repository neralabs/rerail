//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_walk`, called.
pub(super) unsafe fn i5a0eab3655b1187f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<4>, a7: bool, a8: R<4>) -> R<2> {
	let mut v7: R<2>;
	let mut v17: R<2>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v36: bool;
	let mut v37: i32;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v88: u32;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v94: R<2>;
	let mut v100: bool;
	let mut v134: bool;
	let mut v102: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v159: bool;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v181: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v785: u32;
	let mut v786: R<2>;
	let mut v783: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v339: R<2>;
	let mut v340: R<4>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v351: R<2>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<4>;
	let mut v787: u64;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v370: R<4>;
	let mut v372: R<4>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v358: R<2>;
	let mut v800: R<4>;
	let mut v804: R<2>;
	let mut v807: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v329: R<2>;
	let mut v379: bool;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v229: u64;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v381: R<2>;
	let mut v809: u32;
	let mut v242: R<4>;
	let mut v246: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v438: bool;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<4>;
	let mut v448: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<4>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v294: R<4>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<4>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v422: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v701: R<2>;
	let mut v702: R<4>;
	let mut v703: R<4>;
	let mut v704: R<4>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v712: R<4>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: R<4>;
	let mut v512: R<4>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v723: R<4>;
	let mut v725: R<4>;
	let mut v727: R<4>;
	let mut v728: R<4>;
	let mut v731: R<4>;
	let mut v732: R<4>;
	let mut v733: R<4>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v734: R<4>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v684: R<2>;
	let mut v739: R<4>;
	let mut v740: R<2>;
	let mut v743: R<2>;
	let mut v747: R<4>;
	let mut v748: R<4>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<4>;
	let mut v756: R<2>;
	let mut v761: R<4>;
	let mut v766: R<2>;
	let mut v529: R<4>;
	let mut v530: R<4>;
	let mut v531: u64;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: u64;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v768: R<4>;
	let mut v770: R<4>;
	let mut v772: R<4>;
	let mut v774: R<2>;
	let mut v544: R<4>;
	let mut v548: R<4>;
	let mut v552: R<4>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v563: R<4>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<4>;
	let mut v586: R<4>;
	let mut v587: R<4>;
	let mut v588: R<4>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v601: R<2>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v615: R<2>;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v618: R<4>;
	let mut v619: R<4>;
	let mut v606: R<2>;
	let mut v660: R<2>;
	let mut v661: R<4>;
	let mut v663: R<4>;
	let mut v664: R<4>;
	let mut v666: R<4>;
	let mut v667: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v672: R<4>;
	let mut v673: R<4>;
	let mut v675: R<4>;
	let mut v676: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v623: R<4>;
	let mut v625: R<4>;
	let mut v626: R<4>;
	let mut v627: R<4>;
	let mut v628: R<4>;
	let mut v629: R<4>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v638: R<4>;
	let mut v639: R<4>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v647: R<4>;
	let mut v648: R<4>;
	let mut v650: R<2>;
	let mut v653: R<2>;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v656: R<4>;
	let mut v657: R<4>;
	let mut v621: R<2>;
	let mut v658: R<2>;
	'b5: {
		v7 = k;
		v17 = R([vdupq_n_u32(0); 2]);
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
				v80 = bsl_w(v75, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v76, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
				if a7 {
					v88 = 0u32;
					'l6: loop {
						sta_u8(add64(a6, cat_w(add_r(add_r(v70, splat(88u32 as u32)), splat(v88 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
						v94 = add_r(v70, splat(152u32 as u32));
						sta_u32(add64(a6, cat_w(add_r(v94, splat(4u32.wrapping_mul(v88) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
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
												v181 = cat_w(v148, R([vdupq_n_u32(0); 2]));
												v185 = ne64(and_r(shrv64(v149, and_r(lo::<2, 4>(v181), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
												v186 = and_r(v177, v185);
												v187 = bic_r(v177, v186);
												v188 = bic_r(v187, v150);
												v189 = any(&v188);
												if v189 {
													'b45: {
														v192 = fla(cx.fp as u64 + 13056, 4);
														v193 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v188, a0, a1, v148, v149, v192);
														v194 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 13056)) as *const u32).add(4 * r))));
														v195 = ceq_r(v194, splat(0u32 as u32));
														v196 = v195;
														v197 = bic_r(v188, v196);
														v198 = any(&v197);
														if v198 {
															v214 = i66c7606d6666b7fb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v197, a0, a1, v148, v149);
															v216 = bsl_r(v197, ceq_r(v214, R([vdupq_n_u32(0); 2])), v195);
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
																i67e0a7d480db8009(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v224, a0, a1, v148, v149);
																v242 = fla(cx.fp as u64 + 34304, 48);
																cpy(at((cx.fp as u64 + 14848), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v224, 48);
																break 'b63;
															} else {
																iad0e1d58b0d6ca4d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v224, v229, v233, v148, v149);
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
																v261 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v258, v227, v152, v153);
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
																	v287 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v274, shr64(v283, (16u64 as u32) % 64), v285);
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
																	v299 = add64(a6, cat_w(add_r(add_r(v70, splat(88u32 as u32)), v148), R([vdupq_n_u32(0); 2])));
																	v300 = fla(cx.fp as u64 + 13352, 48);
																	v301 = ld_u32(((cx.fp as u64 + 13352)) as *const u8, iota(0), 48);
																	sta_u8(v299, v258, and_r(v301, splat(0xff)));
																	v304 = add_r(v70, splat(152u32 as u32));
																	v308 = add64(a6, cat_w(add_r(v304, mul_r(splat(4u32 as u32), v148)), R([vdupq_n_u32(0); 2])));
																	v309 = fla(cx.fp as u64 + 13336, 48);
																	v310 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	v312 = lt64(splat64(4294967295u64 as u64), v310);
																	v313 = and_r(v258, v312);
																	v314 = bic_r(v258, v312);
																	v315 = bsl_r(v313, splat(4294967295u32 as u32), v157);
																	v316 = ld_u64(((cx.fp as u64 + 13336)) as *const u8, iota(0), 48);
																	v318 = bsl_r(v314, (lo::<2, 4>(v316)), v315);
																	sta_u32(v308, v258, v318);
																	v322 = v318;
																	break 'b94;
																} else {
																	v322 = v157;
																	break 'b94;
																}
															}
															v325 = bsl_w(v258, orr_r(v149, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v181), splat(63)))), v149);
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
											{ let i = words2(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v362 = fla(cx.fp as u64 + 13064, 48);
											{ let i = words2(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v364 = fla(cx.fp as u64 + 13072, 48);
											{ let i = words2(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v366 = fla(cx.fp as u64 + 13080, 48);
											{ let i = words2(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v368 = fla(cx.fp as u64 + 13088, 48);
											{ let i = words2(iota(0)); stj_u64(v335, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v370 = fla(cx.fp as u64 + 13096, 48);
											{ let i = words2(iota(0)); stj_u32(v335, splat(0u32 as u32), |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v372 = fla(cx.fp as u64 + 13100, 48);
											{ let i = words2(iota(0)); stj_u32(v335, splat(0u32 as u32), |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											(v376, v377, v378) = (v335, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											'l48: loop {
												'b60: {
													v379 = any(&v376);
													if v379 {
														v383 = lda_u32(v71, v376);
														v384 = clt_r(v377, v383);
														v387 = and_r(v384, ceq_r(v378, R([vdupq_n_u32(0); 2])));
														v388 = and_r(v376, v387);
														v389 = any(&v388);
														if v389 {
															'b71: {
																v395 = eq64(and_r(shrv64(v163, and_r(lo::<2, 4>(cat_w(v377, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																v396 = v395;
																v397 = and_r(v388, v396);
																v398 = any(&v397);
																if v398 {
																	v401 = if1338811792c5ad8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v397, a0, a1, v377);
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
																	v410 = i66c7606d6666b7fb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v407, a0, a1, v377, v163);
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
																	v470 = lda_u8(add64(v465, cat_w(add_r(add_r(v70, splat(24u32 as u32)), v426), R([vdupq_n_u32(0); 2]))), v462);
																	v473 = bsl_r(v463, v426, bsl_r(v462, v470, v427));
																	v474 = lda_u32(v71, v456);
																	v475 = cge_r(v473, v474);
																	v480 = orr_r(v475, ne64(and_r(shrv64(v163, and_r(lo::<2, 4>(cat_w(v473, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																	v481 = v480;
																	v482 = bic_r(v456, v481);
																	v483 = any(&v482);
																	if v483 {
																		v486 = if1338811792c5ad8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v482, a0, a1, v473);
																		v488 = bsl_r(v482, ceq_r(v486, R([vdupq_n_u32(0); 2])), v480);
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
																				v516 = i66c7606d6666b7fb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v499, a0, a1, v473, v163);
																				v518 = bsl_r(v499, ceq_r(v516, R([vdupq_n_u32(0); 2])), v381);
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
																					i67e0a7d480db8009(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v526, a0, a1, v473, v163);
																					v544 = fla(cx.fp as u64 + 34304, 48);
																					cpy(at((cx.fp as u64 + 17152), iota(0), 48), at((cx.fp as u64 + 34304), iota(0), 48), &v526, 48);
																					break 'b113;
																				} else {
																					iad0e1d58b0d6ca4d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v526, v531, v535, v473, v163);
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
																					v564 = i1ca1b02693fdaf28(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, a0, a1, v473, v163, v563);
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
																									v595 = and_r(v565, ceq_r(v433, R([vdupq_n_u32(0); 2])));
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
																												v626 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v611, v625, 65536u64);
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
																												v639 = i347d1b2c5f0ff34d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v611, v638, 65536u64);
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
																				v590 = cne_r(v583, R([vdupq_n_u32(0); 2]));
																				v591 = and_r(v560, v590);
																				v592 = any(&v591);
																				if v592 {
																					v660 = bsl_r(v591, v473, v430);
																					v661 = ld_u64(((cx.fp as u64 + 15616)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v591, v661, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v663 = fla(cx.fp as u64 + 15624, 48);
																					v664 = ld_u64(((cx.fp as u64 + 15624)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v591, v664, |j| (((cx.fp as u64 + 13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v666 = fla(cx.fp as u64 + 15632, 48);
																					v667 = ld_u64(((cx.fp as u64 + 15632)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v591, v667, |j| (((cx.fp as u64 + 13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v669 = fla(cx.fp as u64 + 15640, 48);
																					v670 = ld_u64(((cx.fp as u64 + 15640)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v591, v670, |j| (((cx.fp as u64 + 13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v672 = fla(cx.fp as u64 + 15648, 48);
																					v673 = ld_u64(((cx.fp as u64 + 15648)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u64(v591, v673, |j| (((cx.fp as u64 + 13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v675 = fla(cx.fp as u64 + 15656, 48);
																					v676 = ld_u32(((cx.fp as u64 + 15656)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u32(v591, v676, |j| (((cx.fp as u64 + 13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																					v678 = ld_u32(((cx.fp as u64 + 15660)) as *const u8, iota(0), 48);
																					{ let i = words2(iota(0)); stj_u32(v591, v678, |j| (((cx.fp as u64 + 13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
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
																v698 = ceq_r(v443, R([vdupq_n_u32(0); 2]));
																v699 = and_r(v693, v698);
																v701 = bsl_r(v699, add_r(v127, splat(1u32 as u32)), v127);
																v702 = ib9460a7fe8cb13d3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v693, v360, v165, v166);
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
																	v727 = idf1897bb6670d604(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v714, shr64(v723, (16u64 as u32) % 64), v725);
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
																	v739 = add64(a6, cat_w(add_r(add_r(v70, splat(88u32 as u32)), v441), R([vdupq_n_u32(0); 2])));
																	v740 = ld_u32(((cx.fp as u64 + 13096)) as *const u8, iota(0), 48);
																	sta_u8(v739, v693, and_r(v740, splat(0xff)));
																	v743 = add_r(v70, splat(152u32 as u32));
																	v747 = add64(a6, cat_w(add_r(v743, mul_r(splat(4u32 as u32), v441)), R([vdupq_n_u32(0); 2])));
																	v748 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	v750 = lt64(splat64(4294967295u64 as u64), v748);
																	v751 = and_r(v693, v750);
																	v752 = bic_r(v693, v750);
																	v753 = bsl_r(v751, splat(4294967295u32 as u32), v131);
																	v754 = ld_u64(((cx.fp as u64 + 13080)) as *const u8, iota(0), 48);
																	v756 = bsl_r(v752, (lo::<2, 4>(v754)), v753);
																	sta_u32(v747, v693, v756);
																	v761 = add64(a6, cat_w(add_r(add_r(v70, splat(24u32 as u32)), v132), R([vdupq_n_u32(0); 2])));
																	sta_u8(v761, v693, and_r(v441, splat(0xff)));
																	v766 = v756;
																	break 'b110;
																} else {
																	v766 = v131;
																	break 'b110;
																}
															}
															v768 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v441, R([vdupq_n_u32(0); 2]))), splat(63)));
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
											v800 = add64(a6, cat_w(add_r(add_r(v70, splat(24u32 as u32)), v786), R([vdupq_n_u32(0); 2])));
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
			v82 = i66456ca2dda781c3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v38, v42, a2, a3, v47, v52, v57, a7, v62);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `semi_change_header_items_inner`, called.
pub(super) unsafe fn i5a192d09cc254277(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ie5e9494c7339b787(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_count_items_inner`, called.
pub(super) unsafe fn i5a24c90a583c3102(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i9046d16b1e112abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_index_one`, called.
pub(super) unsafe fn i5a2820131351d021(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64 + 1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i7c7fe6ff472504e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `merge_rowsout`'s chunk of every lane.
pub(super) unsafe fn i5a327297e255b40c(cx: Cx) {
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
	i72680184ded94eb7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_rows`, called.
pub(super) unsafe fn i5a4c32813e9ea757(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	'b5: {
		v1 = k;
		v7 = fla(cx.fp as u64 + 9216, 4);
		v8 = fla(cx.fp as u64 + 9472, 4);
		v9 = ic236b020cb154de4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v7, v8);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(4 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(4 * r))));
				v22 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9216)) as *const u32).add(4 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i41b011789a615440(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, v23, 0u64, 0u32);
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `clif_f17_number`, called.
pub(super) unsafe fn i5a81ffbf7c1d7aee(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v32, a3, 1u32);
			v34 = lo::<2, 4>(v33);
			v39 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v41 = clt_r(v34, v39);
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				v50 = sub_r(v34, v39);
				v55 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v43);
				v57 = add_r(v39, mul_r(v50, v55));
				v58 = i1b2ce507b5d2f608(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v43, a0, a1, a2, 0u32, a3);
				v60 = bsl_r(v43, add_r(v57, v58), v34);
				v48 = v60;
				break 'b5;
			} else {
				v48 = v34;
				break 'b5;
			}
		} else {
			v46 = i80d3cac610327a0f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `clif_f16_start`, called.
pub(super) unsafe fn i5a84240c1be7ce5b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i942fc3050127847e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i7d4367e51831a109(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `merge_sort_items_n`, called.
pub(super) unsafe fn i5a9a9f2182800d1b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: bool;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 46592, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 46592), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 29696, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 29696), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v38 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v37);
	v39 = i6039b3dc8c58490d(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v10, v16, a5);
	v40 = fla(cx.fp as u64 + 7616, 216);
	v41 = ld_u64(((cx.fp as u64 + 7616)) as *const u8, iota(0), 216);
	v43 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v43);
	v46 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = v38.wrapping_add(432u64);
	v48 = (((cx.fp as u64 + 7616).wrapping_add(first(&v3) as u64 * 216)) as *const u64).read_unaligned();
	v49 = iacb4a8913bef66fa(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v48, v44, v46, v47);
	return v39;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i5a9dfbd6cb330e0f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i9ea3b8bc3a96a8d1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe fn i5ab10fdaadd9bc74(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<4>;
	let mut v33: u32;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	'b5: {
		v5 = k;
		v15 = (l64(a0)[first(&v5)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v5, v17);
		v19 = (l64(a3)[first(&v5)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v5, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v28 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v27 as u32));
			v29 = (((a2 as u64)) as *const u64).read_unaligned();
			v31 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, splat(((v29 as u32)) as u32));
			v33 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v34 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v33 as u32));
			v36 = lda_u64(add64(v31, splat64(328u64 as u64)), v5);
			v37 = lo::<2, 4>(v36);
			v39 = lda_u64(add64(v28, splat64(320u64 as u64)), v5);
			v41 = ne64(v39, splat64(18446744073709551615u64 as u64));
			v42 = bic_r(v5, v41);
			v43 = any(&v42);
			if v43 {
				v53 = lda_u32(add64(v28, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 2]))), v42);
				v54 = bsl_r(v42, v53, splat(0u32 as u32));
				v47 = v54;
				break 'b5;
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v45 = i56e6e22961968776(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v15, a1, a2, v19, a4, a5);
			v47 = splat(v45 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `wv_index`, called.
pub(super) unsafe fn i5aeb7e793909466e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i34f11e61ee891e47(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `ukl_blocks`, called.
pub(super) unsafe fn i5afbc820de3b980c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64 + 5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64 + 5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64 + 5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64 + 5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64 + 5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64 + 5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64 + 5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64 + 5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64 + 5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64 + 5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64 + 5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64 + 5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64 + 5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64 + 5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64 + 5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64 + 5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64 + 5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64 + 5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64 + 5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64 + 5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64 + 5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64 + 10752);
	{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v64 as u64) as *mut u8, 168); }
	return ;
}

/// `ch_bound`, called.
pub(super) unsafe fn i5b07400771ae4e35(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v15: i64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v32: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v56: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v15 = 0i64;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31) = (v1, splat(12u32 as u32), splat(v8 as u32), v6, splat64(v15 as u64));
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v38 = clt_r(v28, a2);
						v39 = and_r(v27, v38);
						v40 = any(&v39);
						if v40 {
							v48 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v28, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v39);
							(v51, v52, v53, v54, v55) = (v39, splat(0u32 as u32), v29, v30, v31);
							'l10: loop {
								'b15: {
									v56 = any(&v51);
									if v56 {
										v68 = clt_r(v52, v48);
										v69 = and_r(v51, v68);
										v70 = any(&v69);
										if v70 {
											'b20: {
												v73 = add_r(v28, splat(8u32 as u32));
												v75 = add_r(v73, mul_r(splat(4u32 as u32), v52));
												v77 = cge_r(v75, a2);
												v78 = and_r(v69, v77);
												v79 = bsl_r(v78, splat(4294967295u32 as u32), v53);
												v80 = orr_r(v54, v78);
												v81 = bic_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b21: {
														v89 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v75)), R([vdupq_n_u32(0); 2]))), v81);
														v90 = ceq_r(v89, splat(1u32 as u32));
														v91 = v90;
														v92 = and_r(v81, v91);
														v93 = any(&v92);
														if v93 {
															v104 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v75, splat(2u32 as u32))));
															v107 = lda_u32(add64(a0, cat_w(v104, R([vdupq_n_u32(0); 2]))), v92);
															v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
															v112 = lda_u32(add64(a0, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
															v117 = bsl_w(v92, orr_r(v108, shl64(cat_w(v112, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v55);
															v119 = bsl_r(v92, eq64(v117, a3), v90);
															(v122, v123) = (v119, v117);
															break 'b21;
														} else {
															(v122, v123) = (v90, v55);
															break 'b21;
														}
													}
													v124 = v122;
													v125 = and_r(v81, v124);
													v126 = bsl_r(v125, v75, v79);
													v127 = orr_r(v80, v125);
													(v96, v97, v98) = (v127, v126, v123);
													break 'b20;
												} else {
													(v96, v97, v98) = (v80, v79, v55);
													break 'b20;
												}
											}
											v99 = bic_r(v69, v96);
											v100 = any(&v99);
											if v100 {
												v130 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
												(v51, v52, v53, v54, v55) = (v99, v130, v97, v96, v98);
												continue 'l10;
											} else {
												(v58, v59, v60) = (v96, v97, v98);
												break 'b15;
											}
										} else {
											(v58, v59, v60) = (v54, v53, v55);
											break 'b15;
										}
									} else {
										(v58, v59, v60) = (v54, v53, v55);
										break 'b15;
									}
								}
								v61 = bic_r(v39, v58);
								v65 = bsl_r(v61, add_r(v28, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v48))), v28);
								(v27, v28, v29, v30, v31) = (v61, v65, v59, v58, v60);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = bic_r(v1, v30);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v29);
				v25 = v35;
				break 'b4;
			}
		} else {
			v23 = ie9753d2865551cb1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `text_next`, called.
pub(super) unsafe fn i5b29967826b605ef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v64: u32;
	let mut v166: R<2>;
	let mut v164: R<2>;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: R<2>;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 2]);
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 92u32, a2);
							v41 = splat(v101 as u32);
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 34u32, a2);
															(v111, v112) = (v12, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v11);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v11);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v11);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v11);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v11);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, splat(v11 as u32));
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v12, v144);
													break 'b28;
												} else {
													v41 = splat(v112 as u32);
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v12, v148);
												break 'b30;
											} else {
												v41 = splat(v116 as u32);
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v12, v152);
											break 'b29;
										} else {
											v41 = splat(v120 as u32);
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v12, v156);
										break 'b31;
									} else {
										v41 = splat(v124 as u32);
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = iae23d0ef2ee058ac(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = splat(4294967295u32 as u32);
											break 'b51;
										} else {
											v164 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, splat(v159 as u32), a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = bsl_r(v127, v166, splat(v128 as u32));
									(v131, v132) = (v12, v167);
									break 'b32;
								} else {
									v41 = splat(v128 as u32);
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v131, 92u32, a2);
								v173 = bsl_r(v131, splat(v172 as u32), v132);
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = splat(v55 as u32);
								break 'b3;
							}
						} else {
							v41 = splat(v55 as u32);
							break 'b3;
						}
					} else {
						v41 = splat(v55 as u32);
						break 'b3;
					}
				}
			} else {
				v41 = splat(v55 as u32);
				break 'b3;
			}
		}
	}
	return v41;
}

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe fn i5b6eeda0e5818f53(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v38: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	v7 = k;
	v38 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v7, v58);
		v60 = bic_r(v7, v59);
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
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v38 as u32));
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
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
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
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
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
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v159 = mul_r(v90, v158);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(v159, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v163 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v142, 176);
									v166 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v142, v159), 4);
									v167 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v142, v163, v166);
									v169 = lda_u32(add64(v167, splat64(320u64 as u64)), v142);
									v170 = bsl_r(v142, v169, v92);
									v173 = v170;
									break 'b23;
								} else {
									v173 = v92;
									break 'b23;
								}
							}
							v174 = bsl_r(v155, splat(0u32 as u32), v173);
							v175 = (l64(v111)[first(&v101)] as u64);
							v176 = (words2(v174)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v175, a3, v176);
							v178 = bic_r(v101, v59);
							v179 = any(&v178);
							if v179 {
								v182 = bsl_r(v178, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v178, v182, v140, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i2b484bd5de66a039(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

