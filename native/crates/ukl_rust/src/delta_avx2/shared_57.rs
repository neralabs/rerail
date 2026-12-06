//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5696460d6c78fb1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v396: bool;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v496: R<2>;
	let mut v497: u64;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v504: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v419: R<1>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v505: R<2>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v431: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: u64;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v243: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v563: R<2>;
	let mut v567: R<2>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v452: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v640: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v578: bool;
	let mut v643: R<2>;
	let mut v644: u64;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v641: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v652: R<2>;
	let mut v656: R<2>;
	let mut v668: bool;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v689: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v326: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v698: R<1>;
	let mut v700: R<1>;
	let mut v703: R<1>;
	let mut v751: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v626: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v766: R<2>;
	let mut v767: u64;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v775: R<2>;
	let mut v779: R<2>;
	let mut v787: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v802: bool;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v925: R<1>;
	let mut v926: u32;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v734: R<1>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: u64;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v930: bool;
	let mut v824: R<2>;
	let mut v828: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v838: u32;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: bool;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v842: bool;
	let mut v951: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v964: R<1>;
	let mut v863: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v879: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v979: R<1>;
	let mut v981: R<1>;
	let mut v984: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v1005: u32;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v920: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = i48f87df6c69c9240(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = i7a13eec70b188d60(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = i1dd250b18fc248a0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v14 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
							v145 = ceq_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v136, v145);
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b33: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = v145;
										v162 = bic_r(v156, v161);
										v163 = any(&v162);
										if v163 {
											'b47: {
												v180 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, a0, v144);
													v189 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, v181, v144);
													v193 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												}
											}
											v197 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v198 = bsl_r(v162, v197, splat(0u32 as u32));
											v166 = v198;
											break 'b33;
										} else {
											v166 = splat(0u32 as u32);
											break 'b33;
										}
									} else {
										v166 = splat(v14 as u32);
										break 'b33;
									}
								}
								'b48: {
									v167 = bsl_r(v157, splat(0u32 as u32), v166);
									v168 = lda_u64(v43, v151);
									v169 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v217 = v214;
										break 'b48;
									} else {
										v217 = v175;
										break 'b48;
									}
								}
								'b60: {
									v218 = fla((cx.fp as u64).wrapping_add(12544), 368);
									v219 = fla((cx.fp as u64).wrapping_add(24320), 368);
									v220 = (l64(a0)[first(&v151) & 7] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										id4784414766d1813(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, a1, v51, v95);
										v227 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										ic6fd2009b8a36a9f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v220, a1, v51, v95);
										v231 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v151, 368);
								iea935e9e94cf5ffc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, v218, v51, v169);
								v236 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v218);
								(v238, v239, v240, v241, v242) = (v151, v236, v150, splat(0u32 as u32), v149);
								'l66: loop {
									'b83: {
										v243 = any(&v238);
										if v243 {
											v252 = cne_r(v239, splat(4294967295u32 as u32));
											v253 = and_r(v238, v252);
											v254 = any(&v253);
											if v254 {
												'b99: {
													v257 = and_r(v253, v155);
													v258 = any(&v257);
													if v258 {
														'b108: {
															v261 = cge_r(v239, v167);
															v262 = v261;
															v263 = bic_r(v257, v262);
															v264 = any(&v263);
															if v264 {
																v274 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v263, a0, v144, v239);
																v276 = bsl_r(v263, ceq_r(v274, R([vdupq_n_u32(0); 1])), v261);
																v279 = v276;
																break 'b108;
															} else {
																v279 = v261;
																break 'b108;
															}
														}
														v280 = bsl_r(v257, v279, v136);
														v267 = v280;
														break 'b99;
													} else {
														v267 = v136;
														break 'b99;
													}
												}
												'b119: {
													v268 = v267;
													v269 = and_r(v253, v268);
													v270 = bic_r(v253, v269);
													v271 = bic_r(v270, v240);
													v272 = any(&v271);
													if v272 {
														v282 = i7f76ddb2bc4ee97e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v271, a0, a1, v51, v95, v239);
														v284 = ceq_r(v282, R([vdupq_n_u32(0); 1]));
														v285 = and_r(v271, v284);
														v286 = orr_r(v269, v285);
														v287 = bic_r(v271, v286);
														v288 = bic_r(v287, v240);
														v289 = any(&v288);
														if v289 {
															'b134: {
																v298 = cne_r(v169, splat(4294967295u32 as u32));
																v299 = v298;
																v300 = and_r(v288, v299);
																v301 = any(&v300);
																if v301 {
																	v304 = lda_u64(v43, v300);
																	v305 = ieab7073eac1e3460(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v300, a0, v304, v97, v51, v169, v95, v239, v217);
																	v307 = bsl_r(v300, ceq_r(v305, R([vdupq_n_u32(0); 1])), v298);
																	v310 = v307;
																	break 'b134;
																} else {
																	v310 = v298;
																	break 'b134;
																}
															}
															v311 = v310;
															v312 = and_r(v288, v311);
															v313 = orr_r(v286, v312);
															v314 = bic_r(v288, v313);
															v315 = bic_r(v314, v240);
															v316 = any(&v315);
															if v316 {
																v318 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v315, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
																v319 = bsl_r(v315, v318, v241);
																if a2 {
																	v322 = bsl_r(v315, v318, v242);
																	v323 = orr_r(v240, v315);
																	(v292, v293, v294) = (v323, v319, v322);
																	break 'b119;
																} else {
																	(v292, v293, v294) = (v240, v319, v242);
																	break 'b119;
																}
															} else {
																(v292, v293, v294) = (v240, v241, v242);
																break 'b119;
															}
														} else {
															(v292, v293, v294) = (v240, v241, v242);
															break 'b119;
														}
													} else {
														(v292, v293, v294) = (v240, v241, v242);
														break 'b119;
													}
												}
												v295 = bic_r(v253, v292);
												v296 = any(&v295);
												if v296 {
													v326 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v295, v218);
													(v238, v239, v240, v241, v242) = (v295, v326, v292, v293, v294);
													continue 'l66;
												} else {
													(v245, v246, v247) = (v292, v293, v294);
													break 'b83;
												}
											} else {
												(v245, v246, v247) = (v240, v241, v242);
												break 'b83;
											}
										} else {
											(v245, v246, v247) = (v240, v241, v242);
											break 'b83;
										}
									}
									v248 = bic_r(v151, v245);
									v249 = any(&v248);
									if v249 {
										'b111: {
											v330 = cne_r(v169, splat(4294967295u32 as u32));
											v331 = and_r(v248, v330);
											v332 = bic_r(v248, v330);
											v333 = any(&v331);
											if v333 {
												v336 = i1dd250b18fc248a0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v331, a0, a1, v169, a2, a3, a4, v246);
												v339 = v336;
												break 'b111;
											} else {
												v339 = splat(v14 as u32);
												break 'b111;
											}
										}
										v341 = bsl_r(v248, bsl_r(v332, v246, v339), v247);
										v342 = orr_r(v245, v248);
										(v105, v106, v107) = (v342, v341, v246);
										break 'b10;
									} else {
										(v105, v106, v107) = (v245, v247, v246);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v344 = lda_u64(v43, v108);
						v345 = add64(a0, splat64(208u64 as u64));
						v346 = i5c1d47763806c5bd(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v344, v345, v51);
						v348 = cne_r(v346, splat(4294967295u32 as u32));
						v349 = and_r(v108, v348);
						v350 = any(&v349);
						if v350 {
							v353 = fla((cx.fp as u64).wrapping_add(37376), 56);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v349, 56);
							v355 = fla((cx.fp as u64).wrapping_add(37384), 56);
							v356 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v361 = lda_u32(add64(v356, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v346)), R([vdupq_n_u32(0); 1]))), v349);
							v362 = i9c72a284999934f5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v349, v345, v346);
							v364 = cge_r(v361, v362);
							v365 = and_r(v349, v364);
							v366 = bsl_r(v365, splat(0u32 as u32), v106);
							v367 = orr_r(v105, v365);
							v368 = bic_r(v349, v367);
							v369 = any(&v368);
							if v369 {
								v378 = fla((cx.fp as u64).wrapping_add(43008), 56);
								cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), l64(v345), &v368, 56);
								v380 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
								v381 = fla((cx.fp as u64).wrapping_add(43040), 56);
								v382 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
								v387 = lda_u32(add64(v380, mul64(cat_w(add_r(v382, v346), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v368);
								v388 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v368, a0, v387);
								(v391, v392, v393, v394, v395) = (v368, v361, v367, v107, v366);
								'l28: loop {
									'b44: {
										v396 = any(&v391);
										if v396 {
											v406 = clt_r(v392, v362);
											v407 = and_r(v391, v406);
											v408 = any(&v407);
											if v408 {
												'b56: {
													v411 = i0781acebae9071d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v407, a0);
													v413 = ne64(v411, splat64(0u64 as u64));
													v414 = and_r(v407, v413);
													v415 = any(&v414);
													if v415 {
														{ let a = l64(add64(v411, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v414); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v422 = i9d1bde067620c70a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v407, a0, a1, v388, v392);
													v424 = ceq_r(v422, R([vdupq_n_u32(0); 1]));
													v425 = and_r(v407, v424);
													v426 = bic_r(v407, v425);
													v427 = bic_r(v426, v393);
													v428 = any(&v427);
													if v428 {
														v431 = lda_u64(add64(v388, splat64(600u64 as u64)), v427);
														v437 = lda_u32(add64(v388, add64(v431, cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1])))), v427);
														v438 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v427, a0, a1, v392, v437, a3, a4, v394);
														v439 = bsl_r(v427, v438, v394);
														if a2 {
															v448 = bsl_r(v427, v438, v395);
															v449 = orr_r(v393, v427);
															(v442, v443, v444) = (v449, v439, v448);
															break 'b69;
														} else {
															(v442, v443, v444) = (v393, v439, v395);
															break 'b69;
														}
													} else {
														(v442, v443, v444) = (v393, v394, v395);
														break 'b69;
													}
												}
												v445 = bic_r(v407, v442);
												v446 = any(&v445);
												if v446 {
													v452 = add_r(v392, splat(1u32 as u32));
													(v391, v392, v393, v394, v395) = (v445, v452, v442, v443, v444);
													continue 'l28;
												} else {
													(v398, v399, v400) = (v442, v443, v444);
													break 'b44;
												}
											} else {
												(v398, v399, v400) = (v393, v394, v395);
												break 'b44;
											}
										} else {
											(v398, v399, v400) = (v393, v394, v395);
											break 'b44;
										}
									}
									v401 = bic_r(v368, v398);
									v402 = bsl_r(v401, v399, v400);
									v403 = orr_r(v398, v401);
									(v372, v373, v374) = (v403, v402, v399);
									break 'b25;
								}
							} else {
								(v372, v373, v374) = (v367, v366, v107);
								break 'b25;
							}
						} else {
							(v372, v373, v374) = (v105, v106, v107);
							break 'b25;
						}
					}
					v375 = bic_r(v108, v372);
					v376 = any(&v375);
					if v376 {
						v455 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v375, 56);
						v457 = fla((cx.fp as u64).wrapping_add(37416), 56);
						v458 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v459 = cle_r(v458, splat(1u32 as u32));
						v460 = v459;
						v461 = bic_r(v375, v460);
						v462 = fla((cx.fp as u64).wrapping_add(37420), 56);
						v463 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v467 = ceq_r(orr_r(v459, ceq_r(v463, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v468 = and_r(v375, v467);
						v469 = bsl_r(v468, splat(0u32 as u32), v373);
						v470 = orr_r(v372, v468);
						v471 = bic_r(v375, v470);
						v472 = any(&v471);
						if v472 {
							'b53: {
								v475 = lda_u64(v43, v471);
								v476 = mul_r(splat(8u32 as u32), v51);
								v482 = lda_u32(add64(v475, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v483 = lda_u64(v43, v471);
								v489 = lda_u32(add64(v483, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v490 = ceq_r(v482, splat(4294967295u32 as u32));
								v491 = v490;
								v492 = bic_r(v471, v491);
								v493 = any(&v492);
								if v493 {
									'b57: {
										v496 = fla((cx.fp as u64).wrapping_add(43264), 80);
										v497 = (l64(a0)[first(&v492) & 7] as u64);
										v499 = eq64(a0, splat64(v497 as u64));
										v500 = bic_r(v492, v499);
										v501 = any(&v500);
										if v501 {
											i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, a0, v482);
											v526 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										} else {
											i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, v497, v482);
											v530 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										}
									}
									v534 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v535 = bsl_r(v492, v534, splat(0u32 as u32));
									v504 = v535;
									break 'b53;
								} else {
									v504 = splat(0u32 as u32);
									break 'b53;
								}
							}
							'b65: {
								v505 = lda_u64(v45, v471);
								v507 = lda_u32(add64(v505, v64), v471);
								v511 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v507.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v512 = bic_r(v471, v511);
								v514 = bsl_r(v512, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v515 = i83d7d5478da2e1ee(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, a0);
								v516 = v514;
								v517 = i18c445348f5aa66a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, v345, v516, v515);
								v518 = sub_r(R([vdupq_n_u32(0); 1]), v516);
								v519 = i18c445348f5aa66a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, v345, v518, v515);
								v521 = ceq_r(v489, splat(4294967295u32 as u32));
								v522 = and_r(v471, v521);
								v523 = any(&v522);
								if v523 {
									v539 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 1])));
									v540 = and_r(v522, v539);
									v541 = bsl_r(v540, splat(0u32 as u32), v469);
									v542 = orr_r(v470, v540);
									v543 = bic_r(v522, v542);
									v544 = any(&v543);
									if v544 {
										'b78: {
											v553 = fla((cx.fp as u64).wrapping_add(12800), 368);
											v554 = fla((cx.fp as u64).wrapping_add(24576), 368);
											v555 = (l64(a0)[first(&v543) & 7] as u64);
											v557 = eq64(a0, splat64(v555 as u64));
											v558 = bic_r(v543, v557);
											v559 = any(&v558);
											if v559 {
												i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, a0, v482);
												v563 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											} else {
												i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, v555, v482);
												v567 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v543, 368);
										v571 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, v553);
										(v573, v574, v575, v576, v577) = (v543, v571, v542, v374, v541);
										'l84: loop {
											'b104: {
												v578 = any(&v573);
												if v578 {
													v588 = cne_r(v574, splat(4294967295u32 as u32));
													v589 = and_r(v573, v588);
													v590 = any(&v589);
													if v590 {
														'b120: {
															v593 = i7f76ddb2bc4ee97e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v589, a0, a1, v51, v482, v574);
															v594 = ceq_r(v593, R([vdupq_n_u32(0); 1]));
															v595 = v594;
															v596 = bic_r(v589, v595);
															v597 = any(&v596);
															if v597 {
																v600 = i566cfb1ea4604640(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v596, a0, a1, v51, v574, (-1i64 as i32));
																v602 = bsl_r(v596, ceq_r(v600, R([vdupq_n_u32(0); 1])), v594);
																v605 = v602;
																break 'b120;
															} else {
																v605 = v594;
																break 'b120;
															}
														}
														'b137: {
															v606 = v605;
															v607 = and_r(v589, v606);
															v608 = bic_r(v589, v607);
															v609 = bic_r(v608, v575);
															v610 = any(&v609);
															if v610 {
																v612 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v609, a0, a1, v574, v518, a3, a4, v576);
																v613 = bsl_r(v609, v612, v576);
																if a2 {
																	v622 = bsl_r(v609, v612, v577);
																	v623 = orr_r(v575, v609);
																	(v616, v617, v618) = (v623, v613, v622);
																	break 'b137;
																} else {
																	(v616, v617, v618) = (v575, v613, v577);
																	break 'b137;
																}
															} else {
																(v616, v617, v618) = (v575, v576, v577);
																break 'b137;
															}
														}
														v619 = bic_r(v589, v616);
														v620 = any(&v619);
														if v620 {
															v626 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v619, v553);
															(v573, v574, v575, v576, v577) = (v619, v626, v616, v617, v618);
															continue 'l84;
														} else {
															(v580, v581, v582) = (v616, v617, v618);
															break 'b104;
														}
													} else {
														(v580, v581, v582) = (v575, v576, v577);
														break 'b104;
													}
												} else {
													(v580, v581, v582) = (v575, v576, v577);
													break 'b104;
												}
											}
											v583 = bic_r(v543, v580);
											v584 = bsl_r(v583, v581, v582);
											v585 = orr_r(v580, v583);
											(v547, v548, v549) = (v585, v581, v584);
											break 'b65;
										}
									} else {
										(v547, v548, v549) = (v542, v374, v541);
										break 'b65;
									}
								} else {
									(v547, v548, v549) = (v470, v374, v469);
									break 'b65;
								}
							}
							v550 = bic_r(v471, v547);
							v551 = any(&v550);
							if v551 {
								'b87: {
									v629 = i0781acebae9071d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v550, a0);
									v630 = v517;
									v631 = and_r(v550, v630);
									v632 = bic_r(v550, v630);
									v633 = any(&v631);
									if v633 {
										v636 = bic_r(v631, v521);
										v637 = any(&v636);
										if v637 {
											'b105: {
												v643 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v644 = (l64(a0)[first(&v636) & 7] as u64);
												v646 = eq64(a0, splat64(v644 as u64));
												v647 = bic_r(v636, v646);
												v648 = any(&v647);
												if v648 {
													i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v636, a0, v489);
													v652 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												} else {
													i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v636, v644, v489);
													v656 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												}
											}
											v660 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v661 = bsl_r(v636, v660, splat(0u32 as u32));
											v640 = v661;
											break 'b87;
										} else {
											v640 = splat(0u32 as u32);
											break 'b87;
										}
									} else {
										v640 = splat(v14 as u32);
										break 'b87;
									}
								}
								v641 = bsl_r(v632, v504, v640);
								(v663, v664, v665, v666, v667) = (v550, v504, v547, v548, v549);
								'l96: loop {
									'b116: {
										v668 = any(&v663);
										if v668 {
											v677 = clt_r(v664, v641);
											v678 = and_r(v663, v677);
											v679 = any(&v678);
											if v679 {
												'b131: {
													v683 = ne64(v629, splat64(0u64 as u64));
													v684 = and_r(v678, v683);
													v685 = any(&v684);
													if v685 {
														{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v684); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b131;
													} else {
														break 'b131;
													}
												}
												'b145: {
													v692 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v678, a0, v489, v664);
													v693 = ceq_r(v692, R([vdupq_n_u32(0); 1]));
													v694 = v693;
													v695 = bic_r(v678, v694);
													v696 = any(&v695);
													if v696 {
														v698 = i7f76ddb2bc4ee97e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v695, a0, a1, v51, v489, v664);
														v700 = bsl_r(v695, ceq_r(v698, R([vdupq_n_u32(0); 1])), v693);
														v703 = v700;
														break 'b145;
													} else {
														v703 = v693;
														break 'b145;
													}
												}
												'b155: {
													v704 = v703;
													v705 = bic_r(v678, v704);
													v706 = any(&v705);
													if v706 {
														v708 = i566cfb1ea4604640(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v705, a0, a1, v51, v664, (1i64 as i32));
														v710 = bsl_r(v705, ceq_r(v708, R([vdupq_n_u32(0); 1])), v703);
														v713 = v710;
														break 'b155;
													} else {
														v713 = v703;
														break 'b155;
													}
												}
												'b167: {
													v714 = v713;
													v715 = and_r(v678, v714);
													v716 = bic_r(v678, v715);
													v717 = bic_r(v716, v665);
													v718 = any(&v717);
													if v718 {
														v720 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v717, a0, a1, v664, v516, a3, a4, v666);
														v721 = bsl_r(v717, v720, v666);
														if a2 {
															v730 = bsl_r(v717, v720, v667);
															v731 = orr_r(v665, v717);
															(v724, v725, v726) = (v731, v721, v730);
															break 'b167;
														} else {
															(v724, v725, v726) = (v665, v721, v667);
															break 'b167;
														}
													} else {
														(v724, v725, v726) = (v665, v666, v667);
														break 'b167;
													}
												}
												v727 = bic_r(v678, v724);
												v728 = any(&v727);
												if v728 {
													v734 = add_r(v664, splat(1u32 as u32));
													(v663, v664, v665, v666, v667) = (v727, v734, v724, v725, v726);
													continue 'l96;
												} else {
													(v670, v671, v672) = (v724, v725, v726);
													break 'b116;
												}
											} else {
												(v670, v671, v672) = (v665, v666, v667);
												break 'b116;
											}
										} else {
											(v670, v671, v672) = (v665, v666, v667);
											break 'b116;
										}
									}
									v673 = bic_r(v550, v670);
									v674 = any(&v673);
									if v674 {
										v739 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 1])));
										v740 = and_r(v673, v739);
										v741 = bsl_r(v740, v671, v672);
										v742 = orr_r(v670, v740);
										v743 = bic_r(v673, v742);
										v744 = any(&v743);
										if v744 {
											(v749, v750) = (v743, v489);
											'l140: loop {
												'b154: {
													v751 = any(&v749);
													if v751 {
														v758 = cne_r(v750, splat(4294967295u32 as u32));
														v761 = and_r(v758, cne_r(v750, v482));
														v762 = and_r(v749, v761);
														v763 = any(&v762);
														if v763 {
															'b162: {
																v766 = fla((cx.fp as u64).wrapping_add(13312), 80);
																v767 = (l64(a0)[first(&v762) & 7] as u64);
																v769 = eq64(a0, splat64(v767 as u64));
																v770 = bic_r(v762, v769);
																v771 = any(&v770);
																if v771 {
																	i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v762, a0, v750);
																	v775 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																} else {
																	i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v762, v767, v750);
																	v779 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																}
															}
															v783 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v784 = bsl_r(v762, v783, v750);
															v785 = bic_r(v762, v742);
															(v749, v750) = (v785, v784);
															continue 'l140;
														} else {
															break 'b154;
														}
													} else {
														break 'b154;
													}
												}
												'b164: {
													v754 = ceq_r(v750, v482);
													v755 = and_r(v743, v754);
													v756 = any(&v755);
													if v756 {
														v787 = bsl_r(v755, v489, v750);
														(v796, v797, v798, v799, v800, v801) = (v755, v787, splat(v14 as u32), v742, v671, v741);
														'l163: loop {
															'b176: {
																v802 = any(&v796);
																if v802 {
																	v809 = cne_r(v797, v482);
																	v810 = and_r(v796, v809);
																	v811 = any(&v810);
																	if v811 {
																		'b182: {
																			v814 = fla((cx.fp as u64).wrapping_add(13312), 80);
																			v815 = fla((cx.fp as u64).wrapping_add(15872), 80);
																			v816 = (l64(a0)[first(&v810) & 7] as u64);
																			v818 = eq64(a0, splat64(v816 as u64));
																			v819 = bic_r(v810, v818);
																			v820 = any(&v819);
																			if v820 {
																				i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, a0, v797);
																				v824 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			} else {
																				i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, v816, v797);
																				v828 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v810, 80);
																		v833 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v834 = bsl_r(v810, v833, v798);
																		v835 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, v814);
																		(v837, v838, v839, v840, v841) = (v810, 0u32, v799, v800, v801);
																		'l186: loop {
																			'b194: {
																				v842 = any(&v837);
																				if v842 {
																					v851 = clt_r(splat(v838 as u32), v835);
																					v852 = and_r(v837, v851);
																					v853 = any(&v852);
																					if v853 {
																						'b200: {
																							v857 = ne64(v629, splat64(0u64 as u64));
																							v858 = and_r(v852, v857);
																							v859 = any(&v858);
																							if v859 {
																								{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v858); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b200;
																							} else {
																								break 'b200;
																							}
																						}
																						'b206: {
																							v866 = i34b8ecb3e1c06378(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v852, a0, v814, splat(v838 as u32));
																							v867 = ceq_r(v866, splat(4294967295u32 as u32));
																							v869 = orr_r(v867, cge_r(v866, v504));
																							v870 = v869;
																							v871 = bic_r(v852, v870);
																							v872 = any(&v871);
																							if v872 {
																								v874 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v871, a0, v834, v866);
																								v876 = bsl_r(v871, ceq_r(v874, R([vdupq_n_u32(0); 1])), v869);
																								v879 = v876;
																								break 'b206;
																							} else {
																								v879 = v869;
																								break 'b206;
																							}
																						}
																						'b212: {
																							v880 = v879;
																							v881 = bic_r(v852, v880);
																							v882 = any(&v881);
																							if v882 {
																								v884 = i7f76ddb2bc4ee97e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v881, a0, a1, v51, v482, v866);
																								v886 = bsl_r(v881, ceq_r(v884, R([vdupq_n_u32(0); 1])), v879);
																								v889 = v886;
																								break 'b212;
																							} else {
																								v889 = v879;
																								break 'b212;
																							}
																						}
																						'b220: {
																							v890 = v889;
																							v891 = bic_r(v852, v890);
																							v892 = any(&v891);
																							if v892 {
																								v894 = i566cfb1ea4604640(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v891, a0, a1, v51, v866, (-1i64 as i32));
																								v896 = bsl_r(v891, ceq_r(v894, R([vdupq_n_u32(0); 1])), v889);
																								v899 = v896;
																								break 'b220;
																							} else {
																								v899 = v889;
																								break 'b220;
																							}
																						}
																						'b227: {
																							v900 = v899;
																							v901 = and_r(v852, v900);
																							v902 = bic_r(v852, v901);
																							v903 = bic_r(v902, v839);
																							v904 = any(&v903);
																							if v904 {
																								v906 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v903, a0, a1, v866, v518, a3, a4, v840);
																								v907 = bsl_r(v903, v906, v840);
																								if a2 {
																									v916 = bsl_r(v903, v906, v841);
																									v917 = orr_r(v839, v903);
																									(v910, v911, v912) = (v917, v907, v916);
																									break 'b227;
																								} else {
																									(v910, v911, v912) = (v839, v907, v841);
																									break 'b227;
																								}
																							} else {
																								(v910, v911, v912) = (v839, v840, v841);
																								break 'b227;
																							}
																						}
																						v913 = bic_r(v852, v910);
																						v914 = any(&v913);
																						if v914 {
																							v920 = v838.wrapping_add(1u32);
																							(v837, v838, v839, v840, v841) = (v913, v920, v910, v911, v912);
																							continue 'l186;
																						} else {
																							(v844, v845, v846) = (v910, v911, v912);
																							break 'b194;
																						}
																					} else {
																						(v844, v845, v846) = (v839, v840, v841);
																						break 'b194;
																					}
																				} else {
																					(v844, v845, v846) = (v839, v840, v841);
																					break 'b194;
																				}
																			}
																			v847 = bic_r(v810, v844);
																			v848 = bsl_r(v847, v834, v797);
																			(v796, v797, v798, v799, v800, v801) = (v847, v848, v834, v844, v845, v846);
																			continue 'l163;
																		}
																	} else {
																		break 'b176;
																	}
																} else {
																	break 'b176;
																}
															}
															v804 = bic_r(v755, v799);
															v805 = bsl_r(v804, v800, v801);
															v806 = orr_r(v799, v804);
															(v790, v791, v792) = (v806, v800, v805);
															break 'b164;
														}
													} else {
														(v790, v791, v792) = (v742, v671, v741);
														break 'b164;
													}
												}
												v793 = bic_r(v743, v790);
												v794 = any(&v793);
												if v794 {
													(v925, v926, v927, v928, v929) = (v793, 0u32, v790, v791, v792);
													'l177: loop {
														'b185: {
															v930 = any(&v925);
															if v930 {
																v939 = clt_r(splat(v926 as u32), v504);
																v940 = and_r(v925, v939);
																v941 = any(&v940);
																if v941 {
																	'b191: {
																		v945 = ne64(v629, splat64(0u64 as u64));
																		v946 = and_r(v940, v945);
																		v947 = any(&v946);
																		if v947 {
																			{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v946); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b191;
																		} else {
																			break 'b191;
																		}
																	}
																	'b199: {
																		v954 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v940, a0, v482, splat(v926 as u32));
																		v955 = ceq_r(v954, R([vdupq_n_u32(0); 1]));
																		v956 = v955;
																		v957 = bic_r(v940, v956);
																		v958 = any(&v957);
																		if v958 {
																			v960 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v957, a0, v489, splat(v926 as u32));
																			v961 = bsl_r(v957, v960, v955);
																			v964 = v961;
																			break 'b199;
																		} else {
																			v964 = v955;
																			break 'b199;
																		}
																	}
																	'b205: {
																		v965 = v964;
																		v966 = bic_r(v940, v965);
																		v967 = any(&v966);
																		if v967 {
																			v969 = i7f76ddb2bc4ee97e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v966, a0, a1, v51, v482, splat(v926 as u32));
																			v971 = bsl_r(v966, ceq_r(v969, R([vdupq_n_u32(0); 1])), v964);
																			v974 = v971;
																			break 'b205;
																		} else {
																			v974 = v964;
																			break 'b205;
																		}
																	}
																	'b211: {
																		v975 = v974;
																		v976 = bic_r(v940, v975);
																		v977 = any(&v976);
																		if v977 {
																			v979 = i566cfb1ea4604640(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v976, a0, a1, v51, splat(v926 as u32), (-1i64 as i32));
																			v981 = bsl_r(v976, ceq_r(v979, R([vdupq_n_u32(0); 1])), v974);
																			v984 = v981;
																			break 'b211;
																		} else {
																			v984 = v974;
																			break 'b211;
																		}
																	}
																	'b219: {
																		v985 = v984;
																		v986 = and_r(v940, v985);
																		v987 = bic_r(v940, v986);
																		v988 = bic_r(v987, v927);
																		v989 = any(&v988);
																		if v989 {
																			v991 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v988, a0, a1, splat(v926 as u32), v518, a3, a4, v928);
																			v992 = bsl_r(v988, v991, v928);
																			if a2 {
																				v1001 = bsl_r(v988, v991, v929);
																				v1002 = orr_r(v927, v988);
																				(v995, v996, v997) = (v1002, v992, v1001);
																				break 'b219;
																			} else {
																				(v995, v996, v997) = (v927, v992, v929);
																				break 'b219;
																			}
																		} else {
																			(v995, v996, v997) = (v927, v928, v929);
																			break 'b219;
																		}
																	}
																	v998 = bic_r(v940, v995);
																	v999 = any(&v998);
																	if v999 {
																		v1005 = v926.wrapping_add(1u32);
																		(v925, v926, v927, v928, v929) = (v998, v1005, v995, v996, v997);
																		continue 'l177;
																	} else {
																		(v932, v933, v934) = (v995, v996, v997);
																		break 'b185;
																	}
																} else {
																	(v932, v933, v934) = (v927, v928, v929);
																	break 'b185;
																}
															} else {
																(v932, v933, v934) = (v927, v928, v929);
																break 'b185;
															}
														}
														v935 = bic_r(v793, v932);
														v936 = bsl_r(v935, v933, v934);
														v60 = v936;
														break 'b5;
													}
												} else {
													v60 = v792;
													break 'b5;
												}
											}
										} else {
											v60 = v741;
											break 'b5;
										}
									} else {
										v60 = v672;
										break 'b5;
									}
								}
							} else {
								v60 = v549;
								break 'b5;
							}
						} else {
							v60 = v469;
							break 'b5;
						}
					} else {
						v60 = v373;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = ifcb39385200654db(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5961127668f733c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v164: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v166: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v167: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v185: R<1>;
	let mut v192: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v194: R<1>;
	let mut v288: R<1>;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v271: bool;
	let mut v285: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a5, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a1, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i3bfbde7394f18a85(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v62, v28, a2, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a1, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i2e20f14c02440323(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v90, a0, v28, a2, a3, a4, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((cx.fp as u64).wrapping_add(11776), 368);
					v141 = fla((cx.fp as u64).wrapping_add(23552), 368);
					i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, a0, a5);
					v143 = fla((cx.fp as u64).wrapping_add(55296), 368);
					cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v32, 368);
					cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v32, 368);
					v146 = fla((cx.fp as u64).wrapping_add(12080), 368);
					{ let i = words1(iota(0)); stj_u32(v32, v48, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v148 = fla((cx.fp as u64).wrapping_add(12056), 368);
					v149 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u64(v32, orr_r(v149, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v154 = fla((cx.fp as u64).wrapping_add(12040), 368);
					{ let i = words1(iota(0)); stj_u64(v32, v51, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v156 = fla((cx.fp as u64).wrapping_add(12048), 368);
					{ let i = words1(iota(0)); stj_u64(v32, v52, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v158 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v32, v140);
					(v161, v162, v163) = (v32, v158, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v164 = any(&v161);
							if v164 {
								v170 = cne_r(v162, splat(4294967295u32 as u32));
								v171 = and_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b32: {
										v176 = cge_r(v162, v163);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v31);
										v180 = any(&v179);
										if v180 {
											(v189, v190, v191) = (v179, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v192 = any(&v189);
													if v192 {
														v199 = add_r(a1, splat(8u32 as u32));
														v202 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v189, v199), 1);
														v205 = and_r(clt_r(splat(v190 as u32), v202), v191);
														v206 = and_r(v189, v205);
														v207 = any(&v206);
														if v207 {
															'b42: {
																v212 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v190)));
																v213 = add_r(a1, splat(v212 as u32));
																v216 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v206, v213), 1);
																v218 = ceq_r(v216, splat(3u32 as u32));
																v219 = and_r(v206, v218);
																v220 = bic_r(v206, v218);
																v221 = any(&v219);
																if v221 {
																	v224 = i2e20f14c02440323(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v219, a0, v28, a2, a5, v162, v190);
																	v225 = add_r(v213, splat(4u32 as u32));
																	v228 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v219, v225), 1);
																	v231 = if26e06f39618d189(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v219, a0, v28, a2, a5, v162, and_r(R(core::array::from_fn(|r| vshlq_u32(v228.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v233 = bsl_r(v219, eq64(v224, v231), v191);
																	v236 = v233;
																	break 'b42;
																} else {
																	v236 = v191;
																	break 'b42;
																}
															}
															'b47: {
																v237 = any(&v220);
																if v237 {
																	'b48: {
																		v239 = ceq_r(v216, splat(4u32 as u32));
																		v242 = orr_r(v239, ceq_r(v216, splat(5u32 as u32)));
																		v243 = and_r(v220, v242);
																		v244 = bic_r(v220, v242);
																		v245 = any(&v243);
																		if v245 {
																			v252 = i2e20f14c02440323(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v243, a0, v28, a2, a5, v162, v190);
																			v253 = add_r(v213, splat(8u32 as u32));
																			v256 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v253), 1);
																			v257 = cat_w(v256, R([vdupq_n_u32(0); 1]));
																			v258 = add_r(v213, splat(12u32 as u32));
																			v261 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v243, v258), 1);
																			v267 = bsl_r(v243, eq64(v252, orr_r(v257, shl64(cat_w(v261, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v236);
																			v270 = v267;
																			break 'b48;
																		} else {
																			v270 = v236;
																			break 'b48;
																		}
																	}
																	v271 = any(&v244);
																	if v271 {
																		v274 = ceq_r(v216, splat(1u32 as u32));
																		v275 = and_r(v244, v274);
																		v276 = any(&v275);
																		if v276 {
																			v279 = i2e20f14c02440323(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v275, a0, v28, a2, a5, v162, v190);
																			v280 = i2e20f14c02440323(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v275, a0, v28, a2, a3, a4, v190);
																			v282 = bsl_r(v275, eq64(v279, v280), v270);
																			v248 = v282;
																			break 'b47;
																		} else {
																			v248 = v270;
																			break 'b47;
																		}
																	} else {
																		v248 = v270;
																		break 'b47;
																	}
																} else {
																	v248 = v236;
																	break 'b47;
																}
															}
															v249 = bic_r(v206, v31);
															v250 = any(&v249);
															if v250 {
																v285 = v190.wrapping_add(1u32);
																(v189, v190, v191) = (v249, v285, v248);
																continue 'l31;
															} else {
																v194 = v248;
																break 'b39;
															}
														} else {
															v194 = v191;
															break 'b39;
														}
													} else {
														v194 = v191;
														break 'b39;
													}
												}
												v195 = v194;
												v196 = and_r(v179, v195);
												v197 = bsl_r(v196, v162, v163);
												v185 = v197;
												break 'b32;
											}
										} else {
											v185 = v163;
											break 'b32;
										}
									}
									v186 = bic_r(v171, v31);
									v187 = any(&v186);
									if v187 {
										v288 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v186, v140);
										(v161, v162, v163) = (v186, v288, v185);
										continue 'l17;
									} else {
										v166 = v185;
										break 'b27;
									}
								} else {
									v166 = v163;
									break 'b27;
								}
							} else {
								v166 = v163;
								break 'b27;
							}
						}
						v167 = bsl_r(v32, v166, splat(4294967295u32 as u32));
						v37 = v167;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic59cd29dfb0c3907(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v42: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v78: bool;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v130: R<1>;
	'b5: {
		v8 = k;
		v27 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v28 = i4ada18c0469cf26e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v27);
		v29 = mul_r(v27, splat(8u32 as u32));
		v30 = sub_r(a3, v29);
		v32 = ceq_r(v30, splat(0u32 as u32));
		v33 = and_r(v8, v32);
		v34 = lo::<1, 2>(v28);
		v35 = bic_r(v8, v33);
		v36 = any(&v35);
		if v36 {
			'b8: {
				v42 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((((v42.wrapping_shr(4u32 as u32) & 15u32)) == 1u32)) {
					'b9: {
						v51 = i14bcbca13287e772(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v35, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v53 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v35, a0, v51, and_r(v29, splat(1023u32 as u32)), 8u32);
						v54 = (!0u64);
						v58 = shrv64(splat64(v54 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v30), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v60 = and_r(v58, splat64(((!255u64)) as u64));
						v61 = and_r(v53, v60);
						v62 = mvn_r(v61);
						v70 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v62, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v62)), splat64(9259542123273814144u64 as u64)), v60), splat64(0u64 as u64));
						v71 = and_r(v35, v70);
						v72 = any(&v71);
						if v72 {
							v80 = and_r(v61, splat64(71777214294589695u64 as u64));
							v84 = bsl_w(v71, add64(v80, and_r(shr64(v61, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v61);
							v85 = and_r(v84, splat64(281470681808895u64 as u64));
							v89 = bsl_w(v71, add64(v85, and_r(shr64(v84, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v61);
							v90 = and_r(v89, splat64(4294967295u64 as u64));
							v96 = bsl_r(v71, (lo::<1, 2>(add64(v28, bsl_w(v71, add64(v90, shr64(v89, (32u64 as u32) % 64)), v61)))), v34);
							v97 = orr_r(v33, v71);
							(v100, v101) = (v97, v96);
							break 'b9;
						} else {
							(v100, v101) = (v33, v34);
							break 'b9;
						}
					}
					v102 = bic_r(v35, v100);
					(v75, v76, v77) = (v102, v100, v101);
					break 'b8;
				} else {
					(v75, v76, v77) = (v35, v33, v34);
					break 'b8;
				}
			}
			v78 = any(&v75);
			if v78 {
				v104 = add_r(v29, splat(1u32 as u32));
				(v107, v108, v109) = (v75, v104, v28);
				'l12: loop {
					'b17: {
						v110 = any(&v107);
						if v110 {
							v118 = cle_r(v108, a3);
							v119 = and_r(v107, v118);
							v120 = any(&v119);
							if v120 {
								v123 = i98d51e15013b13fb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, 1u32, v108);
								v125 = bsl_w(v119, add64(v109, v123), v109);
								v126 = bic_r(v119, v76);
								v127 = any(&v126);
								if v127 {
									v130 = add_r(v108, splat(1u32 as u32));
									(v107, v108, v109) = (v126, v130, v125);
									continue 'l12;
								} else {
									v112 = v125;
									break 'b17;
								}
							} else {
								v112 = v109;
								break 'b17;
							}
						} else {
							v112 = v109;
							break 'b17;
						}
					}
					v113 = bic_r(v75, v76);
					v115 = bsl_r(v113, (lo::<1, 2>(v112)), v77);
					v48 = v115;
					break 'b5;
				}
			} else {
				v48 = v77;
				break 'b5;
			}
		} else {
			v48 = v34;
			break 'b5;
		}
	}
	return v48;
}

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5d27441df188845(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v88: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v127: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64).wrapping_add(6656);
		v20 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v30 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
		core::ptr::copy((v32 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v30 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		core::ptr::copy((v46 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64).wrapping_add(6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v61, splat(v64 as u32));
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = icb3c9e06de8c1b7d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v96, splat(v102 as u32));
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (cx.fp as u64).wrapping_add(7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = icb3c9e06de8c1b7d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					sta_u32(a4, v140, splat(v144 as u32));
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = icb3c9e06de8c1b7d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (cx.fp as u64).wrapping_add(7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = icb3c9e06de8c1b7d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5dcd45ae7abde8c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i402fdf32d14291f3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = i00eaa40b6efb4fd8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5f9183dacf738e1(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6216e9fa999b2d4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i6e8a707a930a5f49(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6743022cfb9bac3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words1(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c39ed07da2213b(cx: Cx) {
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
	ifa5d4ca05a02fb38(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c53b247648f0ca(cx: Cx) {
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
	ida04b910a3fe404a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6d2796a7f8b8623(cx: Cx) {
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
	i00cc46f7971048c3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6f759dec7175b97(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

