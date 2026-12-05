//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cddb0fb325e120f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, splat(a2 as u32));
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = i51db7ecbf68d84f6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = iea7425b6eca81b67(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = i9e9a4ac86aead0ac(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, v52, v53);
					v55 = i51db7ecbf68d84f6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = iea7425b6eca81b67(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 1])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 1])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ce4aae3a9966883(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v119: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v121: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v238: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v183: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v195: R<1>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v320: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v332: bool;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v298: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v758: u64;
	let mut v762: R<2>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v769: R<1>;
	let mut v770: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v334: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v790: R<1>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v771: R<1>;
	let mut v772: R<2>;
	let mut v377: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v801: bool;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v379: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v803: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v861: R<2>;
	let mut v863: R<2>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v627: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v815: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v824: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v840: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v804: R<1>;
	let mut v805: R<2>;
	let mut v806: R<1>;
	let mut v877: bool;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v640: R<1>;
	let mut v657: R<1>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v853: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v879: R<2>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v676: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v880: R<2>;
	let mut v881: R<1>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v539: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v678: R<2>;
	let mut v896: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v735: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v743: R<2>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v492: bool;
	let mut v748: R<1>;
	let mut v937: R<1>;
	let mut v941: R<2>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v898: R<1>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v903: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<2>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v919: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v953: R<1>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v536: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(a2, splat(0u32 as u32));
		v48 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v45), 1);
		v49 = add_r(a2, splat(4u32 as u32));
		v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(8u32 as u32));
		v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(12u32 as u32));
		v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(16u32 as u32));
		v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(24u32 as u32));
		v68 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(32u32 as u32));
		v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(40u32 as u32));
		v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = ceq_r(v48, splat(1u32 as u32));
		v78 = ceq_r(v48, splat(3u32 as u32));
		v80 = orr_r(v77, v78);
		v81 = and_r(v7, v80);
		v82 = any(&v81);
		if v82 {
			v85 = ceq_r(v52, splat(0u32 as u32));
			v86 = and_r(v81, v85);
			v87 = bic_r(v81, v86);
			v88 = any(&v87);
			if v88 {
				v98 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v99 = cat_w(v52, R([vdupq_n_u32(0); 1]));
				v101 = lo::<1, 2>(bsl_w(v87, { let w0 = l64(v98); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v102 = add64(v98, splat64(63u64 as u64));
				v104 = add64(bsl_w(v87, { let w0 = l64(v102); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v107 = lt64(v104, cat_w(v56, R([vdupq_n_u32(0); 1])));
				v108 = bic_r(v87, v107);
				v110 = bsl_r(v108, v56, (lo::<1, 2>(v104)));
				(v113, v114, v115, v116, v117, v118) = (v87, v101, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v113);
						if v119 {
							v126 = clt_r(v114, v110);
							v127 = and_r(v113, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = i89784f09fe59113b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, splat64(a0 as u64), a3, v114);
									v132 = v131;
									v134 = sub64(v132, v68);
									v135 = v78;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v143 = mul64(v140, cat_w((lo::<1, 2>(v72)), R([vdupq_n_u32(0); 1])));
										v144 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v150 = shl64(mul64(v144, sar64(v72, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v154 = bsl_w(v136, add64(v150, shr64(v143, (16u64 as u32) % 64)), v115);
										v156 = sub64(v134, v154);
										v159 = bsl_w(v136, sub64(v156, v76), v134);
										(v162, v163) = (v159, v154);
										break 'b25;
									} else {
										(v162, v163) = (v134, v115);
										break 'b25;
									}
								}
								v165 = mul64(cat_w(v114, R([vdupq_n_u32(0); 1])), v99);
								v167 = ge64(v165, add64(v98, splat64(64u64 as u64)));
								v171 = orr_r(v167, ge64(v98, add64(v165, v99)));
								v172 = and_r(v127, v171);
								v173 = bsl_w(v172, splat64(0u64 as u64), v116);
								v174 = bic_r(v127, v172);
								v176 = ge64(v165, v98);
								v177 = and_r(v174, v176);
								v178 = bic_r(v174, v176);
								v183 = bsl_w(v177, shlv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v165, v98))), R([vdupq_n_u32(0); 1]))), splat(63))), v117);
								v188 = bsl_w(v178, shrv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v98, v165))), R([vdupq_n_u32(0); 1]))), splat(63))), v183);
								v189 = bsl_w(v174, v188, v173);
								v191 = bsl_w(v127, orr_r(v118, v189), v118);
								v192 = bic_r(v127, v86);
								v193 = any(&v192);
								if v193 {
									v195 = add_r(v114, splat(1u32 as u32));
									(v113, v114, v115, v116, v117, v118) = (v192, v195, v163, v189, v188, v191);
									continue 'l6;
								} else {
									v121 = v191;
									break 'b16;
								}
							} else {
								v121 = v118;
								break 'b16;
							}
						} else {
							v121 = v118;
							break 'b16;
						}
					}
					v122 = bsl_w(v87, v121, splat64(0u64 as u64));
					v123 = orr_r(v86, v87);
					(v91, v92, v93) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v91, v92, v93) = (v86, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v94 = bic_r(v7, v91);
		v95 = any(&v94);
		if v95 {
			'b18: {
				v199 = ceq_r(v48, splat(2u32 as u32));
				v200 = and_r(v94, v199);
				v201 = any(&v200);
				if v201 {
					v207 = ceq_r(a4, splat(0u32 as u32));
					v208 = bic_r(v200, v207);
					v209 = bsl_r(v208, v60, v52);
					v211 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v212 = cat_w(v209, R([vdupq_n_u32(0); 1]));
					v214 = lo::<1, 2>(bsl_w(v200, { let w0 = l64(v211); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v215 = add64(v211, splat64(63u64 as u64));
					v217 = add64(bsl_w(v200, { let w0 = l64(v215); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v220 = lt64(v217, cat_w(v64, R([vdupq_n_u32(0); 1])));
					v221 = bic_r(v200, v220);
					v223 = bsl_r(v221, v64, (lo::<1, 2>(v217)));
					(v232, v233, v234, v235, v236, v237) = (v200, v214, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v92);
					'l17: loop {
						'b28: {
							v238 = any(&v232);
							if v238 {
								v246 = clt_r(v233, v223);
								v247 = and_r(v232, v246);
								v248 = any(&v247);
								if v248 {
									'b38: {
										v251 = ida4fd1c31f73080a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, splat64(a0 as u64), a3, v233);
										v252 = and_r(v247, v207);
										v253 = bic_r(v247, v207);
										v254 = any(&v252);
										if v254 {
											v257 = ic251a630e6495bcb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v251);
											v258 = v257;
											v261 = bsl_w(v252, sub64(v258, v68), v234);
											v264 = v261;
											break 'b38;
										} else {
											v264 = v234;
											break 'b38;
										}
									}
									v266 = bsl_w(v253, cat_w(v251, R([vdupq_n_u32(0); 1])), v264);
									v268 = mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), v212);
									v270 = ge64(v268, add64(v211, splat64(64u64 as u64)));
									v274 = orr_r(v270, ge64(v211, add64(v268, v212)));
									v275 = and_r(v247, v274);
									v276 = bsl_w(v275, splat64(0u64 as u64), v235);
									v277 = bic_r(v247, v275);
									v279 = ge64(v268, v211);
									v280 = and_r(v277, v279);
									v281 = bic_r(v277, v279);
									v286 = bsl_w(v280, shlv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v268, v211))), R([vdupq_n_u32(0); 1]))), splat(63))), v236);
									v291 = bsl_w(v281, shrv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v211, v268))), R([vdupq_n_u32(0); 1]))), splat(63))), v286);
									v292 = bsl_w(v277, v291, v276);
									v294 = bsl_w(v247, orr_r(v237, v292), v237);
									v295 = bic_r(v247, v91);
									v296 = any(&v295);
									if v296 {
										v298 = add_r(v233, splat(1u32 as u32));
										(v232, v233, v234, v235, v236, v237) = (v295, v298, v266, v292, v291, v294);
										continue 'l17;
									} else {
										v240 = v294;
										break 'b28;
									}
								} else {
									v240 = v237;
									break 'b28;
								}
							} else {
								v240 = v237;
								break 'b28;
							}
						}
						v241 = bic_r(v200, v91);
						v242 = bsl_w(v241, v240, v93);
						v243 = orr_r(v91, v241);
						(v226, v227, v228) = (v243, v240, v242);
						break 'b18;
					}
				} else {
					(v226, v227, v228) = (v91, v92, v93);
					break 'b18;
				}
			}
			v229 = bic_r(v94, v226);
			v230 = any(&v229);
			if v230 {
				'b37: {
					v302 = ceq_r(v48, splat(4u32 as u32));
					v303 = and_r(v229, v302);
					v304 = any(&v303);
					if v304 {
						'b40: {
							v308 = ceq_r(a4, splat(0u32 as u32));
							v309 = and_r(v303, v308);
							v310 = any(&v309);
							if v310 {
								v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v329, v330, v331) = (v309, v64, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v332 = any(&v329);
										if v332 {
											v338 = cgt_r(sub_r(v330, v331), splat(1u32 as u32));
											v339 = and_r(v329, v338);
											v340 = any(&v339);
											if v340 {
												v344 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v330).0[r], vdupq_n_s32(-1))));
												v346 = lda_u32(add64(a3, splat64(24u64 as u64)), v339);
												v348 = lda_u32(add64(a3, splat64(28u64 as u64)), v339);
												v351 = add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32));
												v354 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v339, v351), 1);
												v356 = ge64(v320, v354);
												v357 = and_r(v339, v356);
												v358 = bic_r(v339, v356);
												v359 = bsl_r(v357, v344, v331);
												v360 = bsl_r(v358, v344, v330);
												v361 = bic_r(v339, v226);
												(v329, v330, v331) = (v361, v360, v359);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v334 = bic_r(v309, v226);
									(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v334, v331, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v227);
									'l59: loop {
										'b76: {
											v377 = any(&v364);
											if v377 {
												v384 = clt_r(v365, v64);
												v385 = and_r(v364, v384);
												v386 = any(&v385);
												if v386 {
													'b96: {
														v390 = lda_u32(add64(a3, splat64(24u64 as u64)), v385);
														v392 = lda_u32(add64(a3, splat64(28u64 as u64)), v385);
														v394 = add_r(v390, mul_r(v365, v392));
														v395 = add_r(v394, splat(48u32 as u32));
														v398 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v385, v395), 1);
														v399 = add64(v320, splat64(64u64 as u64));
														v401 = ge64(v398, v399);
														v402 = and_r(v385, v401);
														v403 = orr_r(v366, v402);
														v404 = bic_r(v385, v403);
														v405 = bic_r(v404, v226);
														v406 = any(&v405);
														if v406 {
															v411 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v394), 1);
															v412 = add_r(v394, splat(8u32 as u32));
															v415 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v412), 1);
															v416 = v415;
															v417 = v411;
															v418 = sub64(v416, v417);
															v419 = { let w0 = l64(v418); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v421 = bsl_r(v405, (lo::<1, 2>(v419)), v367);
															v423 = bsl_r(v405, sub_r(splat(64u32 as u32), v421), v368);
															v424 = mul_r(v365, splat(128u32 as u32));
															v425 = sub_r(v56, v424);
															v427 = clt_r(splat(128u32 as u32), v425);
															v428 = and_r(v405, v427);
															v429 = bic_r(v405, v427);
															v431 = bsl_r(v429, v425, bsl_r(v428, splat(128u32 as u32), v369));
															v432 = bsl_r(v405, v431, v370);
															v434 = ceq_r(v423, splat(0u32 as u32));
															v435 = and_r(v405, v434);
															v436 = bic_r(v405, v403);
															v437 = bic_r(v436, v435);
															v438 = bic_r(v437, v226);
															v439 = any(&v438);
															if v439 {
																'b108: {
																	v454 = ge64(v398, v320);
																	v455 = and_r(v438, v454);
																	v456 = bic_r(v438, v454);
																	v457 = bsl_r(v455, splat(0u32 as u32), v371);
																	v458 = any(&v456);
																	if v458 {
																		v461 = sub64(v320, v398);
																		v462 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																		v465 = bsl_r(v456, (lo::<1, 2>(bsl_w(v456, { let w0 = l64(v461); let w1 = l64(v462); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v457);
																		v468 = v465;
																		break 'b108;
																	} else {
																		v468 = v457;
																		break 'b108;
																	}
																}
																v469 = add64(v320, splat64(63u64 as u64));
																v470 = sub64(v469, v398);
																v471 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																v474 = add_r((lo::<1, 2>(bsl_w(v438, { let w0 = l64(v470); let w1 = l64(v471); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v476 = clt_r(v432, v474);
																v477 = and_r(v438, v476);
																v478 = bic_r(v438, v476);
																v480 = bsl_r(v478, v474, bsl_r(v477, v432, v372));
																v481 = bsl_r(v438, v480, v373);
																v483 = lt64(v469, v398);
																v484 = and_r(v438, v483);
																v485 = bsl_r(v484, splat(0u32 as u32), v481);
																(v487, v488, v489, v490, v491) = (v438, v468, v374, v375, v376);
																'l114: loop {
																	v492 = any(&v487);
																	if v492 {
																		v495 = clt_r(v488, v485);
																		v496 = and_r(v487, v495);
																		v497 = any(&v496);
																		if v497 {
																			v501 = i89784f09fe59113b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v496, splat64(a0 as u64), a3, add_r(v424, v488));
																			v503 = sub64(v501, v417);
																			v506 = add64(v398, mul64(cat_w(v488, R([vdupq_n_u32(0); 1])), v471));
																			v507 = ge64(v506, v399);
																			v511 = orr_r(v507, ge64(v320, add64(v506, v471)));
																			v512 = and_r(v496, v511);
																			v513 = bsl_w(v512, splat64(0u64 as u64), v489);
																			v514 = bic_r(v496, v512);
																			v516 = ge64(v506, v320);
																			v517 = and_r(v514, v516);
																			v518 = bic_r(v514, v516);
																			v523 = bsl_w(v517, shlv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v506, v320))), R([vdupq_n_u32(0); 1]))), splat(63))), v490);
																			v528 = bsl_w(v518, shrv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v320, v506))), R([vdupq_n_u32(0); 1]))), splat(63))), v523);
																			v529 = bsl_w(v514, v528, v513);
																			v531 = bsl_w(v496, orr_r(v491, v529), v491);
																			v532 = bic_r(v496, v226);
																			v533 = any(&v532);
																			if v533 {
																				v536 = add_r(v488, splat(1u32 as u32));
																				(v487, v488, v489, v490, v491) = (v532, v536, v529, v528, v531);
																				continue 'l114;
																			} else {
																				(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v529, v528, v531);
																				break 'b96;
																			}
																		} else {
																			(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																			break 'b96;
																		}
																	} else {
																		(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																		break 'b96;
																	}
																}
															} else {
																(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v371, v372, v373, v374, v375, v376);
																break 'b96;
															}
														} else {
															(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v367, v368, v369, v370, v371, v372, v373, v374, v375, v376);
															break 'b96;
														}
													}
													if v406 {
														v539 = add_r(v365, splat(1u32 as u32));
														(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v405, v539, v403, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451);
														continue 'l59;
													} else {
														v379 = v451;
														break 'b76;
													}
												} else {
													v379 = v376;
													break 'b76;
												}
											} else {
												v379 = v376;
												break 'b76;
											}
										}
										v380 = bsl_w(v334, v379, v228);
										v381 = orr_r(v226, v334);
										(v323, v324, v325) = (v381, v379, v380);
										break 'b40;
									}
								}
							} else {
								(v323, v324, v325) = (v226, v227, v228);
								break 'b40;
							}
						}
						v326 = bic_r(v303, v323);
						v327 = any(&v326);
						if v327 {
							'b61: {
								v543 = cgt_r(v52, splat(0u32 as u32));
								v544 = and_r(v326, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v64, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v324);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = lda_u32(add64(a3, splat64(24u64 as u64)), v592);
												v601 = lda_u32(add64(a3, splat64(28u64 as u64)), v592);
												v603 = add_r(v599, mul_r(v584, v601));
												v606 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v603), 1);
												v607 = v606;
												v609 = sub64(v607, v68);
												v611 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v615 = orr_r(v611, ge64(v549, add64(v597, v550)));
												v616 = and_r(v592, v615);
												v617 = bsl_w(v616, splat64(0u64 as u64), v585);
												v618 = bic_r(v592, v616);
												v620 = ge64(v597, v549);
												v621 = and_r(v618, v620);
												v622 = bic_r(v618, v620);
												v627 = bsl_w(v621, shlv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v632 = bsl_w(v622, shrv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v627);
												v633 = bsl_w(v618, v632, v617);
												v635 = bsl_w(v592, orr_r(v587, v633), v587);
												v636 = bic_r(v592, v323);
												v637 = any(&v636);
												if v637 {
													v640 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v636, v640, v633, v632, v635);
													continue 'l60;
												} else {
													v564 = v635;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v324;
									break 'b61;
								}
							}
							v565 = cat_w(v64, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v52, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v326, v576);
							v578 = bsl_w(v577, v564, v325);
							v579 = orr_r(v323, v577);
							v580 = bic_r(v326, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v644 = lt64(v571, v573);
									v645 = and_r(v580, v644);
									v646 = bic_r(v580, v644);
									v647 = any(&v645);
									if v647 {
										v650 = sub64(v573, v571);
										v651 = cat_w(v60, R([vdupq_n_u32(0); 1]));
										v653 = lo::<1, 2>(bsl_w(v645, { let w0 = l64(v650); let w1 = l64(v651); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v656 = v653;
										break 'b89;
									} else {
										v656 = splat(v16 as u32);
										break 'b89;
									}
								}
								v657 = bsl_r(v646, splat(0u32 as u32), v656);
								v659 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v660 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v663 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v659); let w1 = l64(v660); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v665 = clt_r(v64, v663);
								v666 = bic_r(v580, v665);
								v667 = bsl_r(v666, v663, v64);
								(v669, v670, v671, v672, v673, v674, v675) = (v580, v657, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v676 = any(&v669);
										if v676 {
											v683 = clt_r(v670, v667);
											v684 = and_r(v669, v683);
											v685 = any(&v684);
											if v685 {
												v689 = lda_u32(add64(a3, splat64(24u64 as u64)), v684);
												v691 = lda_u32(add64(a3, splat64(28u64 as u64)), v684);
												v693 = add_r(v689, mul_r(v670, v691));
												v694 = add_r(v693, splat(8u32 as u32));
												v697 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v694), 1);
												v698 = v697;
												v701 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v693), 1);
												v703 = sub64(v698, v701);
												v704 = { let w0 = l64(v703); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v706 = bsl_r(v684, (lo::<1, 2>(v704)), v671);
												v708 = bsl_r(v684, sub_r(splat(64u32 as u32), v706), v672);
												v709 = add_r(v693, splat(48u32 as u32));
												v712 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v709), 1);
												v713 = shl64(v712, (7u64 as u32) % 64);
												v715 = orr_r(v713, cat_w(v708, R([vdupq_n_u32(0); 1])));
												v718 = add64(v571, mul64(cat_w(v670, R([vdupq_n_u32(0); 1])), v660));
												v719 = ge64(v718, v574);
												v723 = orr_r(v719, ge64(v573, add64(v718, v660)));
												v724 = and_r(v684, v723);
												v725 = bsl_w(v724, splat64(0u64 as u64), v673);
												v726 = bic_r(v684, v724);
												v728 = ge64(v718, v573);
												v729 = and_r(v726, v728);
												v730 = bic_r(v726, v728);
												v735 = bsl_w(v729, shlv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v718, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v674);
												v740 = bsl_w(v730, shrv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v718))), R([vdupq_n_u32(0); 1]))), splat(63))), v735);
												v741 = bsl_w(v726, v740, v725);
												v743 = bsl_w(v684, orr_r(v675, v741), v675);
												v744 = bic_r(v684, v579);
												v745 = any(&v744);
												if v745 {
													v748 = add_r(v670, splat(1u32 as u32));
													(v669, v670, v671, v672, v673, v674, v675) = (v744, v748, v706, v708, v741, v740, v743);
													continue 'l97;
												} else {
													v678 = v743;
													break 'b111;
												}
											} else {
												v678 = v675;
												break 'b111;
											}
										} else {
											v678 = v675;
											break 'b111;
										}
									}
									v679 = bsl_w(v580, v678, v578);
									v680 = orr_r(v579, v580);
									(v313, v314, v315) = (v680, v678, v679);
									break 'b37;
								}
							} else {
								(v313, v314, v315) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v313, v314, v315) = (v323, v324, v325);
							break 'b37;
						}
					} else {
						(v313, v314, v315) = (v226, v227, v228);
						break 'b37;
					}
				}
				v316 = bic_r(v229, v313);
				v317 = any(&v316);
				if v317 {
					'b58: {
						v752 = ceq_r(v48, splat(5u32 as u32));
						v753 = and_r(v316, v752);
						v754 = any(&v753);
						if v754 {
							'b63: {
								v758 = v40.wrapping_add(((v42 as u64)));
								v762 = add64(splat64(v758 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v44 as u32)), R([vdupq_n_u32(0); 1])));
								v764 = ceq_r(a4, splat(1u32 as u32));
								v765 = and_r(v753, v764);
								v766 = any(&v765);
								if v766 {
									v775 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v776 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v778 = lo::<1, 2>(bsl_w(v765, { let w0 = l64(v775); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v779 = add64(v775, splat64(63u64 as u64));
									v781 = add64(bsl_w(v765, { let w0 = l64(v779); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v784 = lt64(v781, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v785 = bic_r(v765, v784);
									v787 = bsl_r(v785, v64, (lo::<1, 2>(v781)));
									(v796, v797, v798, v799, v800) = (v765, v778, splat64(v25 as u64), splat64(v25 as u64), v314);
									'l62: loop {
										'b83: {
											v801 = any(&v796);
											if v801 {
												v809 = clt_r(v797, v787);
												v810 = and_r(v796, v809);
												v811 = any(&v810);
												if v811 {
													v815 = mul64(cat_w(v797, R([vdupq_n_u32(0); 1])), v776);
													v819 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v797), R([vdupq_n_u32(0); 1]))), v810);
													v820 = v819;
													v822 = sub64(v820, v68);
													v824 = ge64(v815, add64(v775, splat64(64u64 as u64)));
													v828 = orr_r(v824, ge64(v775, add64(v815, v776)));
													v829 = and_r(v810, v828);
													v830 = bsl_w(v829, splat64(0u64 as u64), v798);
													v831 = bic_r(v810, v829);
													v833 = ge64(v815, v775);
													v834 = and_r(v831, v833);
													v835 = bic_r(v831, v833);
													v840 = bsl_w(v834, shlv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v815, v775))), R([vdupq_n_u32(0); 1]))), splat(63))), v799);
													v845 = bsl_w(v835, shrv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v775, v815))), R([vdupq_n_u32(0); 1]))), splat(63))), v840);
													v846 = bsl_w(v831, v845, v830);
													v848 = bsl_w(v810, orr_r(v800, v846), v800);
													v849 = bic_r(v810, v313);
													v850 = any(&v849);
													if v850 {
														v853 = add_r(v797, splat(1u32 as u32));
														(v796, v797, v798, v799, v800) = (v849, v853, v846, v845, v848);
														continue 'l62;
													} else {
														v803 = v848;
														break 'b83;
													}
												} else {
													v803 = v800;
													break 'b83;
												}
											} else {
												v803 = v800;
												break 'b83;
											}
										}
										v804 = bic_r(v765, v313);
										v805 = bsl_w(v804, v803, v315);
										v806 = orr_r(v313, v804);
										(v790, v791, v792) = (v806, v803, v805);
										break 'b63;
									}
								} else {
									(v790, v791, v792) = (v313, v314, v315);
									break 'b63;
								}
							}
							v793 = bic_r(v753, v790);
							v794 = any(&v793);
							if v794 {
								v857 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v858 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v860 = lo::<1, 2>(bsl_w(v793, { let w0 = l64(v857); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v861 = add64(v857, splat64(63u64 as u64));
								v863 = add64(bsl_w(v793, { let w0 = l64(v861); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v866 = lt64(v863, cat_w(v56, R([vdupq_n_u32(0); 1])));
								v867 = bic_r(v793, v866);
								v869 = bsl_r(v867, v56, (lo::<1, 2>(v863)));
								(v872, v873, v874, v875, v876) = (v793, v860, splat64(v25 as u64), splat64(v25 as u64), v791);
								'l84: loop {
									'b100: {
										v877 = any(&v872);
										if v877 {
											v884 = clt_r(v873, v869);
											v885 = and_r(v872, v884);
											v886 = any(&v885);
											if v886 {
												v889 = i89784f09fe59113b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v885, splat64(a0 as u64), a3, v873);
												v890 = v889;
												(v893, v894, v895) = (v885, splat(0u32 as u32), v64);
												'l107: loop {
													'b119: {
														v896 = any(&v893);
														if v896 {
															v931 = clt_r(v894, v895);
															v932 = and_r(v893, v931);
															v933 = any(&v932);
															if v933 {
																v937 = R(core::array::from_fn(|r| vshlq_u32(add_r(v894, v895).0[r], vdupq_n_s32(-1))));
																v941 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v937), R([vdupq_n_u32(0); 1]))), v932);
																v944 = lt64s(v941, v890);
																v945 = and_r(v932, v944);
																v946 = bic_r(v932, v944);
																v948 = bsl_r(v945, add_r(v937, splat(1u32 as u32)), v894);
																v949 = bsl_r(v946, v937, v895);
																v950 = bic_r(v932, v790);
																(v893, v894, v895) = (v950, v948, v949);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v898 = bic_r(v885, v790);
													v900 = mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), v858);
													v901 = cat_w(v894, R([vdupq_n_u32(0); 1]));
													v903 = ge64(v900, add64(v857, splat64(64u64 as u64)));
													v907 = orr_r(v903, ge64(v857, add64(v900, v858)));
													v908 = and_r(v898, v907);
													v909 = bsl_w(v908, splat64(0u64 as u64), v874);
													v910 = bic_r(v898, v908);
													v912 = ge64(v900, v857);
													v913 = and_r(v910, v912);
													v914 = bic_r(v910, v912);
													v919 = bsl_w(v913, shlv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v900, v857))), R([vdupq_n_u32(0); 1]))), splat(63))), v875);
													v924 = bsl_w(v914, shrv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v857, v900))), R([vdupq_n_u32(0); 1]))), splat(63))), v919);
													v925 = bsl_w(v910, v924, v909);
													v927 = bsl_w(v898, orr_r(v876, v925), v876);
													v928 = any(&v898);
													if v928 {
														v953 = add_r(v873, splat(1u32 as u32));
														(v872, v873, v874, v875, v876) = (v898, v953, v925, v924, v927);
														continue 'l84;
													} else {
														v879 = v927;
														break 'b100;
													}
												}
											} else {
												v879 = v876;
												break 'b100;
											}
										} else {
											v879 = v876;
											break 'b100;
										}
									}
									v880 = bsl_w(v793, v879, v792);
									v881 = orr_r(v790, v793);
									(v769, v770) = (v881, v880);
									break 'b58;
								}
							} else {
								(v769, v770) = (v790, v792);
								break 'b58;
							}
						} else {
							(v769, v770) = (v313, v315);
							break 'b58;
						}
					}
					v771 = bic_r(v316, v769);
					v772 = bsl_w(v771, splat64(0u64 as u64), v770);
					v204 = v772;
					break 'b13;
				} else {
					v204 = v315;
					break 'b13;
				}
			} else {
				v204 = v228;
				break 'b13;
			}
		} else {
			v204 = v93;
			break 'b13;
		}
	}
	return v204;
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d8bd5bad7436119(cx: Cx) {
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
	i6c4ace943c72b215(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0da2b824efe7aa52(cx: Cx) {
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
	ib08d328da740f985(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `i128_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dc76bc669b365d4(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v5 = k;
	v10 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v11 = a1;
	v12 = mul64(v10, v11);
	v13 = { let w0 = l64(v10); let w1 = l64(v11); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v15 = lt64s(a1, splat64((0i64 as i64) as u64));
	v16 = bic_r(v5, v15);
	v18 = sub64(v13, bsl_w(v16, splat64(0u64 as u64), v10));
	v19 = shr64(v12, (16u64 as u32) % 64);
	v21 = orr_r(v19, shl64(v18, (48u64 as u32) % 64));
	v23 = sar64(v18, ((16i64 as i64) as u32) % 64);
	v24 = fla((cx.fp as u64).wrapping_add(1536), 16);
	{ let i = words1(iota(0)); stj_u64(v5, v21, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v5, v23, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	return ;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e3487a3be4a379f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	'b3: {
		v1 = k;
		v7 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v8 = v7;
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(16u64 as u64));
			v13 = lda_u64(v12, v9);
			v14 = i2b8b5ca8e39c3831(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, v13);
			v15 = lda_u64(v12, v9);
			v17 = lda_u32(add64(v15, splat64(8u64 as u64)), v9);
			v19 = bsl_r(v9, sub_r(v14, v17), splat(0u32 as u32));
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v22;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e664df03a9b07cb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v27: i32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v342: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v351: bool;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v376: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v192: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v490: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v399: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v547: R<1>;
	let mut v550: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v558: bool;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v275: R<1>;
	let mut v538: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v633: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v648: R<2>;
	let mut v650: R<2>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v658: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v615: R<1>;
	let mut v673: bool;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v776: R<1>;
	let mut v777: u32;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v688: R<2>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v698: u32;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v781: bool;
	let mut v702: bool;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v806: R<1>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v730: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v735: R<1>;
	let mut v737: R<1>;
	let mut v740: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v821: R<1>;
	let mut v823: R<1>;
	let mut v826: R<1>;
	let mut v745: R<1>;
	let mut v747: R<1>;
	let mut v750: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v847: u32;
	let mut v771: u32;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v27 = 0i32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = i570f05e496b968e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v70 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v77 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v70, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v55);
						v79 = if3d98fb38758c1e2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, a1, v39, v65, v77);
						v80 = lda_u64(v31, v55);
						v81 = add64(a0, splat64(200u64 as u64));
						v82 = i2b41172c5d82f72b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v80, v81, v39);
						v84 = ceq_r(v79, splat(4294967295u32 as u32));
						v85 = and_r(v55, v84);
						v86 = any(&v85);
						if v86 {
							'b14: {
								v96 = cne_r(v82, splat(4294967295u32 as u32));
								v97 = and_r(v85, v96);
								v98 = bic_r(v85, v96);
								v99 = any(&v97);
								if v99 {
									v107 = ia29bb50d4a28b49c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v97, a0, a1, a2, v82, a3, a4, a5, splat(0u32 as u32));
									v110 = v107;
									break 'b14;
								} else {
									v110 = splat(v12 as u32);
									break 'b14;
								}
							}
							v112 = bsl_r(v85, bsl_r(v98, splat(0u32 as u32), v110), splat(0u32 as u32));
							v113 = orr_r(v42, v85);
							(v102, v103) = (v113, v112);
							break 'b11;
						} else {
							(v102, v103) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v104 = bic_r(v55, v102);
					v105 = any(&v104);
					if v105 {
						v115 = lda_u64(v33, v104);
						v117 = lda_u32(add64(v115, v48), v104);
						v120 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v117.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v121 = lda_u64(v31, v104);
						v128 = lda_u32(add64(v121, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v104);
						v131 = and_r(v120, ceq_r(v128, splat(4294967295u32 as u32)));
						v132 = and_r(v104, v131);
						v133 = bsl_r(v132, splat(0u32 as u32), v103);
						v134 = orr_r(v102, v132);
						v135 = bic_r(v104, v134);
						v136 = any(&v135);
						if v136 {
							'b29: {
								v139 = v120;
								v140 = and_r(v135, v139);
								v141 = bic_r(v135, v139);
								v142 = any(&v140);
								if v142 {
									v145 = i2f9bbe670e1229c8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v140, a0, v128);
									v148 = v145;
									break 'b29;
								} else {
									v148 = splat(v12 as u32);
									break 'b29;
								}
							}
							'b41: {
								v149 = bsl_r(v141, splat(0u32 as u32), v148);
								v150 = lda_u64(v31, v135);
								v151 = i2b41172c5d82f72b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v135, v150, v81, v39);
								v152 = lda_u64(v33, v135);
								v154 = lda_u32(add64(v152, v48), v135);
								v157 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v158 = v157;
								v159 = and_r(v135, v158);
								v160 = any(&v159);
								if v160 {
									v162 = lda_u64(v66, v159);
									v163 = lda_u64(v66, v159);
									v165 = lda_u32(add64(v163, splat64(324u64 as u64)), v159);
									v172 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v165, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v159);
									v175 = bsl_r(v159, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v172.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v157);
									v178 = v175;
									break 'b41;
								} else {
									v178 = v157;
									break 'b41;
								}
							}
							v179 = fla((cx.fp as u64).wrapping_add(11520), 352);
							v180 = fla((cx.fp as u64).wrapping_add(22784), 352);
							ib0f2bc4745bdcdd6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v135, a0, a1, a2, v39, v79);
							v182 = fla((cx.fp as u64).wrapping_add(68096), 352);
							cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v135, 352);
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v135, 352);
							v185 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v135, v179);
							(v187, v188, v189, v190, v191) = (v135, v185, v134, splat(0u32 as u32), v133);
							'l47: loop {
								'b64: {
									v192 = any(&v187);
									if v192 {
										v201 = cne_r(v188, splat(4294967295u32 as u32));
										v202 = and_r(v187, v201);
										v203 = any(&v202);
										if v203 {
											'b78: {
												v206 = and_r(v202, v139);
												v207 = any(&v206);
												if v207 {
													'b84: {
														v210 = cge_r(v188, v149);
														v211 = v210;
														v212 = bic_r(v206, v211);
														v213 = any(&v212);
														if v213 {
															v223 = i6f35d93b52d7bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v212, a0, v128, v188);
															v225 = bsl_r(v212, ceq_r(v223, R([vdupq_n_u32(0); 1])), v210);
															v228 = v225;
															break 'b84;
														} else {
															v228 = v210;
															break 'b84;
														}
													}
													v229 = bsl_r(v206, v228, v120);
													v216 = v229;
													break 'b78;
												} else {
													v216 = v120;
													break 'b78;
												}
											}
											'b95: {
												v217 = v216;
												v218 = and_r(v202, v217);
												v219 = bic_r(v202, v218);
												v220 = bic_r(v219, v189);
												v221 = any(&v220);
												if v221 {
													v231 = id51f456bff5d0bd6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v220, a0, a1, a2, v39, v79, v188);
													v233 = ceq_r(v231, R([vdupq_n_u32(0); 1]));
													v234 = and_r(v220, v233);
													v235 = orr_r(v218, v234);
													v236 = bic_r(v220, v235);
													v237 = bic_r(v236, v189);
													v238 = any(&v237);
													if v238 {
														'b112: {
															v247 = cne_r(v151, splat(4294967295u32 as u32));
															v248 = v247;
															v249 = and_r(v237, v248);
															v250 = any(&v249);
															if v250 {
																v253 = lda_u64(v31, v249);
																v254 = i03a5ccc501857e48(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v249, a0, v253, v81, v39, v151, v79, v188, v178);
																v256 = bsl_r(v249, ceq_r(v254, R([vdupq_n_u32(0); 1])), v247);
																v259 = v256;
																break 'b112;
															} else {
																v259 = v247;
																break 'b112;
															}
														}
														v260 = v259;
														v261 = and_r(v237, v260);
														v262 = orr_r(v235, v261);
														v263 = bic_r(v237, v262);
														v264 = bic_r(v263, v189);
														v265 = any(&v264);
														if v265 {
															v267 = i9f22c8934472ffee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v264, a0, a1, a2, v188, splat((1i64 as i32) as u32), a4, a5, v190);
															v268 = bsl_r(v264, v267, v190);
															if a3 {
																v271 = bsl_r(v264, v267, v191);
																v272 = orr_r(v189, v264);
																(v241, v242, v243) = (v272, v268, v271);
																break 'b95;
															} else {
																(v241, v242, v243) = (v189, v268, v191);
																break 'b95;
															}
														} else {
															(v241, v242, v243) = (v189, v190, v191);
															break 'b95;
														}
													} else {
														(v241, v242, v243) = (v189, v190, v191);
														break 'b95;
													}
												} else {
													(v241, v242, v243) = (v189, v190, v191);
													break 'b95;
												}
											}
											v244 = bic_r(v202, v241);
											v245 = any(&v244);
											if v245 {
												v275 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v244, v179);
												(v187, v188, v189, v190, v191) = (v244, v275, v241, v242, v243);
												continue 'l47;
											} else {
												(v194, v195, v196) = (v241, v242, v243);
												break 'b64;
											}
										} else {
											(v194, v195, v196) = (v189, v190, v191);
											break 'b64;
										}
									} else {
										(v194, v195, v196) = (v189, v190, v191);
										break 'b64;
									}
								}
								v197 = bic_r(v135, v194);
								v198 = any(&v197);
								if v198 {
									'b87: {
										v279 = cne_r(v151, splat(4294967295u32 as u32));
										v280 = and_r(v197, v279);
										v281 = bic_r(v197, v279);
										v282 = any(&v280);
										if v282 {
											v285 = ia29bb50d4a28b49c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v280, a0, a1, a2, v151, a3, a4, a5, v195);
											v288 = v285;
											break 'b87;
										} else {
											v288 = splat(v12 as u32);
											break 'b87;
										}
									}
									v290 = bsl_r(v197, bsl_r(v281, v195, v288), v196);
									v291 = orr_r(v194, v197);
									(v89, v90, v91) = (v291, v290, v195);
									break 'b8;
								} else {
									(v89, v90, v91) = (v194, v196, v195);
									break 'b8;
								}
							}
						} else {
							(v89, v90, v91) = (v134, v133, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v89, v90, v91) = (v102, v103, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v89, v90, v91) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v92 = bic_r(v43, v89);
			v93 = any(&v92);
			if v93 {
				'b23: {
					v293 = lda_u64(v31, v92);
					v294 = add64(a0, splat64(200u64 as u64));
					v295 = ib07738348e876537(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v92, v293, v294, v39);
					v297 = cne_r(v295, splat(4294967295u32 as u32));
					v298 = and_r(v92, v297);
					v299 = any(&v298);
					if v299 {
						v302 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v294), &v298, 48);
						v304 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v305 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v307 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v295));
						v310 = lda_u32(add64(v305, cat_w(v307, R([vdupq_n_u32(0); 1]))), v298);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v294), &v298, 48);
						v312 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v316 = lda_u32(add64(v312, cat_w(add_r(v307, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v298);
						v318 = cge_r(v310, v316);
						v319 = and_r(v298, v318);
						v320 = bsl_r(v319, splat(0u32 as u32), v90);
						v321 = orr_r(v89, v319);
						v322 = bic_r(v298, v321);
						v323 = any(&v322);
						if v323 {
							v332 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v294), &v322, 48);
							v334 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v335 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v336 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v341 = lda_u32(add64(v334, mul64(cat_w(add_r(v336, v295), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v322);
							v342 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v322, a0, v341);
							(v345, v346, v347, v348, v349, v350) = (v322, v310, v321, splat(v27 as u32), v91, v320);
							'l26: loop {
								'b38: {
									v351 = any(&v345);
									if v351 {
										v361 = clt_r(v346, v316);
										v362 = and_r(v345, v361);
										v363 = any(&v362);
										if v363 {
											'b50: {
												v366 = i8eec9e6834e4844d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v362, a0, a1, a2, v342, v346);
												v368 = ceq_r(v366, R([vdupq_n_u32(0); 1]));
												v369 = and_r(v362, v368);
												v370 = bic_r(v362, v369);
												v371 = bic_r(v370, v347);
												v372 = any(&v371);
												if v372 {
													v376 = lda_u64(add64(v342, splat64(600u64 as u64)), v371);
													v382 = lda_u32(add64(v342, add64(v376, cat_w(mul_r(splat(4u32 as u32), v346), R([vdupq_n_u32(0); 1])))), v371);
													v383 = bsl_r(v371, v382, v348);
													v384 = i9f22c8934472ffee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v371, a0, a1, a2, v346, v383, a4, a5, v349);
													v385 = bsl_r(v371, v384, v349);
													if a3 {
														v395 = bsl_r(v371, v384, v350);
														v396 = orr_r(v347, v371);
														(v388, v389, v390, v391) = (v396, v383, v385, v395);
														break 'b50;
													} else {
														(v388, v389, v390, v391) = (v347, v383, v385, v350);
														break 'b50;
													}
												} else {
													(v388, v389, v390, v391) = (v347, v348, v349, v350);
													break 'b50;
												}
											}
											v392 = bic_r(v362, v388);
											v393 = any(&v392);
											if v393 {
												v399 = add_r(v346, splat(1u32 as u32));
												(v345, v346, v347, v348, v349, v350) = (v392, v399, v388, v389, v390, v391);
												continue 'l26;
											} else {
												(v353, v354, v355) = (v388, v390, v391);
												break 'b38;
											}
										} else {
											(v353, v354, v355) = (v347, v349, v350);
											break 'b38;
										}
									} else {
										(v353, v354, v355) = (v347, v349, v350);
										break 'b38;
									}
								}
								v356 = bic_r(v322, v353);
								v357 = bsl_r(v356, v354, v355);
								v358 = orr_r(v353, v356);
								(v326, v327, v328) = (v358, v357, v354);
								break 'b23;
							}
						} else {
							(v326, v327, v328) = (v321, v320, v91);
							break 'b23;
						}
					} else {
						(v326, v327, v328) = (v89, v90, v91);
						break 'b23;
					}
				}
				v329 = bic_r(v92, v326);
				v330 = any(&v329);
				if v330 {
					v402 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v294), &v329, 48);
					v404 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v405 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v406 = cle_r(v405, splat(1u32 as u32));
					v407 = v406;
					v408 = bic_r(v329, v407);
					v409 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v410 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v414 = ceq_r(orr_r(v406, ceq_r(v410, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v415 = and_r(v329, v414);
					v416 = bsl_r(v415, splat(0u32 as u32), v327);
					v417 = orr_r(v326, v415);
					v418 = bic_r(v329, v417);
					v419 = any(&v418);
					if v419 {
						'b46: {
							v422 = lda_u64(v31, v418);
							v423 = mul_r(splat(8u32 as u32), v39);
							v429 = lda_u32(add64(v422, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v423, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v418);
							v430 = lda_u64(v31, v418);
							v436 = lda_u32(add64(v430, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v423, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v418);
							v437 = i2f9bbe670e1229c8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, a0, v429);
							v438 = lda_u64(v33, v418);
							v440 = lda_u32(add64(v438, v48), v418);
							v444 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v440.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v445 = bic_r(v418, v444);
							v447 = bsl_r(v445, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v448 = i81ae294c5b4d7367(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, a0, a1);
							v449 = v447;
							v450 = i66edda17fe766f74(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, v294, v449, v448);
							v451 = sub_r(R([vdupq_n_u32(0); 1]), v449);
							v452 = i66edda17fe766f74(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v418, v294, v451, v448);
							v454 = ceq_r(v436, splat(4294967295u32 as u32));
							v455 = and_r(v418, v454);
							v456 = any(&v455);
							if v456 {
								v459 = ceq_r(v429, splat(4294967295u32 as u32));
								v462 = orr_r(v459, ceq_r(v452, R([vdupq_n_u32(0); 1])));
								v463 = and_r(v455, v462);
								v464 = bsl_r(v463, splat(0u32 as u32), v416);
								v465 = orr_r(v417, v463);
								v466 = bic_r(v455, v465);
								v467 = any(&v466);
								if v467 {
									v476 = fla((cx.fp as u64).wrapping_add(11776), 352);
									v477 = fla((cx.fp as u64).wrapping_add(23040), 352);
									icdd3292823238324(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v466, a0, v429);
									v479 = fla((cx.fp as u64).wrapping_add(52736), 352);
									cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v466, 352);
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v466, 352);
									v482 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v466, v476);
									(v485, v486, v487, v488, v489) = (v466, v482, v465, v328, v464);
									'l51: loop {
										'b67: {
											v490 = any(&v485);
											if v490 {
												v500 = cne_r(v486, splat(4294967295u32 as u32));
												v501 = and_r(v485, v500);
												v502 = any(&v501);
												if v502 {
													'b81: {
														v505 = id51f456bff5d0bd6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v501, a0, a1, a2, v39, v429, v486);
														v506 = ceq_r(v505, R([vdupq_n_u32(0); 1]));
														v507 = v506;
														v508 = bic_r(v501, v507);
														v509 = any(&v508);
														if v509 {
															v512 = i28bc79a4238bcd91(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v508, a0, a1, a2, v39, v486, (-1i64 as i32));
															v514 = bsl_r(v508, ceq_r(v512, R([vdupq_n_u32(0); 1])), v506);
															v517 = v514;
															break 'b81;
														} else {
															v517 = v506;
															break 'b81;
														}
													}
													'b98: {
														v518 = v517;
														v519 = and_r(v501, v518);
														v520 = bic_r(v501, v519);
														v521 = bic_r(v520, v487);
														v522 = any(&v521);
														if v522 {
															v524 = i9f22c8934472ffee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v521, a0, a1, a2, v486, v451, a4, a5, v488);
															v525 = bsl_r(v521, v524, v488);
															if a3 {
																v534 = bsl_r(v521, v524, v489);
																v535 = orr_r(v487, v521);
																(v528, v529, v530) = (v535, v525, v534);
																break 'b98;
															} else {
																(v528, v529, v530) = (v487, v525, v489);
																break 'b98;
															}
														} else {
															(v528, v529, v530) = (v487, v488, v489);
															break 'b98;
														}
													}
													v531 = bic_r(v501, v528);
													v532 = any(&v531);
													if v532 {
														v538 = i95a8d0d9979b89aa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v531, v476);
														(v485, v486, v487, v488, v489) = (v531, v538, v528, v529, v530);
														continue 'l51;
													} else {
														(v492, v493, v494) = (v528, v529, v530);
														break 'b67;
													}
												} else {
													(v492, v493, v494) = (v487, v488, v489);
													break 'b67;
												}
											} else {
												(v492, v493, v494) = (v487, v488, v489);
												break 'b67;
											}
										}
										v495 = bic_r(v466, v492);
										v496 = bsl_r(v495, v493, v494);
										v497 = orr_r(v492, v495);
										(v470, v471, v472) = (v497, v493, v496);
										break 'b46;
									}
								} else {
									(v470, v471, v472) = (v465, v328, v464);
									break 'b46;
								}
							} else {
								(v470, v471, v472) = (v417, v328, v416);
								break 'b46;
							}
						}
						v473 = bic_r(v418, v470);
						v474 = any(&v473);
						if v474 {
							'b68: {
								v541 = v450;
								v542 = and_r(v473, v541);
								v543 = bic_r(v473, v541);
								v544 = any(&v542);
								if v544 {
									v547 = i2f9bbe670e1229c8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v542, a0, v436);
									v550 = v547;
									break 'b68;
								} else {
									v550 = splat(v12 as u32);
									break 'b68;
								}
							}
							v551 = bsl_r(v543, v437, v550);
							(v553, v554, v555, v556, v557) = (v473, v437, v470, v471, v472);
							'l75: loop {
								'b92: {
									v558 = any(&v553);
									if v558 {
										v567 = clt_r(v554, v551);
										v568 = and_r(v553, v567);
										v569 = any(&v568);
										if v569 {
											'b109: {
												v572 = i6f35d93b52d7bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v568, a0, v436, v554);
												v573 = ceq_r(v572, R([vdupq_n_u32(0); 1]));
												v574 = v573;
												v575 = bic_r(v568, v574);
												v576 = any(&v575);
												if v576 {
													v579 = id51f456bff5d0bd6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v575, a0, a1, a2, v39, v436, v554);
													v581 = bsl_r(v575, ceq_r(v579, R([vdupq_n_u32(0); 1])), v573);
													v584 = v581;
													break 'b109;
												} else {
													v584 = v573;
													break 'b109;
												}
											}
											'b118: {
												v585 = v584;
												v586 = bic_r(v568, v585);
												v587 = any(&v586);
												if v587 {
													v589 = i28bc79a4238bcd91(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v586, a0, a1, a2, v39, v554, (1i64 as i32));
													v591 = bsl_r(v586, ceq_r(v589, R([vdupq_n_u32(0); 1])), v584);
													v594 = v591;
													break 'b118;
												} else {
													v594 = v584;
													break 'b118;
												}
											}
											'b130: {
												v595 = v594;
												v596 = and_r(v568, v595);
												v597 = bic_r(v568, v596);
												v598 = bic_r(v597, v555);
												v599 = any(&v598);
												if v599 {
													v601 = i9f22c8934472ffee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v598, a0, a1, a2, v554, v449, a4, a5, v556);
													v602 = bsl_r(v598, v601, v556);
													if a3 {
														v611 = bsl_r(v598, v601, v557);
														v612 = orr_r(v555, v598);
														(v605, v606, v607) = (v612, v602, v611);
														break 'b130;
													} else {
														(v605, v606, v607) = (v555, v602, v557);
														break 'b130;
													}
												} else {
													(v605, v606, v607) = (v555, v556, v557);
													break 'b130;
												}
											}
											v608 = bic_r(v568, v605);
											v609 = any(&v608);
											if v609 {
												v615 = add_r(v554, splat(1u32 as u32));
												(v553, v554, v555, v556, v557) = (v608, v615, v605, v606, v607);
												continue 'l75;
											} else {
												(v560, v561, v562) = (v605, v606, v607);
												break 'b92;
											}
										} else {
											(v560, v561, v562) = (v555, v556, v557);
											break 'b92;
										}
									} else {
										(v560, v561, v562) = (v555, v556, v557);
										break 'b92;
									}
								}
								v563 = bic_r(v473, v560);
								v564 = any(&v563);
								if v564 {
									v618 = ceq_r(v429, splat(4294967295u32 as u32));
									v621 = orr_r(v618, ceq_r(v452, R([vdupq_n_u32(0); 1])));
									v622 = and_r(v563, v621);
									v623 = bsl_r(v622, v561, v562);
									v624 = orr_r(v560, v622);
									v625 = bic_r(v563, v624);
									v626 = any(&v625);
									if v626 {
										(v631, v632) = (v625, v436);
										'l115: loop {
											'b127: {
												v633 = any(&v631);
												if v633 {
													v640 = cne_r(v632, splat(4294967295u32 as u32));
													v643 = and_r(v640, cne_r(v632, v429));
													v644 = and_r(v631, v643);
													v645 = any(&v644);
													if v645 {
														v648 = fla((cx.fp as u64).wrapping_add(12032), 80);
														ie4b5b79b105d3de4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v644, a0, v632);
														v650 = fla((cx.fp as u64).wrapping_add(44032), 80);
														cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v644, 80);
														v653 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v654 = bsl_r(v644, v653, v632);
														v655 = bic_r(v644, v624);
														(v631, v632) = (v655, v654);
														continue 'l115;
													} else {
														break 'b127;
													}
												} else {
													break 'b127;
												}
											}
											'b136: {
												v636 = ceq_r(v632, v429);
												v637 = and_r(v625, v636);
												v638 = any(&v637);
												if v638 {
													v658 = bsl_r(v637, v436, v632);
													(v667, v668, v669, v670, v671, v672) = (v637, v658, splat(v12 as u32), v624, v561, v623);
													'l135: loop {
														'b143: {
															v673 = any(&v667);
															if v673 {
																v680 = cne_r(v668, v429);
																v681 = and_r(v667, v680);
																v682 = any(&v681);
																if v682 {
																	v685 = fla((cx.fp as u64).wrapping_add(12032), 80);
																	v686 = fla((cx.fp as u64).wrapping_add(14592), 80);
																	ie4b5b79b105d3de4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v681, a0, v668);
																	v688 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v681, 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v681, 80);
																	v692 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v693 = bsl_r(v681, v692, v669);
																	v694 = i59e1472cc10d892e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v681, v685);
																	(v697, v698, v699, v700, v701) = (v681, 0u32, v670, v671, v672);
																	'l145: loop {
																		'b155: {
																			v702 = any(&v697);
																			if v702 {
																				v711 = clt_r(splat(v698 as u32), v694);
																				v712 = and_r(v697, v711);
																				v713 = any(&v712);
																				if v713 {
																					'b161: {
																						v716 = id129f117a1198b4b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v712, a0, v685, splat(v698 as u32));
																						v717 = ceq_r(v716, splat(4294967295u32 as u32));
																						v719 = orr_r(v717, cge_r(v716, v437));
																						v720 = v719;
																						v721 = bic_r(v712, v720);
																						v722 = any(&v721);
																						if v722 {
																							v725 = i6f35d93b52d7bbf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v721, a0, v693, v716);
																							v727 = bsl_r(v721, ceq_r(v725, R([vdupq_n_u32(0); 1])), v719);
																							v730 = v727;
																							break 'b161;
																						} else {
																							v730 = v719;
																							break 'b161;
																						}
																					}
																					'b167: {
																						v731 = v730;
																						v732 = bic_r(v712, v731);
																						v733 = any(&v732);
																						if v733 {
																							v735 = id51f456bff5d0bd6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v732, a0, a1, a2, v39, v429, v716);
																							v737 = bsl_r(v732, ceq_r(v735, R([vdupq_n_u32(0); 1])), v730);
																							v740 = v737;
																							break 'b167;
																						} else {
																							v740 = v730;
																							break 'b167;
																						}
																					}
																					'b173: {
																						v741 = v740;
																						v742 = bic_r(v712, v741);
																						v743 = any(&v742);
																						if v743 {
																							v745 = i28bc79a4238bcd91(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v742, a0, a1, a2, v39, v716, (-1i64 as i32));
																							v747 = bsl_r(v742, ceq_r(v745, R([vdupq_n_u32(0); 1])), v740);
																							v750 = v747;
																							break 'b173;
																						} else {
																							v750 = v740;
																							break 'b173;
																						}
																					}
																					'b183: {
																						v751 = v750;
																						v752 = and_r(v712, v751);
																						v753 = bic_r(v712, v752);
																						v754 = bic_r(v753, v699);
																						v755 = any(&v754);
																						if v755 {
																							v757 = i9f22c8934472ffee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v754, a0, a1, a2, v716, v451, a4, a5, v700);
																							v758 = bsl_r(v754, v757, v700);
																							if a3 {
																								v767 = bsl_r(v754, v757, v701);
																								v768 = orr_r(v699, v754);
																								(v761, v762, v763) = (v768, v758, v767);
																								break 'b183;
																							} else {
																								(v761, v762, v763) = (v699, v758, v701);
																								break 'b183;
																							}
																						} else {
																							(v761, v762, v763) = (v699, v700, v701);
																							break 'b183;
																						}
																					}
																					v764 = bic_r(v712, v761);
																					v765 = any(&v764);
																					if v765 {
																						v771 = v698.wrapping_add(1u32);
																						(v697, v698, v699, v700, v701) = (v764, v771, v761, v762, v763);
																						continue 'l145;
																					} else {
																						(v704, v705, v706) = (v761, v762, v763);
																						break 'b155;
																					}
																				} else {
																					(v704, v705, v706) = (v699, v700, v701);
																					break 'b155;
																				}
																			} else {
																				(v704, v705, v706) = (v699, v700, v701);
																				break 'b155;
																			}
																		}
																		v707 = bic_r(v681, v704);
																		v708 = bsl_r(v707, v693, v668);
																		(v667, v668, v669, v670, v671, v672) = (v707, v708, v693, v704, v705, v706);
																		continue 'l135;
																	}
																} else {
																	break 'b143;
																}
															} else {
																break 'b143;
															}
														}
														v675 = bic_r(v637, v670);
														v676 = bsl_r(v675, v671, v672);
														v677 = orr_r(v670, v675);
														(v661, v662, v663) = (v677, v671, v676);
														break 'b136;
													}
												} else {
													(v661, v662, v663) = (v624, v561, v623);
													break 'b136;
												}
											}
											v664 = bic_r(v625, v661);
											v665 = any(&v664);
											if v665 {
												(v776, v777, v778, v779, v780) = (v664, 0u32, v661, v662, v663);
												'l144: loop {
													'b152: {
														v781 = any(&v776);
														if v781 {
															v790 = clt_r(splat(v777 as u32), v437);
															v791 = and_r(v776, v790);
															v792 = any(&v791);
															if v792 {
																'b160: {
																	v795 = i3876fcb971efe28d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v791, a0, v429, v777);
																	v796 = ceq_r(v795, R([vdupq_n_u32(0); 1]));
																	v797 = v796;
																	v798 = bic_r(v791, v797);
																	v799 = any(&v798);
																	if v799 {
																		v802 = i3876fcb971efe28d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v798, a0, v436, v777);
																		v803 = bsl_r(v798, v802, v796);
																		v806 = v803;
																		break 'b160;
																	} else {
																		v806 = v796;
																		break 'b160;
																	}
																}
																'b166: {
																	v807 = v806;
																	v808 = bic_r(v791, v807);
																	v809 = any(&v808);
																	if v809 {
																		v811 = iff6d7ee46d88c73e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v808, a0, a1, a2, v39, v429, v777);
																		v813 = bsl_r(v808, ceq_r(v811, R([vdupq_n_u32(0); 1])), v806);
																		v816 = v813;
																		break 'b166;
																	} else {
																		v816 = v806;
																		break 'b166;
																	}
																}
																'b172: {
																	v817 = v816;
																	v818 = bic_r(v791, v817);
																	v819 = any(&v818);
																	if v819 {
																		v821 = if59d0b2ec8a67b05(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v818, a0, a1, a2, v39, v777, (-1i64 as i32));
																		v823 = bsl_r(v818, ceq_r(v821, R([vdupq_n_u32(0); 1])), v816);
																		v826 = v823;
																		break 'b172;
																	} else {
																		v826 = v816;
																		break 'b172;
																	}
																}
																'b180: {
																	v827 = v826;
																	v828 = and_r(v791, v827);
																	v829 = bic_r(v791, v828);
																	v830 = bic_r(v829, v778);
																	v831 = any(&v830);
																	if v831 {
																		v833 = i9f22c8934472ffee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v830, a0, a1, a2, splat(v777 as u32), v451, a4, a5, v779);
																		v834 = bsl_r(v830, v833, v779);
																		if a3 {
																			v843 = bsl_r(v830, v833, v780);
																			v844 = orr_r(v778, v830);
																			(v837, v838, v839) = (v844, v834, v843);
																			break 'b180;
																		} else {
																			(v837, v838, v839) = (v778, v834, v780);
																			break 'b180;
																		}
																	} else {
																		(v837, v838, v839) = (v778, v779, v780);
																		break 'b180;
																	}
																}
																v840 = bic_r(v791, v837);
																v841 = any(&v840);
																if v841 {
																	v847 = v777.wrapping_add(1u32);
																	(v776, v777, v778, v779, v780) = (v840, v847, v837, v838, v839);
																	continue 'l144;
																} else {
																	(v783, v784, v785) = (v837, v838, v839);
																	break 'b152;
																}
															} else {
																(v783, v784, v785) = (v778, v779, v780);
																break 'b152;
															}
														} else {
															(v783, v784, v785) = (v778, v779, v780);
															break 'b152;
														}
													}
													v786 = bic_r(v664, v783);
													v787 = bsl_r(v786, v784, v785);
													v59 = v787;
													break 'b5;
												}
											} else {
												v59 = v663;
												break 'b5;
											}
										}
									} else {
										v59 = v623;
										break 'b5;
									}
								} else {
									v59 = v562;
									break 'b5;
								}
							}
						} else {
							v59 = v472;
							break 'b5;
						}
					} else {
						v59 = v416;
						break 'b5;
					}
				} else {
					v59 = v327;
					break 'b5;
				}
			} else {
				v59 = v90;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `order_open_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e73e11c8aaf333c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: bool;
	let mut v15: u32;
	let mut v16: u64;
	let mut v20: u32;
	'b3: {
		v0 = k;
		v8 = (cx.fp as u64).wrapping_add(12032);
		iea38c2eeb85bb777(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v10 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 144);
		v13 = ((((v8.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v15);
		if v13 {
			v20 = 0u32;
			break 'b3;
		} else {
			v20 = 1u32;
			break 'b3;
		}
	}
	return v20;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e74f82a7f7e046d(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i5adba716f500f06f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e79575dd78e0e53(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i282790499e76a673(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

