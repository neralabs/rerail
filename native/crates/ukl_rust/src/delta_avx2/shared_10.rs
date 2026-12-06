//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18a6b4e6c37e14d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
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
			v50 = lda_u32_o(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = idebbd5fad8a1e61e(cx, fp.wrapping_add(37376), v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32_o(add64(v62, v64), v55);
					v70 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32_o(add64(v75, v64), v71);
							v79 = and_r(R([{ let r = 0usize; vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32_o(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32_o(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = i9a4f1d9cdef57dc8(cx, fp.wrapping_add(37376), v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(37376), v71, v96, v97, v51);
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
										v123 = ia460fb220abe905c(cx, fp.wrapping_add(37376), v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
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
							v133 = lda_u32_o(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32_o(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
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
												v180 = fla((fp as u64).wrapping_add(43264), 80);
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													icf935a467d784e4e(cx, fp.wrapping_add(46592), v162, a0, v144);
													v189 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													i835d92126de305a2(cx, fp.wrapping_add(46592), v162, v181, v144);
													v193 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												}
											}
											v197 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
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
									v169 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(37376), v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32_o(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32_o(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32_o(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v177);
										v214 = bsl_r(v177, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v175);
										v217 = v214;
										break 'b48;
									} else {
										v217 = v175;
										break 'b48;
									}
								}
								'b60: {
									v218 = fla((fp as u64).wrapping_add(12544), 368);
									v219 = fla((fp as u64).wrapping_add(24320), 368);
									v220 = (l64(a0)[first(&v151) & 7] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										i273f99fc1a6d2169(cx, fp.wrapping_add(37376), v151, a0, a1, v51, v95);
										v227 = fla((fp as u64).wrapping_add(72192), 368);
										cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										i5fd5648a38a2d43d(cx, fp.wrapping_add(37376), v151, v220, a1, v51, v95);
										v231 = fla((fp as u64).wrapping_add(72192), 368);
										cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v151, 368);
								i947a7349a76e4057(cx, fp.wrapping_add(37376), v151, a0, v218, v51, v169);
								v236 = id2759e3051c36eeb(cx, fp.wrapping_add(37376), v151, v218);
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
																v274 = i0fdbe19bdcc4f880(cx, fp.wrapping_add(37376), v263, a0, v144, v239);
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
														v282 = i68382237c05cc455(cx, fp.wrapping_add(37376), v271, a0, a1, v51, v95, v239);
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
																	v305 = i2ab8cb39339cc92b(cx, fp.wrapping_add(37376), v300, a0, v304, v97, v51, v169, v95, v239, v217);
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
																v318 = i59d90790dfbd1141(cx, fp.wrapping_add(37376), v315, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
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
													v326 = id2759e3051c36eeb(cx, fp.wrapping_add(37376), v295, v218);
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
												v336 = ia460fb220abe905c(cx, fp.wrapping_add(37376), v331, a0, a1, v169, a2, a3, a4, v246);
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
						v346 = i06eb4fff08c6e271(cx, fp.wrapping_add(37376), v108, v344, v345, v51);
						v348 = cne_r(v346, splat(4294967295u32 as u32));
						v349 = and_r(v108, v348);
						v350 = any(&v349);
						if v350 {
							v353 = fla((fp as u64).wrapping_add(37376), 56);
							cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v349, 56);
							v355 = fla((fp as u64).wrapping_add(37384), 56);
							v356 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v361 = lda_u32_o(add64(v356, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v346)), R([vdupq_n_u32(0); 1]))), v349);
							v362 = i2173fd8670a20b58(cx, fp.wrapping_add(37376), v349, v345, v346);
							v364 = cge_r(v361, v362);
							v365 = and_r(v349, v364);
							v366 = bsl_r(v365, splat(0u32 as u32), v106);
							v367 = orr_r(v105, v365);
							v368 = bic_r(v349, v367);
							v369 = any(&v368);
							if v369 {
								v378 = fla((fp as u64).wrapping_add(43008), 56);
								cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v345), &v368, 56);
								v380 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
								v381 = fla((fp as u64).wrapping_add(43040), 56);
								v382 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
								v387 = lda_u32_o(add64(v380, mul64(cat_w(add_r(v382, v346), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v368);
								v388 = i1a9b9e697edaab4d(cx, fp.wrapping_add(45568), v368, a0, v387);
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
													v411 = i7078b09201ec8cd3(cx, fp.wrapping_add(37376), v407, a0);
													v413 = ne64(v411, splat64(0u64 as u64));
													v414 = and_r(v407, v413);
													v415 = any(&v414);
													if v415 {
														{ let mut b = bits(&v414); if b != 0 { let a = l64(add64(v411, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v422 = ie2d867a80398de51(cx, fp.wrapping_add(37376), v407, a0, a1, v388, v392);
													v424 = ceq_r(v422, R([vdupq_n_u32(0); 1]));
													v425 = and_r(v407, v424);
													v426 = bic_r(v407, v425);
													v427 = bic_r(v426, v393);
													v428 = any(&v427);
													if v428 {
														v431 = lda_u64(add64(v388, splat64(600u64 as u64)), v427);
														v437 = lda_u32(add64(v388, add64(v431, cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1])))), v427);
														v438 = i59d90790dfbd1141(cx, fp.wrapping_add(37376), v427, a0, a1, v392, v437, a3, a4, v394);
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
						v455 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v375, 56);
						v457 = fla((fp as u64).wrapping_add(37416), 56);
						v458 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v459 = cle_r(v458, splat(1u32 as u32));
						v460 = v459;
						v461 = bic_r(v375, v460);
						v462 = fla((fp as u64).wrapping_add(37420), 56);
						v463 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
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
								v482 = lda_u32_o(add64(v475, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v483 = lda_u64(v43, v471);
								v489 = lda_u32_o(add64(v483, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v490 = ceq_r(v482, splat(4294967295u32 as u32));
								v491 = v490;
								v492 = bic_r(v471, v491);
								v493 = any(&v492);
								if v493 {
									'b57: {
										v496 = fla((fp as u64).wrapping_add(43264), 80);
										v497 = (l64(a0)[first(&v492) & 7] as u64);
										v499 = eq64(a0, splat64(v497 as u64));
										v500 = bic_r(v492, v499);
										v501 = any(&v500);
										if v501 {
											icf935a467d784e4e(cx, fp.wrapping_add(46592), v492, a0, v482);
											v526 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										} else {
											i835d92126de305a2(cx, fp.wrapping_add(46592), v492, v497, v482);
											v530 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										}
									}
									v534 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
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
								v507 = lda_u32_o(add64(v505, v64), v471);
								v511 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v507.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
								v512 = bic_r(v471, v511);
								v514 = bsl_r(v512, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v515 = i2b1da9264463a641(cx, fp.wrapping_add(37376), v471, a0);
								v516 = v514;
								v517 = i25fcabe879bd3b33(cx, fp.wrapping_add(37376), v471, v345, v516, v515);
								v518 = sub_r(R([vdupq_n_u32(0); 1]), v516);
								v519 = i25fcabe879bd3b33(cx, fp.wrapping_add(37376), v471, v345, v518, v515);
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
											v553 = fla((fp as u64).wrapping_add(12800), 368);
											v554 = fla((fp as u64).wrapping_add(24576), 368);
											v555 = (l64(a0)[first(&v543) & 7] as u64);
											v557 = eq64(a0, splat64(v555 as u64));
											v558 = bic_r(v543, v557);
											v559 = any(&v558);
											if v559 {
												i12b1d164e3362e19(cx, fp.wrapping_add(37376), v543, a0, v482);
												v563 = fla((fp as u64).wrapping_add(55296), 368);
												cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											} else {
												i2038aa69780055a3(cx, fp.wrapping_add(37376), v543, v555, v482);
												v567 = fla((fp as u64).wrapping_add(55296), 368);
												cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											}
										}
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v543, 368);
										v571 = id2759e3051c36eeb(cx, fp.wrapping_add(37376), v543, v553);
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
															v593 = i68382237c05cc455(cx, fp.wrapping_add(37376), v589, a0, a1, v51, v482, v574);
															v594 = ceq_r(v593, R([vdupq_n_u32(0); 1]));
															v595 = v594;
															v596 = bic_r(v589, v595);
															v597 = any(&v596);
															if v597 {
																v600 = if6168a0b8e9c2cc8(cx, fp.wrapping_add(37376), v596, a0, a1, v51, v574, (-1i64 as i32));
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
																v612 = i59d90790dfbd1141(cx, fp.wrapping_add(37376), v609, a0, a1, v574, v518, a3, a4, v576);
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
															v626 = id2759e3051c36eeb(cx, fp.wrapping_add(37376), v619, v553);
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
									v629 = i7078b09201ec8cd3(cx, fp.wrapping_add(37376), v550, a0);
									v630 = v517;
									v631 = and_r(v550, v630);
									v632 = bic_r(v550, v630);
									v633 = any(&v631);
									if v633 {
										v636 = bic_r(v631, v521);
										v637 = any(&v636);
										if v637 {
											'b105: {
												v643 = fla((fp as u64).wrapping_add(43264), 80);
												v644 = (l64(a0)[first(&v636) & 7] as u64);
												v646 = eq64(a0, splat64(v644 as u64));
												v647 = bic_r(v636, v646);
												v648 = any(&v647);
												if v648 {
													icf935a467d784e4e(cx, fp.wrapping_add(46592), v636, a0, v489);
													v652 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												} else {
													i835d92126de305a2(cx, fp.wrapping_add(46592), v636, v644, v489);
													v656 = fla((fp as u64).wrapping_add(55296), 80);
													cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												}
											}
											v660 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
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
														{ let mut b = bits(&v684); if b != 0 { let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
														break 'b131;
													} else {
														break 'b131;
													}
												}
												'b145: {
													v692 = i0fdbe19bdcc4f880(cx, fp.wrapping_add(37376), v678, a0, v489, v664);
													v693 = ceq_r(v692, R([vdupq_n_u32(0); 1]));
													v694 = v693;
													v695 = bic_r(v678, v694);
													v696 = any(&v695);
													if v696 {
														v698 = i68382237c05cc455(cx, fp.wrapping_add(37376), v695, a0, a1, v51, v489, v664);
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
														v708 = if6168a0b8e9c2cc8(cx, fp.wrapping_add(37376), v705, a0, a1, v51, v664, (1i64 as i32));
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
														v720 = i59d90790dfbd1141(cx, fp.wrapping_add(37376), v717, a0, a1, v664, v516, a3, a4, v666);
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
																v766 = fla((fp as u64).wrapping_add(13312), 80);
																v767 = (l64(a0)[first(&v762) & 7] as u64);
																v769 = eq64(a0, splat64(v767 as u64));
																v770 = bic_r(v762, v769);
																v771 = any(&v770);
																if v771 {
																	icf935a467d784e4e(cx, fp.wrapping_add(37376), v762, a0, v750);
																	v775 = fla((fp as u64).wrapping_add(46080), 80);
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																} else {
																	i835d92126de305a2(cx, fp.wrapping_add(37376), v762, v767, v750);
																	v779 = fla((fp as u64).wrapping_add(46080), 80);
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																}
															}
															v783 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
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
																			v814 = fla((fp as u64).wrapping_add(13312), 80);
																			v815 = fla((fp as u64).wrapping_add(15872), 80);
																			v816 = (l64(a0)[first(&v810) & 7] as u64);
																			v818 = eq64(a0, splat64(v816 as u64));
																			v819 = bic_r(v810, v818);
																			v820 = any(&v819);
																			if v820 {
																				icf935a467d784e4e(cx, fp.wrapping_add(37376), v810, a0, v797);
																				v824 = fla((fp as u64).wrapping_add(46080), 80);
																				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			} else {
																				i835d92126de305a2(cx, fp.wrapping_add(37376), v810, v816, v797);
																				v828 = fla((fp as u64).wrapping_add(46080), 80);
																				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			}
																		}
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v810, 80);
																		v833 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v834 = bsl_r(v810, v833, v798);
																		v835 = i139457cbe751d7ee(cx, fp.wrapping_add(37376), v810, v814);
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
																								{ let mut b = bits(&v858); if b != 0 { let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																								break 'b200;
																							} else {
																								break 'b200;
																							}
																						}
																						'b206: {
																							v866 = ica612cb901535735(cx, fp.wrapping_add(37376), v852, a0, v814, splat(v838 as u32));
																							v867 = ceq_r(v866, splat(4294967295u32 as u32));
																							v869 = orr_r(v867, cge_r(v866, v504));
																							v870 = v869;
																							v871 = bic_r(v852, v870);
																							v872 = any(&v871);
																							if v872 {
																								v874 = i0fdbe19bdcc4f880(cx, fp.wrapping_add(37376), v871, a0, v834, v866);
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
																								v884 = i68382237c05cc455(cx, fp.wrapping_add(37376), v881, a0, a1, v51, v482, v866);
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
																								v894 = if6168a0b8e9c2cc8(cx, fp.wrapping_add(37376), v891, a0, a1, v51, v866, (-1i64 as i32));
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
																								v906 = i59d90790dfbd1141(cx, fp.wrapping_add(37376), v903, a0, a1, v866, v518, a3, a4, v840);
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
																			{ let mut b = bits(&v946); if b != 0 { let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b191;
																		} else {
																			break 'b191;
																		}
																	}
																	'b199: {
																		v954 = i0fdbe19bdcc4f880(cx, fp.wrapping_add(37376), v940, a0, v482, splat(v926 as u32));
																		v955 = ceq_r(v954, R([vdupq_n_u32(0); 1]));
																		v956 = v955;
																		v957 = bic_r(v940, v956);
																		v958 = any(&v957);
																		if v958 {
																			v960 = i0fdbe19bdcc4f880(cx, fp.wrapping_add(37376), v957, a0, v489, splat(v926 as u32));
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
																			v969 = i68382237c05cc455(cx, fp.wrapping_add(37376), v966, a0, a1, v51, v482, splat(v926 as u32));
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
																			v979 = if6168a0b8e9c2cc8(cx, fp.wrapping_add(37376), v976, a0, a1, v51, splat(v926 as u32), (-1i64 as i32));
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
																			v991 = i59d90790dfbd1141(cx, fp.wrapping_add(37376), v988, a0, a1, splat(v926 as u32), v518, a3, a4, v928);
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
			v58 = i2d425c225beeed5a(cx, fp.wrapping_add(0), v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18b7009f054b063c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: bool;
	let mut v128: u64;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u64;
	let mut v139: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(21504), v15);
	v61 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i1589d6829c219f01(cx, fp.wrapping_add(21504), v15, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i31c96e1c255d59d3(cx, fp.wrapping_add(21504), v15, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v15, v105);
			v107 = bic_r(v15, v106);
			v108 = any(&v107);
			if v108 {
				v111 = cne_r(v98, splat(0u32 as u32));
				v112 = and_r(v107, v111);
				v113 = orr_r(v106, v112);
				v114 = bic_r(v107, v113);
				v115 = any(&v114);
				if v115 {
					'b14: {
						v119 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v120 = i3da52405010071fc(cx, fp.wrapping_add(21504), v114, v58, v119);
						v121 = (((v75 as u64)) as *const u64).read_unaligned();
						v122 = v120.wrapping_add(336u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						v124 = (v123 == 0u64);
						if v124 {
							v128 = (((v120.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v129 = (v128 == v121);
							v132 = v129;
							break 'b14;
						} else {
							v132 = v124;
							break 'b14;
						}
					}
					'b17: {
						(((v120.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v135 = v120.wrapping_add(344u64);
						if v132 {
							v139 = 1u32;
							break 'b17;
						} else {
							v139 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v135 as u64)) as *mut u64).write_unaligned(((v139 as u64)));
						if ((!v132)) {
							(((v120.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v122 as u64)) as *mut u64).write_unaligned(1u64);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1960afc58d6632c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: i64;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v128: u32;
	v3 = k;
	v19 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v3, 288);
	(v22, v23, v24, v25) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v37 = add64(v19, splat64(12u64 as u64));
				v39 = mul64(cat_w(v24, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v40 = add64(v37, v39);
				v41 = lda_u32(v40, v22);
				v43 = cge_r(v23, v41);
				v44 = and_r(v22, v43);
				v45 = any(&v44);
				if v45 {
					v48 = lda_u32(v40, v44);
					v51 = lda_u32(add64(add64(v19, splat64(24u64 as u64)), v39), v44);
					v54 = bsl_r(v44, add_r(v25, mul_r(v48, v51)), v25);
					v55 = lda_u32(v40, v44);
					v57 = bsl_r(v44, sub_r(v23, v55), v23);
					v59 = bsl_r(v44, add_r(v24, splat(1u32 as u32)), v24);
					(v22, v23, v24, v25) = (v44, v57, v59, v54);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v28 = add64(v19, splat64(24u64 as u64));
		v30 = mul64(cat_w(v24, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v31 = add64(v28, v30);
		v32 = lda_u32(v31, v3);
		v34 = add_r(v25, mul_r(v23, v32));
		v35 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v62, v63, v64, v65) = (v3, 0u32, splat64((9223372036854775807i64 as i64) as u64), splat64(v35 as u64));
		'l7: loop {
			'b12: {
				v66 = any(&v62);
				if v66 {
					v93 = lda_u32(v31, v62);
					v95 = clt_r(splat(v63 as u32), v93);
					v96 = and_r(v62, v95);
					v97 = any(&v96);
					if v97 {
						v100 = lda_u64(a1, v96);
						v101 = add64(a1, splat64(16u64 as u64));
						v102 = lda_u32(v101, v96);
						v104 = mul_r(splat(16u32 as u32), add_r(v34, splat(v63 as u32)));
						v108 = lda_u64(add64(v100, cat_w(add_r(v102, v104), R([vdupq_n_u32(0); 1]))), v96);
						v109 = lda_u64(a1, v96);
						v110 = lda_u32(v101, v96);
						v115 = lda_u64(add64(v109, cat_w(add_r(add_r(v110, v104), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
						v117 = lt64s(v108, v64);
						v118 = bic_r(v96, v117);
						v120 = bsl_w(v96, bsl_w(v118, v64, v108), v64);
						v122 = lt64s(v65, v115);
						v123 = bic_r(v96, v122);
						v125 = bsl_w(v96, bsl_w(v123, v65, v115), v65);
						if v97 {
							v128 = v63.wrapping_add(1u32);
							(v62, v63, v64, v65) = (v96, v128, v120, v125);
							continue 'l7;
						} else {
							(v68, v69) = (v120, v125);
							break 'b12;
						}
					} else {
						(v68, v69) = (v64, v65);
						break 'b12;
					}
				} else {
					(v68, v69) = (v64, v65);
					break 'b12;
				}
			}
			v71 = lda_u32_o(add64(v19, v30), v3);
			v72 = add_r(v71, splat(120u32 as u32));
			v75 = cat_w(and_r(v72, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v78 = lda_u32_o(add64(a0, cat_w(v72, R([vdupq_n_u32(0); 1]))), v3);
			v82 = lo::<1, 2>(add64(v75, mul64(sx64(v78), splat64((8i64 as i64) as u64))));
			v84 = add_r(v82, mul_r(splat(16u32 as u32), v23));
			sta_u64_o(add64(a0, cat_w(v84, R([vdupq_n_u32(0); 1]))), v3, v68);
			sta_u64_o(add64(a0, cat_w(add_r(v84, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3, v69);
			return ;
		}
	}
}

/// `shape_ix_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i196683cd53f3f2cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v27: u8;
	let mut v30: bool;
	let mut v34: u32;
	v0 = k;
	v12 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
	v16 = (((a0.wrapping_add(((v12.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v16)) {
		v19 = 0u32;
		'l3: loop {
			v22 = a2.wrapping_add((((v19 as u64)).wrapping_mul(4u64)));
			v27 = (((a0.wrapping_add(((v12.wrapping_add(8u32).wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
			(((v22 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
			v30 = any(&v0);
			if v30 {
				v34 = v19.wrapping_add(1u32);
				if v30 {
					if ((v34 < v16)) {
						v19 = v34;
						continue 'l3;
					} else {
						return v16;
					}
				} else {
					return v16;
				}
			} else {
				return v16;
			}
		}
	} else {
		return v16;
	}
}

/// `merge_ranges_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19a4d134e5529b6b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i46e2a48bed20cd3a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

