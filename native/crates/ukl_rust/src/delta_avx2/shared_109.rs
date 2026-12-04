//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca6791cd25d2795(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v26: R<1>;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v69: bool;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v118: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v173: R<2>;
	let mut v177: u64;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v266: bool;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: bool;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v275: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v329: bool;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v289: R<1>;
	let mut v294: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v388: bool;
	let mut v314: R<1>;
	let mut v358: u64;
	let mut v359: u32;
	let mut v360: u32;
	let mut v361: u32;
	let mut v362: bool;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v397: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v431: bool;
	let mut v323: R<1>;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v383: R<1>;
	let mut v419: R<1>;
	let mut v466: u64;
	let mut v467: u32;
	let mut v468: u32;
	let mut v469: u32;
	let mut v470: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v619: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v492: bool;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v641: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v615: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v657: R<1>;
	let mut v660: R<1>;
	let mut v664: R<1>;
	let mut v668: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v676: R<1>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<2>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v1027: R<2>;
	let mut v1028: u64;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v707: u64;
	let mut v708: u32;
	let mut v709: u32;
	let mut v710: u32;
	let mut v711: bool;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v1069: R<2>;
	let mut v1071: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: bool;
	let mut v581: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v592: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v737: bool;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v1079: R<2>;
	let mut v598: u64;
	let mut v599: u32;
	let mut v600: u32;
	let mut v601: u32;
	let mut v602: u32;
	let mut v603: bool;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v611: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v1024: R<1>;
	let mut v608: R<1>;
	let mut v745: R<1>;
	let mut v750: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v785: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: bool;
	let mut v797: R<2>;
	let mut v798: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v814: bool;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v842: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v816: R<1>;
	let mut v1020: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v858: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: bool;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v869: R<1>;
	let mut v873: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v905: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v906: bool;
	let mut v984: bool;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: bool;
	let mut v986: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v925: R<1>;
	let mut v997: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v931: u64;
	let mut v932: u32;
	let mut v933: u32;
	let mut v934: u32;
	let mut v935: u32;
	let mut v936: bool;
	let mut v937: R<1>;
	let mut v940: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v1008: R<1>;
	let mut v1013: R<2>;
	let mut v1014: R<1>;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v961: R<1>;
	let mut v969: R<1>;
	let mut v970: bool;
	let mut v973: R<1>;
	v26 = k;
	v56 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v69 = false;
	v83 = (l64(a3)[first(&v26)] as u64);
	v85 = eq64(a3, splat64(v83 as u64));
	v86 = bic_r(v26, v85);
	v87 = any(&v86);
	if v87 {
		v89 = (cx.fp as u64 + 7936);
		v90 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v92 = (cx.fp as u64 + 60928);
		{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v90 as u64) as *mut u8, 176); }
		{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v26)] as *const u8, (v89 as u64) as *mut u8, 176); }
		v95 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
		v97 = ceq_r(v95, splat(4294967295u32 as u32));
		v98 = and_r(v26, v97);
		v99 = bic_r(v26, v98);
		v100 = any(&v99);
		if v100 {
			'b7: {
				v104 = (words1(v95)[first(&v99)] as u32);
				v105 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v99, a5, a3, v104);
				v107 = lda_u32(add64(a3, splat64(12u64 as u64)), v99);
				v112 = bsl_w(v99, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v95, v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v114 = lda_u32(add64(a3, splat64(16u64 as u64)), v99);
				v118 = bsl_w(v99, add64(splat64(a2 as u64), cat_w(mul_r(v95, v114), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v124 = mul64(cat_w(mul_r(v95, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v126 = bsl_w(v99, add64(splat64(a4 as u64), v124), splat64(a4 as u64));
				v128 = bsl_w(v99, add64(splat64(a5 as u64), v124), splat64(a5 as u64));
				v131 = add_r(mul_r(sub_r(splat(a27 as u32), v105), splat(8u32 as u32)), a28);
				v132 = lda_u32(a3, v99);
				v137 = lda_u32(add64(v126, mul64(cat_w(add_r(splat(0u32 as u32), v132), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
				v138 = cge_r(v131, v137);
				v139 = v138;
				v140 = bic_r(v99, v139);
				v141 = any(&v140);
				if v141 {
					v145 = lda_u32(add64(v128, splat64(360u64 as u64)), v140);
					v146 = cne_r(v145, splat(0u32 as u32));
					v147 = v146;
					v148 = bic_r(v140, v147);
					v150 = lda_u32(add64(v128, splat64(364u64 as u64)), v148);
					v153 = bsl_r(v140, orr_r(v146, cne_r(v150, splat(0u32 as u32))), v138);
					v156 = v153;
					break 'b7;
				} else {
					v156 = v138;
					break 'b7;
				}
			}
			v157 = v156;
			v158 = and_r(v99, v157);
			v159 = orr_r(v98, v158);
			v160 = bic_r(v99, v159);
			v161 = any(&v160);
			if v161 {
				'b12: {
					v163 = fla(cx.fp as u64 + 19968, 216);
					v164 = fla(cx.fp as u64 + 26880, 216);
					v165 = (l64(v118)[first(&v160)] as u64);
					v167 = eq64(v118, splat64(v165 as u64));
					v168 = bic_r(v160, v167);
					v169 = any(&v168);
					if v169 {
						i862537cc68cb9a89(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, splat64(v89 as u64), v118);
						v173 = fla(cx.fp as u64 + 58880, 216);
						cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v160, 216);
						break 'b12;
					} else {
						i79d6097bbbc7b6ed(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v89, v165);
						v177 = (cx.fp as u64 + 58880);
						cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v177 as u64); 8], &v160, 216);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v160, 216);
				v182 = lda_u32(add64(v112, splat64(44u64 as u64)), v160);
				v183 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v89, v182);
				v184 = if4db0f213e6a9bad(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, splat64(v89 as u64), v118);
				v186 = lda_u32(add64(v183, splat64(488u64 as u64)), v160);
				v187 = add64(v183, splat64(504u64 as u64));
				v188 = lda_u32(v187, v160);
				(v190, v191, v192) = (v160, splat(0u32 as u32), splat(v57 as u32));
				'l13: loop {
					'b18: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, v184);
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b25: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = lda_u32(add64(v183, cat_w(v202, R([vdupq_n_u32(0); 1]))), v197);
									v209 = lda_u32(add64(v183, cat_w(add_r(v202, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v197);
									v213 = lda_u32(add64(v183, cat_w(add_r(v202, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v197);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b29: {
											v226 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), v205)), R([vdupq_n_u32(0); 1]))), v218);
											v230 = lda_u32(add64(v183, cat_w(add_r(v226, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v218);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (l64(v183)[first(&v233)] as u64);
												v251 = (words1(v226)[first(&v233)] as u32);
												v252 = ia42fbeb918715b69(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v233, v250, v251);
												v253 = bsl_r(v233, splat(if v252 { u32::MAX } else { 0 }), v231);
												v256 = v253;
												break 'b29;
											} else {
												v256 = v231;
												break 'b29;
											}
										}
										v257 = bsl_r(v218, v256, splat(if false { u32::MAX } else { 0 }));
										v237 = v257;
										break 'b25;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v240 = add64(v183, cat_w(add_r(v202, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								sta_u32(v240, v197, v245);
								v247 = bic_r(v197, v159);
								v248 = any(&v247);
								if v248 {
									v260 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v260, v245);
									continue 'l13;
								} else {
									(v263, v264, v265) = (v160, splat(0u32 as u32), splat(v57 as u32));
									break 'b18;
								}
							} else {
								(v263, v264, v265) = (v160, splat(0u32 as u32), splat(v57 as u32));
								break 'b18;
							}
						} else {
							(v263, v264, v265) = (v160, splat(0u32 as u32), splat(v57 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v266 = any(&v263);
							if v266 {
								v269 = clt_r(v264, v184);
								v270 = and_r(v263, v269);
								v271 = any(&v270);
								if v271 {
									'b36: {
										v275 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v264));
										v278 = add64(v183, cat_w(add_r(v275, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
										v279 = lda_u32(v278, v270);
										v281 = cne_r(and_r(v279, splat(1u32 as u32)), splat(0u32 as u32));
										v282 = v281;
										v283 = and_r(v270, v282);
										v284 = any(&v283);
										if v284 {
											v289 = lda_u32(add64(v183, cat_w(v275, R([vdupq_n_u32(0); 1]))), v283);
											v294 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), v289)), R([vdupq_n_u32(0); 1]))), v283);
											v298 = lda_u32(add64(v183, cat_w(add_r(v294, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v283);
											v299 = bsl_r(v283, v298, v265);
											v300 = (l64(v183)[first(&v283)] as u64);
											v301 = (words1(v184)[first(&v283)] as u32);
											v302 = (words1(v186)[first(&v283)] as u32);
											v303 = (words1(v299)[first(&v283)] as u32);
											v304 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v283, v300, v301, v302, v303, v303);
											v305 = bsl_r(v283, splat(if v304 { u32::MAX } else { 0 }), v281);
											(v308, v309) = (v305, v299);
											break 'b36;
										} else {
											(v308, v309) = (v281, v265);
											break 'b36;
										}
									}
									'b46: {
										v310 = v308;
										v311 = and_r(v270, v310);
										v312 = any(&v311);
										if v312 {
											v314 = lda_u32(v278, v311);
											sta_u32(v278, v311, orr_r(v314, splat(2u32 as u32)));
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v319 = bic_r(v270, v159);
									v320 = any(&v319);
									if v320 {
										v323 = bsl_r(v319, add_r(v264, splat(1u32 as u32)), v264);
										(v263, v264, v265) = (v319, v323, v309);
										continue 'l18;
									} else {
										(v326, v327, v328) = (v160, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v326, v327, v328) = (v160, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v326, v327, v328) = (v160, splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v329 = any(&v326);
								if v329 {
									v332 = clt_r(v327, v184);
									v333 = and_r(v326, v332);
									v334 = any(&v333);
									if v334 {
										'b47: {
											v338 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v327));
											v342 = lda_u32(add64(v183, cat_w(add_r(v338, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v333);
											v343 = ceq_r(v342, splat(0u32 as u32));
											v344 = v343;
											v345 = and_r(v333, v344);
											v349 = lda_u32(add64(v183, cat_w(add_r(v338, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v345);
											v352 = bsl_r(v333, and_r(v343, cgt_r(v349, splat(0u32 as u32))), v328);
											v353 = v352;
											v354 = and_r(v333, v353);
											v355 = any(&v354);
											if v355 {
												v358 = (l64(v183)[first(&v354)] as u64);
												v359 = (words1(v184)[first(&v354)] as u32);
												v360 = (words1(v186)[first(&v354)] as u32);
												v361 = (words1(v327)[first(&v354)] as u32);
												v362 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v354, v358, v359, v360, v361);
												v363 = bsl_r(v354, splat(if v362 { u32::MAX } else { 0 }), v352);
												v366 = v363;
												break 'b47;
											} else {
												v366 = v352;
												break 'b47;
											}
										}
										'b59: {
											v367 = v366;
											v368 = and_r(v333, v367);
											v369 = any(&v368);
											if v369 {
												v373 = add64(v183, cat_w(add_r(v338, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
												v374 = lda_u32(v373, v368);
												sta_u32(v373, v368, orr_r(v374, splat(8u32 as u32)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v379 = bic_r(v333, v159);
										v380 = any(&v379);
										if v380 {
											v383 = bsl_r(v379, add_r(v327, splat(1u32 as u32)), v327);
											(v326, v327, v328) = (v379, v383, v352);
											continue 'l28;
										} else {
											(v386, v387) = (v160, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v386, v387) = (v160, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v386, v387) = (v160, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v388 = any(&v386);
									if v388 {
										v391 = clt_r(v387, v184);
										v392 = and_r(v386, v391);
										v393 = any(&v392);
										if v393 {
											'b60: {
												v397 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v387));
												v401 = lda_u32(add64(v183, cat_w(add_r(v397, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v392);
												v404 = cne_r(and_r(v401, splat(8u32 as u32)), splat(0u32 as u32));
												v405 = and_r(v392, v404);
												v406 = any(&v405);
												if v406 {
													sta_u32(add64(v183, cat_w(add_r(v397, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v405, splat(9u32 as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v415 = bic_r(v392, v159);
											v416 = any(&v415);
											if v416 {
												v419 = bsl_r(v415, add_r(v387, splat(1u32 as u32)), v387);
												(v386, v387) = (v415, v419);
												continue 'l39;
											} else {
												(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v160, splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v160, splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v160, splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v431 = any(&v422);
										if v431 {
											v440 = clt_r(v423, v184);
											v441 = and_r(v422, v440);
											v442 = any(&v441);
											if v442 {
												'b73: {
													v446 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v423));
													v449 = lda_u32(add64(v183, cat_w(v446, R([vdupq_n_u32(0); 1]))), v441);
													v453 = lda_u32(add64(v183, cat_w(add_r(v446, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v441);
													v457 = lda_u32(add64(v183, cat_w(add_r(v446, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v441);
													v459 = cne_r(v457, splat(0u32 as u32));
													v460 = and_r(v441, v459);
													v461 = bic_r(v441, v460);
													v462 = bic_r(v461, v159);
													v463 = any(&v462);
													if v463 {
														v466 = (l64(v183)[first(&v462)] as u64);
														v467 = (words1(v184)[first(&v462)] as u32);
														v468 = (words1(v186)[first(&v462)] as u32);
														v469 = (words1(v423)[first(&v462)] as u32);
														v470 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v462, v466, v467, v468, v469);
														(v483, v484, v485, v486, v487, v488, v489, v490, v491) = (v462, splat(0u32 as u32), v424, v425, v426, v427, v428, v429, v430);
														'l72: loop {
															v492 = any(&v483);
															if v492 {
																v495 = clt_r(v484, v453);
																v496 = and_r(v483, v495);
																v497 = any(&v496);
																if v497 {
																	'b92: {
																		v505 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), add_r(v449, v484))), R([vdupq_n_u32(0); 1]))), v496);
																		v509 = lda_u32(add64(v183, cat_w(add_r(v505, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v496);
																		v511 = ceq_r(v509, splat(0u32 as u32));
																		v512 = and_r(v496, v511);
																		v513 = bsl_r(v512, splat(0u32 as u32), v485);
																		v514 = bic_r(v496, v512);
																		v516 = ceq_r(v509, splat(2u32 as u32));
																		v517 = and_r(v514, v516);
																		v518 = bsl_r(v517, splat(3u32 as u32), v513);
																		v519 = orr_r(v512, v517);
																		v520 = bic_r(v514, v519);
																		v524 = lda_u32(add64(v183, cat_w(add_r(v505, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v520);
																		v526 = ceq_r(v524, splat(4294967295u32 as u32));
																		v527 = and_r(v520, v526);
																		v528 = bic_r(v520, v526);
																		v530 = bsl_r(v528, splat(2u32 as u32), bsl_r(v527, splat(1u32 as u32), v486));
																		v531 = bsl_r(v520, v530, v518);
																		if v470 {
																			v535 = bsl_r(v496, ceq_r(v531, splat(3u32 as u32)), splat(if v470 { u32::MAX } else { 0 }));
																			v538 = v535;
																			break 'b92;
																		} else {
																			v538 = splat(if v470 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v539 = v538;
																		v540 = and_r(v496, v539);
																		v541 = bic_r(v496, v540);
																		v542 = bic_r(v541, v159);
																		v543 = any(&v542);
																		if v543 {
																			'b110: {
																				v546 = ceq_r(v531, splat(0u32 as u32));
																				v547 = and_r(v542, v546);
																				v548 = bic_r(v542, v546);
																				v550 = bsl_r(v547, add_r(v487, splat(1u32 as u32)), v487);
																				v552 = ceq_r(v531, splat(1u32 as u32));
																				v553 = and_r(v548, v552);
																				v554 = bic_r(v548, v552);
																				v556 = bsl_r(v553, add_r(v488, splat(1u32 as u32)), v488);
																				v557 = ceq_r(v531, splat(2u32 as u32));
																				v558 = v557;
																				v559 = and_r(v554, v558);
																				v560 = bic_r(v554, v558);
																				v562 = bsl_r(v559, add_r(v489, splat(1u32 as u32)), v489);
																				v564 = bsl_r(v560, add_r(v490, splat(1u32 as u32)), v490);
																				v565 = and_r(v542, v558);
																				v566 = any(&v565);
																				if v566 {
																					'b117: {
																						v581 = lda_u32(add64(v183, cat_w(add_r(add_r(v505, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v565);
																						v585 = lda_u32(add64(v183, cat_w(add_r(v505, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v565);
																						v586 = ceq_r(v581, v585);
																						v587 = v586;
																						v588 = bic_r(v565, v587);
																						v589 = any(&v588);
																						if v589 {
																							v598 = (l64(v183)[first(&v588)] as u64);
																							v599 = (words1(v184)[first(&v588)] as u32);
																							v600 = (words1(v186)[first(&v588)] as u32);
																							v601 = (words1(v581)[first(&v588)] as u32);
																							v602 = (words1(v585)[first(&v588)] as u32);
																							v603 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v588, v598, v599, v600, v601, v602);
																							v604 = bsl_r(v588, splat(if v603 { u32::MAX } else { 0 }), v586);
																							v607 = v604;
																							break 'b117;
																						} else {
																							v607 = v586;
																							break 'b117;
																						}
																					}
																					v608 = bsl_r(v565, v607, v557);
																					v592 = v608;
																					break 'b110;
																				} else {
																					v592 = v557;
																					break 'b110;
																				}
																			}
																			v593 = v592;
																			v594 = and_r(v542, v593);
																			v596 = bsl_r(v594, add_r(v491, splat(1u32 as u32)), v491);
																			(v569, v570, v571, v572, v573) = (v550, v556, v562, v564, v596);
																			break 'b103;
																		} else {
																			(v569, v570, v571, v572, v573) = (v487, v488, v489, v490, v491);
																			break 'b103;
																		}
																	}
																	v574 = bic_r(v496, v159);
																	v575 = any(&v574);
																	if v575 {
																		v611 = bsl_r(v574, add_r(v484, splat(1u32 as u32)), v484);
																		(v483, v484, v485, v486, v487, v488, v489, v490, v491) = (v574, v611, v531, v530, v569, v570, v571, v572, v573);
																		continue 'l72;
																	} else {
																		(v473, v474, v475, v476, v477, v478, v479) = (v531, v530, v569, v570, v571, v572, v573);
																		break 'b73;
																	}
																} else {
																	(v473, v474, v475, v476, v477, v478, v479) = (v485, v486, v487, v488, v489, v490, v491);
																	break 'b73;
																}
															} else {
																(v473, v474, v475, v476, v477, v478, v479) = (v485, v486, v487, v488, v489, v490, v491);
																break 'b73;
															}
														}
													} else {
														(v473, v474, v475, v476, v477, v478, v479) = (v424, v425, v426, v427, v428, v429, v430);
														break 'b73;
													}
												}
												v480 = bic_r(v441, v159);
												v481 = any(&v480);
												if v481 {
													v615 = bsl_r(v480, add_r(v423, splat(1u32 as u32)), v423);
													(v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v480, v615, v473, v474, v475, v476, v477, v478, v479);
													continue 'l50;
												} else {
													(v433, v434, v435, v436, v437) = (v475, v476, v477, v479, v478);
													break 'b63;
												}
											} else {
												(v433, v434, v435, v436, v437) = (v426, v427, v428, v430, v429);
												break 'b63;
											}
										} else {
											(v433, v434, v435, v436, v437) = (v426, v427, v428, v430, v429);
											break 'b63;
										}
									}
									if v161 {
										v619 = add_r(v188, mul_r(splat(4u32 as u32), v433));
										v621 = add_r(v619, mul_r(splat(4u32 as u32), v434));
										v623 = add_r(v621, mul_r(splat(4u32 as u32), v435));
										(v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v160, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v57 as u32), splat(v57 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v436, splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v641 = any(&v626);
												if v641 {
													v651 = clt_r(v627, v184);
													v652 = and_r(v626, v651);
													v653 = any(&v652);
													if v653 {
														'b93: {
															v657 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v627));
															v660 = lda_u32(add64(v183, cat_w(v657, R([vdupq_n_u32(0); 1]))), v652);
															v664 = lda_u32(add64(v183, cat_w(add_r(v657, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v652);
															v668 = lda_u32(add64(v183, cat_w(add_r(v657, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v652);
															v670 = cne_r(v668, splat(0u32 as u32));
															v671 = and_r(v652, v670);
															v672 = any(&v671);
															if v672 {
																v676 = bsl_r(v671, add_r(v628, splat(1u32 as u32)), v628);
																v677 = fla(cx.fp as u64 + 20144, 216);
																v678 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
																v679 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v671, v89, v678, v627, 0u32);
																v680 = lo::<1, 2>(v679);
																v681 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
																v682 = i8a99f7fd4d01d865(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v671, v89, v681, v627, 1u32);
																v683 = lo::<1, 2>(v682);
																v684 = ceq_r(v629, splat(0u32 as u32));
																v686 = orr_r(v684, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v680.0[r]), vreinterpretq_s32_u32(v630.0[r])))));
																v687 = ceq_r(v680, v630);
																v691 = orr_r(v686, and_r(v687, clt_r(v683, v631)));
																v692 = and_r(v671, v691);
																v693 = bsl_r(v692, v680, v630);
																v694 = bsl_r(v692, v683, v631);
																v695 = bsl_r(v692, v668, v629);
																(v698, v699, v700, v701, v702) = (v671, v676, v695, v693, v694);
																break 'b93;
															} else {
																(v698, v699, v700, v701, v702) = (v56, v628, v629, v630, v631);
																break 'b93;
															}
														}
														'b105: {
															v703 = bic_r(v652, v698);
															v704 = bic_r(v703, v159);
															v705 = any(&v704);
															if v705 {
																v707 = (l64(v183)[first(&v704)] as u64);
																v708 = (words1(v184)[first(&v704)] as u32);
																v709 = (words1(v186)[first(&v704)] as u32);
																v710 = (words1(v627)[first(&v704)] as u32);
																v711 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v704, v707, v708, v709, v710);
																(v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736) = (v704, splat(0u32 as u32), v632, v633, v634, v635, v636, v637, v638, v639, v640);
																'l104: loop {
																	v737 = any(&v726);
																	if v737 {
																		v740 = clt_r(v727, v664);
																		v741 = and_r(v726, v740);
																		v742 = any(&v741);
																		if v742 {
																			'b122: {
																				v745 = add_r(v660, v727);
																				v750 = lda_u32(add64(v183, cat_w(add_r(v186, mul_r(splat(4u32 as u32), v745)), R([vdupq_n_u32(0); 1]))), v741);
																				v754 = lda_u32(add64(v183, cat_w(add_r(v750, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v741);
																				v755 = add_r(v750, splat(48u32 as u32));
																				v759 = lda_u32(add64(v183, cat_w(add_r(v750, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v741);
																				v761 = ceq_r(v759, splat(0u32 as u32));
																				v762 = and_r(v741, v761);
																				v763 = bsl_r(v762, splat(0u32 as u32), v728);
																				v764 = bic_r(v741, v762);
																				v766 = ceq_r(v759, splat(2u32 as u32));
																				v767 = and_r(v764, v766);
																				v768 = bsl_r(v767, splat(3u32 as u32), v763);
																				v769 = orr_r(v762, v767);
																				v770 = bic_r(v764, v769);
																				v774 = lda_u32(add64(v183, cat_w(add_r(v750, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v770);
																				v776 = ceq_r(v774, splat(4294967295u32 as u32));
																				v777 = and_r(v770, v776);
																				v778 = bic_r(v770, v776);
																				v780 = bsl_r(v778, splat(2u32 as u32), bsl_r(v777, splat(1u32 as u32), v729));
																				v781 = bsl_r(v770, v780, v768);
																				if v711 {
																					v785 = bsl_r(v741, ceq_r(v781, splat(3u32 as u32)), splat(if v711 { u32::MAX } else { 0 }));
																					v788 = v785;
																					break 'b122;
																				} else {
																					v788 = splat(if v711 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v789 = v788;
																				v790 = and_r(v741, v789);
																				v791 = bic_r(v741, v790);
																				v792 = bic_r(v791, v159);
																				v793 = any(&v792);
																				if v793 {
																					v797 = add64(v183, cat_w(add_r(v750, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																					v798 = lda_u32(v797, v792);
																					(v811, v812, v813) = (v792, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v814 = any(&v811);
																							if v814 {
																								v842 = clt_r(v812, splat(8u32 as u32));
																								v845 = and_r(v842, ceq_r(v813, splat(4294967295u32 as u32)));
																								v846 = and_r(v811, v845);
																								v847 = any(&v846);
																								if v847 {
																									v850 = cne_r(v798, splat(0u32 as u32));
																									v851 = v850;
																									v852 = and_r(v846, v851);
																									v858 = lda_u32(add64(v183, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v812))), R([vdupq_n_u32(0); 1]))), v852);
																									v861 = and_r(v850, ceq_r(v858, v798));
																									v862 = and_r(v846, v861);
																									v863 = bsl_r(v862, v812, v813);
																									v864 = bic_r(v846, v159);
																									v865 = any(&v864);
																									if v865 {
																										v869 = bsl_r(v864, add_r(v812, splat(1u32 as u32)), v812);
																										(v811, v812, v813) = (v864, v869, v863);
																										continue 'l125;
																									} else {
																										v816 = v863;
																										break 'b133;
																									}
																								} else {
																									v816 = v813;
																									break 'b133;
																								}
																							} else {
																								v816 = v813;
																								break 'b133;
																							}
																						}
																						'b138: {
																							sta_u32(add64(v183, cat_w(add_r(v750, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v792, v816);
																							v821 = ceq_r(v816, splat(4294967295u32 as u32));
																							v822 = ceq_r(v781, splat(0u32 as u32));
																							v824 = and_r(v821, v822);
																							v825 = and_r(v792, v824);
																							v827 = bsl_r(v825, add_r(v730, splat(1u32 as u32)), v730);
																							v830 = add64(v183, cat_w(add_r(v750, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
																							v831 = lda_u32(v830, v792);
																							v833 = cgt_r(v831, v731);
																							v834 = and_r(v792, v833);
																							v835 = lda_u32(v830, v834);
																							v836 = bsl_r(v834, v835, v731);
																							v837 = v822;
																							v838 = and_r(v792, v837);
																							v839 = bic_r(v792, v837);
																							v840 = any(&v838);
																							if v840 {
																								v873 = bsl_r(v838, add_r(v732, splat(1u32 as u32)), v732);
																								sta_u32(add64(v183, cat_w(add_r(v188, mul_r(splat(4u32 as u32), v732)), R([vdupq_n_u32(0); 1]))), v838, v745);
																								v881 = v873;
																								break 'b138;
																							} else {
																								v881 = v732;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v882 = any(&v839);
																							if v882 {
																								'b144: {
																									v885 = ceq_r(v781, splat(1u32 as u32));
																									v886 = and_r(v839, v885);
																									v887 = bic_r(v839, v885);
																									v888 = any(&v886);
																									if v888 {
																										v897 = bsl_r(v886, add_r(v733, splat(1u32 as u32)), v733);
																										sta_u32(add64(v183, cat_w(add_r(v619, mul_r(splat(4u32 as u32), v733)), R([vdupq_n_u32(0); 1]))), v886, v745);
																										v905 = v897;
																										break 'b144;
																									} else {
																										v905 = v733;
																										break 'b144;
																									}
																								}
																								v906 = any(&v887);
																								if v906 {
																									'b157: {
																										v908 = ceq_r(v781, splat(2u32 as u32));
																										v909 = v908;
																										v910 = and_r(v887, v909);
																										v911 = any(&v910);
																										if v911 {
																											'b162: {
																												v917 = lda_u32(add64(v183, cat_w(add_r(v755, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v910);
																												v918 = lda_u32(v797, v910);
																												v919 = ceq_r(v917, v918);
																												v920 = v919;
																												v921 = bic_r(v910, v920);
																												v922 = any(&v921);
																												if v922 {
																													v931 = (l64(v183)[first(&v921)] as u64);
																													v932 = (words1(v184)[first(&v921)] as u32);
																													v933 = (words1(v186)[first(&v921)] as u32);
																													v934 = (words1(v917)[first(&v921)] as u32);
																													v935 = (words1(v918)[first(&v921)] as u32);
																													v936 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v921, v931, v932, v933, v934, v935);
																													v937 = bsl_r(v921, splat(if v936 { u32::MAX } else { 0 }), v919);
																													v940 = v937;
																													break 'b162;
																												} else {
																													v940 = v919;
																													break 'b162;
																												}
																											}
																											v941 = bsl_r(v910, v940, v908);
																											v925 = v941;
																											break 'b157;
																										} else {
																											v925 = v908;
																											break 'b157;
																										}
																									}
																									'b165: {
																										v926 = v925;
																										v927 = and_r(v887, v926);
																										v928 = bic_r(v887, v926);
																										v929 = any(&v927);
																										if v929 {
																											v944 = bsl_r(v927, add_r(v734, splat(1u32 as u32)), v734);
																											sta_u32(add64(v183, cat_w(add_r(v621, mul_r(splat(4u32 as u32), v734)), R([vdupq_n_u32(0); 1]))), v927, v745);
																											v952 = v944;
																											break 'b165;
																										} else {
																											v952 = v734;
																											break 'b165;
																										}
																									}
																									v953 = any(&v928);
																									if v953 {
																										'b170: {
																											v955 = and_r(v928, v909);
																											v956 = bic_r(v928, v909);
																											v957 = any(&v955);
																											if v957 {
																												v961 = bsl_r(v955, add_r(v735, splat(1u32 as u32)), v735);
																												sta_u32(add64(v183, cat_w(add_r(v621, mul_r(splat(4u32 as u32), v735)), R([vdupq_n_u32(0); 1]))), v955, v745);
																												v969 = v961;
																												break 'b170;
																											} else {
																												v969 = v735;
																												break 'b170;
																											}
																										}
																										v970 = any(&v956);
																										if v970 {
																											v973 = bsl_r(v956, add_r(v736, splat(1u32 as u32)), v736);
																											sta_u32(add64(v183, cat_w(add_r(v623, mul_r(splat(4u32 as u32), v736)), R([vdupq_n_u32(0); 1]))), v956, v745);
																											(v891, v892, v893, v894) = (v905, v952, v969, v973);
																											break 'b143;
																										} else {
																											(v891, v892, v893, v894) = (v905, v952, v969, v736);
																											break 'b143;
																										}
																									} else {
																										(v891, v892, v893, v894) = (v905, v952, v735, v736);
																										break 'b143;
																									}
																								} else {
																									(v891, v892, v893, v894) = (v905, v734, v735, v736);
																									break 'b143;
																								}
																							} else {
																								(v891, v892, v893, v894) = (v733, v734, v735, v736);
																								break 'b143;
																							}
																						}
																						(v981, v982, v983) = (v792, splat(0u32 as u32), v755);
																						'l145: loop {
																							'b154: {
																								v984 = any(&v981);
																								if v984 {
																									v989 = clt_r(v982, v754);
																									v990 = and_r(v981, v989);
																									v991 = any(&v990);
																									if v991 {
																										v997 = lda_u32(add64(v183, cat_w(add_r(v983, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v990);
																										v1002 = bsl_r(v990, add_r(v983, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v997)))), v983);
																										v1003 = bic_r(v990, v159);
																										v1004 = any(&v1003);
																										if v1004 {
																											v1008 = bsl_r(v1003, add_r(v982, splat(1u32 as u32)), v982);
																											(v981, v982, v983) = (v1003, v1008, v1002);
																											continue 'l145;
																										} else {
																											v986 = v1002;
																											break 'b154;
																										}
																									} else {
																										v986 = v983;
																										break 'b154;
																									}
																								} else {
																									v986 = v983;
																									break 'b154;
																								}
																							}
																							if v711 {
																								v1013 = add64(v183, cat_w(add_r(v986, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
																								v1014 = lda_u32(v1013, v792);
																								sta_u32(v1013, v792, orr_r(v1014, splat(16777216u32 as u32)));
																								(v801, v802, v803, v804, v805, v806, v807) = (v827, v836, v881, v891, v892, v893, v894);
																								break 'b126;
																							} else {
																								(v801, v802, v803, v804, v805, v806, v807) = (v827, v836, v881, v891, v892, v893, v894);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v801, v802, v803, v804, v805, v806, v807) = (v730, v731, v732, v733, v734, v735, v736);
																					break 'b126;
																				}
																			}
																			v808 = bic_r(v741, v159);
																			v809 = any(&v808);
																			if v809 {
																				v1020 = bsl_r(v808, add_r(v727, splat(1u32 as u32)), v727);
																				(v726, v727, v728, v729, v730, v731, v732, v733, v734, v735, v736) = (v808, v1020, v781, v780, v801, v802, v803, v804, v805, v806, v807);
																				continue 'l104;
																			} else {
																				(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v781, v780, v801, v802, v803, v804, v805, v806, v807);
																				break 'b105;
																			}
																		} else {
																			(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v728, v729, v730, v731, v732, v733, v734, v735, v736);
																			break 'b105;
																		}
																	} else {
																		(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v728, v729, v730, v731, v732, v733, v734, v735, v736);
																		break 'b105;
																	}
																}
															} else {
																(v714, v715, v716, v717, v718, v719, v720, v721, v722) = (v632, v633, v634, v635, v636, v637, v638, v639, v640);
																break 'b105;
															}
														}
														v723 = bic_r(v652, v159);
														v724 = any(&v723);
														if v724 {
															v1024 = bsl_r(v723, add_r(v627, splat(1u32 as u32)), v627);
															(v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v723, v1024, v699, v700, v701, v702, v714, v715, v716, v717, v718, v719, v720, v721, v722);
															continue 'l74;
														} else {
															(v643, v644, v645, v646, v647, v648) = (v699, v717, v716, v700, v701, v702);
															break 'b85;
														}
													} else {
														(v643, v644, v645, v646, v647, v648) = (v628, v635, v634, v629, v630, v631);
														break 'b85;
													}
												} else {
													(v643, v644, v645, v646, v647, v648) = (v628, v635, v634, v629, v630, v631);
													break 'b85;
												}
											}
											if v161 {
												'b100: {
													v1027 = add64(v183, splat64(476u64 as u64));
													v1028 = (l64(v183)[first(&v160)] as u64);
													v1029 = (words1(v184)[first(&v160)] as u32);
													v1030 = iee62dced5573902f(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v1028, v1029);
													sta_u32(v1027, v160, splat(v1030 as u32));
													sta_u32(add64(v183, splat64(460u64 as u64)), v160, v643);
													sta_u32(add64(v183, splat64(496u64 as u64)), v160, v644);
													sta_u32(add64(v183, splat64(500u64 as u64)), v160, v433);
													sta_u32(v187, v160, v188);
													sta_u32(add64(v183, splat64(512u64 as u64)), v160, v434);
													sta_u32(add64(v183, splat64(516u64 as u64)), v160, v619);
													sta_u32(add64(v183, splat64(520u64 as u64)), v160, v435);
													sta_u32(add64(v183, splat64(524u64 as u64)), v160, v621);
													sta_u32(add64(v183, splat64(528u64 as u64)), v160, v437);
													sta_u32(add64(v183, splat64(532u64 as u64)), v160, v623);
													sta_u32(add64(v183, splat64(508u64 as u64)), v160, v645);
													sta_u32(add64(v183, splat64(536u64 as u64)), v160, v436);
													v1056 = cne_r(v646, splat(0u32 as u32));
													v1057 = and_r(v160, v1056);
													v1058 = any(&v1057);
													if v1058 {
														sta_u32(add64(v183, splat64(464u64 as u64)), v1057, v646);
														sta_u32(add64(v183, splat64(468u64 as u64)), v1057, v647);
														sta_u32(add64(v183, splat64(472u64 as u64)), v1057, v648);
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1069 = add64(v128, splat64(412u64 as u64));
												v1071 = lda_u32(add64(v183, splat64(492u64 as u64)), v160);
												sta_u32(v1069, v160, sub_r(v1071, splat(320u32 as u32)));
												v1075 = cne_r(v643, splat(0u32 as u32));
												v1076 = and_r(v160, v1075);
												v1077 = any(&v1076);
												if v1077 {
													v1079 = add64(v128, splat64(360u64 as u64));
													sta_u32(v1079, v1076, orr_r(splat(2147483648u32 as u32), v646));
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
		i4ab6bda0ed348258(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v26, a0, a1, a2, v83, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecb8ec5b70a492cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
									v172 = i2894be75ac564633(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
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
		ic15f794d24b6b3d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ix_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieccaa649fd0256f7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, a1);
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, a1, v17);
			(v27, v28, v29, v30) = (v1, v16, splat(v7 as u32), v16);
			'l3: loop {
				v31 = any(&v27);
				if v31 {
					v34 = clt_r(v28, v21);
					v35 = and_r(v27, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = cne_r(v28, a2);
							v40 = v39;
							v41 = and_r(v35, v40);
							v42 = any(&v41);
							if v42 {
								v45 = i3b96d90f7ad504f9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v41, a0, v28, a2);
								v46 = bsl_r(v41, v45, v39);
								v49 = v46;
								break 'b11;
							} else {
								v49 = v39;
								break 'b11;
							}
						}
						v50 = v49;
						v51 = and_r(v35, v50);
						v52 = bic_r(v35, v50);
						v54 = bsl_r(v52, splat(0u32 as u32), bsl_r(v51, splat(1u32 as u32), v29));
						v56 = bsl_r(v35, add_r(v30, v54), v30);
						if v36 {
							v59 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							(v27, v28, v29, v30) = (v35, v59, v54, v56);
							continue 'l3;
						} else {
							v25 = v56;
							break 'b4;
						}
					} else {
						v25 = v30;
						break 'b4;
					}
				} else {
					v25 = v30;
					break 'b4;
				}
			}
		} else {
			v23 = i092ba3570bcf32d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `uglycl_gate_run_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied37741528e32b14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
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
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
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
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v99);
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
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 1])), v117);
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
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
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
							v163 = (words1(v161)[first(&v99)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ide94d96dcee791b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied37d7d1af030e58(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v158: R<2>;
	let mut v162: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<1>;
	let mut v178: u32;
	let mut v182: R<1>;
	let mut v184: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 41472);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = i05b49dd6d433665e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, splat64(v118 as u64), splat64(v124 as u64), splat64(v121 as u64), v85, v125, 1u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				'b15: {
					v135 = fla(cx.fp as u64 + 20736, 48);
					v136 = v71.wrapping_add(24u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
					v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
					v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = fla(cx.fp as u64 + 22272, 48);
					v148 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v149 = bic_r(v131, v148);
					v151 = splat(if ((v141 == v141)) { u32::MAX } else { 0 });
					v152 = bic_r(v131, v151);
					v153 = orr_r(v149, v152);
					v154 = any(&v153);
					if v154 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, splat64(v138 as u64), splat64(v141 as u64), 8u32, v143, v145);
						v158 = fla(cx.fp as u64 + 27648, 48);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), at((cx.fp as u64 + 27648), iota(0), 48), &v131, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v162 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v162 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 20736), iota(0), 48), at((cx.fp as u64 + 22272), iota(0), 48), &v131, 48);
				v167 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v167);
				v170 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v170);
				v172 = (((v122 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v172);
				v174 = (((v136 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v174);
				v176 = i7a5b172ebfdc81d0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), splat64(v118 as u64), splat64(v168 as u64), splat64(v171 as u64), splat64(v173 as u64), splat64(v175 as u64), v135, splat64(v121 as u64), v85, v126, 1u32);
				v178 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v178 as u32), v85), splat(3u32 as u32))));
				v184 = add64(splat64(v121 as u64), cat_w(v182, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v182); stj_u32(v131, orr_r(splat(268435456u32 as u32), v176), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied385b2d5c44f65b(cx: Cx) {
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
	i3805889949f1ff88(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_match_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied3a85e45b29052b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v59: R<1>;
	let mut v65: bool;
	let mut v60: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v16 = i124c53e4079c3c86(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = lo::<1, 2>(v16);
		v19 = lo::<1, 2>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = (((a1.wrapping_add(32u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v37 = bsl_r(v28, splat(v36 as u32), splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = a1.wrapping_add(8u64);
						v53 = (((v52 as u64)) as *const u64).read_unaligned();
						v54 = a1.wrapping_add(32u64);
						v55 = (((v52 as u64)) as *const u64).read_unaligned();
						v56 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v48, v53, v54, v55, v17);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v75, splat64(a1 as u64), v17, v63);
										v80 = bsl_r(v75, v79, v63);
										(v62, v63, v64) = (v75, v80, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied66c650d5527306(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v13: R<1>;
	let mut v31: u32;
	let mut v34: u64;
	let mut v44: i32;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v293: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v295: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: u64;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v363: R<2>;
	let mut v367: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<2>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v591: bool;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v377: R<2>;
	let mut v381: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v418: bool;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v573: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v426: u32;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v481: R<2>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v489: R<2>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v510: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v569: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v531: R<2>;
	let mut v554: R<2>;
	let mut v555: u32;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v532: R<2>;
	let mut v533: u32;
	let mut v534: R<2>;
	let mut v541: R<1>;
	let mut v545: R<1>;
	let mut v565: R<1>;
	v13 = k;
	v31 = 0u32;
	v34 = 0u64;
	v44 = 0i32;
	v46 = (l64(a0)[first(&v13)] as u64);
	v48 = eq64(a0, splat64(v46 as u64));
	v49 = bic_r(v13, v48);
	v50 = any(&v49);
	if v50 {
		'b5: {
			v52 = fla(cx.fp as u64 + 512, 80);
			v53 = fla(cx.fp as u64 + 3072, 80);
			if v50 {
				ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v58 = fla(cx.fp as u64 + 17408, 80);
				cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
				break 'b5;
			} else {
				i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v46, a1);
				v62 = fla(cx.fp as u64 + 17408, 80);
				cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
				break 'b5;
			}
		}
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64 + 512), iota(0), 80), &v13, 80);
		sta_u32(add64(a0, splat64(312u64 as u64)), v13, a1);
		v70 = add64(a0, splat64(316u64 as u64));
		v71 = fla(cx.fp as u64 + 564, 80);
		v72 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		sta_u32(v70, v13, v72);
		v74 = add64(a0, splat64(328u64 as u64));
		v75 = fla(cx.fp as u64 + 556, 80);
		v76 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		sta_u32(v74, v13, v76);
		v78 = add64(a0, splat64(332u64 as u64));
		v79 = fla(cx.fp as u64 + 560, 80);
		v80 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		sta_u32(v78, v13, v80);
		v82 = add64(a0, splat64(320u64 as u64));
		sta_u32(v82, v13, splat(2u32 as u32));
		v84 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v85 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v86 = ceq_r(v84, v85);
		v87 = v86;
		v88 = bic_r(v13, v87);
		v89 = add64(a0, splat64(304u64 as u64));
		v90 = lda_u32(v89, v88);
		v91 = ceq_r(v90, splat(0u32 as u32));
		v92 = v91;
		v93 = and_r(v88, v92);
		v95 = lda_u32(add64(a0, splat64(352u64 as u64)), v93);
		v99 = orr_r(v86, and_r(v91, ceq_r(v95, splat(4294967295u32 as u32))));
		v100 = and_r(v13, v99);
		v101 = bic_r(v13, v100);
		v102 = any(&v101);
		if v102 {
			'b12: {
				v104 = fla(cx.fp as u64 + 576, 80);
				v105 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v106 = v105;
				v107 = and_r(v101, v106);
				v108 = any(&v107);
				if v108 {
					v111 = lda_u32(v89, v107);
					v113 = ceq_r(v111, splat(0u32 as u32));
					v114 = and_r(v107, v113);
					v115 = orr_r(v100, v114);
					v116 = bic_r(v107, v115);
					v117 = any(&v116);
					if v117 {
						'b17: {
							v124 = add64(a0, splat64(280u64 as u64));
							v125 = lda_u64(v124, v116);
							v130 = clt_r(and_r((lo::<1, 2>(shr64(v125, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v131 = and_r(v116, v130);
							v132 = bic_r(v116, v130);
							v133 = any(&v131);
							if v133 {
								v136 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v137 = lda_u64(v124, v131);
								v145 = lda_u64(add64(v136, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v137, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v131);
								v148 = v145;
								break 'b17;
							} else {
								v148 = splat64(v34 as u64);
								break 'b17;
							}
						}
						v149 = bsl_w(v132, splat64(0u64 as u64), v148);
						v151 = eq64(v149, splat64(0u64 as u64));
						v152 = and_r(v116, v151);
						v153 = orr_r(v115, v152);
						v154 = bic_r(v116, v153);
						v155 = any(&v154);
						if v155 {
							v157 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v159 = lda_u32(add64(v157, splat64(632u64 as u64)), v154);
							sta_u32(v82, v154, splat(3u32 as u32));
							v161 = add64(a0, splat64(344u64 as u64));
							v163 = v149;
							sta_u64(v161, v154, mul64(shr64(add64(add64(v163, mul64(splat64(4u64 as u64), add64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v172 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v173 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v154, a0, 0u32);
							v186 = lda_u32(add64(v172, add64(v149, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v173, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v159)), R([vdupq_n_u32(0); 1])))), v154);
							sta_u32(v74, v154, v186);
							sta_u32(v78, v154, splat(0u32 as u32));
							v189 = orr_r(v153, v154);
							v120 = v189;
							break 'b12;
						} else {
							v120 = v153;
							break 'b12;
						}
					} else {
						v120 = v115;
						break 'b12;
					}
				} else {
					v120 = v100;
					break 'b12;
				}
			}
			v121 = bic_r(v101, v120);
			v122 = any(&v121);
			if v122 {
				'b22: {
					v192 = lda_u32(v89, v121);
					v193 = cne_r(v192, splat(0u32 as u32));
					v194 = v193;
					v195 = and_r(v121, v194);
					v196 = any(&v195);
					if v196 {
						v199 = i6503cd7af7fbe708(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v195, a0, a1);
						v201 = bsl_r(v195, ceq_r(v199, R([vdupq_n_u32(0); 1])), v193);
						v204 = v201;
						break 'b22;
					} else {
						v204 = v193;
						break 'b22;
					}
				}
				'b25: {
					v205 = v204;
					v206 = and_r(v121, v205);
					v207 = any(&v206);
					if v207 {
						v209 = lda_u32(v74, v206);
						sta_u32(v78, v206, v209);
						v211 = orr_r(v120, v206);
						v214 = v211;
						break 'b25;
					} else {
						v214 = v120;
						break 'b25;
					}
				}
				v215 = bic_r(v121, v214);
				v216 = any(&v215);
				if v216 {
					v218 = i64a908c68ed5283d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v215, a0, v52);
					v219 = v218;
					v220 = and_r(v215, v219);
					v221 = orr_r(v214, v220);
					v222 = bic_r(v215, v221);
					v223 = any(&v222);
					if v223 {
						v226 = lda_u32(v89, v222);
						v228 = ceq_r(v226, splat(0u32 as u32));
						v229 = and_r(v222, v228);
						v230 = orr_r(v221, v229);
						v231 = bic_r(v222, v230);
						v232 = any(&v231);
						if v232 {
							(v237, v238, v239) = (v231, splat(0u32 as u32), splat(v31 as u32));
							'l32: loop {
								'b37: {
									v240 = any(&v237);
									if v240 {
										'b38: {
											v242 = lda_u32(v89, v237);
											v243 = clt_r(v238, v242);
											v244 = v243;
											v245 = and_r(v237, v244);
											v246 = fla(cx.fp as u64 + 568, 80);
											v247 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v249 = and_r(v243, clt_r(v238, v247));
											v250 = v249;
											v251 = and_r(v237, v250);
											v252 = any(&v251);
											if v252 {
												v255 = fla(cx.fp as u64 + 536, 80);
												v256 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v259 = lda_u8(add64(v256, cat_w(v238, R([vdupq_n_u32(0); 1]))), v251);
												v260 = v259;
												v262 = lda_u64(add64(a0, splat64(280u64 as u64)), v251);
												v268 = bsl_r(v251, and_r((lo::<1, 2>(shrv64(v262, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v238), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v239);
												v270 = bsl_r(v251, ceq_r(v260, v268), v249);
												(v273, v274) = (v270, v268);
												break 'b38;
											} else {
												(v273, v274) = (v249, v239);
												break 'b38;
											}
										}
										v275 = v273;
										v276 = and_r(v237, v275);
										v277 = any(&v276);
										if v277 {
											v280 = bsl_r(v276, add_r(v238, splat(1u32 as u32)), v238);
											v281 = bic_r(v276, v230);
											(v237, v238, v239) = (v281, v280, v274);
											continue 'l32;
										} else {
											(v284, v285, v286, v287, v288, v289, v290, v291, v292) = (v231, splat(0u32 as u32), splat(v31 as u32), v230, splat(v31 as u32), splat(v31 as u32), splat(v44 as u32), splat(v31 as u32), splat(v31 as u32));
											break 'b37;
										}
									} else {
										(v284, v285, v286, v287, v288, v289, v290, v291, v292) = (v231, splat(0u32 as u32), splat(v31 as u32), v230, splat(v31 as u32), splat(v31 as u32), splat(v44 as u32), splat(v31 as u32), splat(v31 as u32));
										break 'b37;
									}
								}
								'l37: loop {
									'b45: {
										v293 = any(&v284);
										if v293 {
											v299 = clt_r(v285, splat(2u32 as u32));
											v300 = v299;
											v301 = and_r(v284, v300);
											v302 = lda_u32(v89, v301);
											v305 = and_r(v299, clt_r(v238, v302));
											v306 = and_r(v284, v305);
											v307 = any(&v306);
											if v307 {
												'b52: {
													v310 = ceq_r(v285, splat(1u32 as u32));
													v311 = v310;
													v312 = and_r(v306, v311);
													v313 = lda_u32(v89, v312);
													v315 = and_r(v310, ceq_r(v313, splat(1u32 as u32)));
													v316 = v315;
													v317 = and_r(v306, v316);
													v318 = fla(cx.fp as u64 + 544, 80);
													v319 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v321 = and_r(v315, ne64(v319, splat64(0u64 as u64)));
													v322 = v321;
													v323 = and_r(v306, v322);
													v324 = fla(cx.fp as u64 + 552, 80);
													v325 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v328 = and_r(v321, cne_r(v325, splat(2u32 as u32)));
													v329 = and_r(v306, v328);
													v330 = any(&v329);
													if v330 {
														v333 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v335 = lda_u64(add64(a0, splat64(280u64 as u64)), v329);
														v339 = bsl_r(v329, and_r((lo::<1, 2>(shr64(v335, (0u64 as u32) % 64))), splat(15u32 as u32)), v286);
														v340 = if561bbbf0d1e23ea(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v329, v333, v339);
														v342 = ne64(v340, splat64(0u64 as u64));
														v343 = and_r(v329, v342);
														v344 = any(&v343);
														if v344 {
															'b60: {
																v352 = fla(cx.fp as u64 + 6400, 8);
																v353 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v343, a0, 0u32);
																v354 = fla(cx.fp as u64 + 6656, 8);
																v355 = (l64(v340)[first(&v343)] as u64);
																v357 = eq64(v340, splat64(v355 as u64));
																v358 = bic_r(v343, v357);
																v359 = any(&v358);
																if v359 {
																	i4518576e165bc16d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v343, v340, v353);
																	v363 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v343, 8);
																	break 'b60;
																} else {
																	i3496d7854bd61157(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v343, v355, v353);
																	v367 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v343, 8);
																	break 'b60;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v343, 8);
															sta_u32(v82, v343, splat(5u32 as u32));
															v372 = add64(a0, splat64(340u64 as u64));
															v374 = add64(v340, splat64(136u64 as u64));
															v375 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v377 = sub64(v374, v375);
															sta_u32(v372, v343, (lo::<1, 2>(({ let w0 = l64(v377); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
															v381 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															sta_u32(v74, v343, v381);
															v383 = fla(cx.fp as u64 + 6404, 8);
															v384 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															sta_u32(v78, v343, v384);
															v386 = orr_r(v287, v343);
															(v347, v348) = (v386, v339);
															break 'b52;
														} else {
															(v347, v348) = (v287, v339);
															break 'b52;
														}
													} else {
														(v347, v348) = (v287, v286);
														break 'b52;
													}
												}
												'b62: {
													v349 = bic_r(v306, v347);
													v350 = any(&v349);
													if v350 {
														v388 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v349, 80);
														v390 = fla(cx.fp as u64 + 8768, 80);
														v391 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v392 = v391;
														v393 = and_r(v349, v392);
														v394 = bic_r(v349, v392);
														v395 = bsl_r(v393, splat(0u32 as u32), v288);
														v396 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v398 = lda_u32(add64(v396, splat64(36u64 as u64)), v394);
														v399 = bsl_r(v394, v398, v395);
														v400 = bsl_r(v349, v399, v289);
														(v412, v413, v414, v415, v416, v417) = (v349, splat(0u32 as u32), v290, v291, v292, v347);
														'l61: loop {
															v418 = any(&v412);
															if v418 {
																v421 = clt_r(v413, v400);
																v422 = and_r(v412, v421);
																v423 = any(&v422);
																if v423 {
																	v426 = (words1(v413)[first(&v422)] as u32);
																	v427 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v422, v52, v426);
																	v429 = lda_u32(add64(v427, splat64(0u64 as u64)), v422);
																	v431 = lda_u32(add64(v427, splat64(4u64 as u64)), v422);
																	v433 = ceq_r(v285, splat(0u32 as u32));
																	v434 = and_r(v422, v433);
																	v435 = bic_r(v422, v433);
																	v436 = ceq_r(v431, splat(2u32 as u32));
																	v437 = v436;
																	v438 = and_r(v434, v437);
																	v439 = lda_u32(v89, v438);
																	v443 = bsl_r(v434, and_r(and_r(v436, cge_r(v429, v439)), splat(1)), v414);
																	v444 = ceq_r(v431, splat(0u32 as u32));
																	v445 = v444;
																	v446 = and_r(v435, v445);
																	v447 = lda_u32(v89, v446);
																	v451 = bsl_r(v435, and_r(and_r(v444, ceq_r(v429, v447)), splat(1)), v443);
																	v452 = cne_r(v451, R([vdupq_n_u32(0); 1]));
																	(v455, v456, v457, v458, v459) = (v422, splat(0u32 as u32), v452, v415, v416);
																	'l74: loop {
																		'b79: {
																			v460 = any(&v455);
																			if v460 {
																				v473 = lda_u32(v89, v455);
																				v476 = and_r(clt_r(v456, v473), v457);
																				v477 = and_r(v455, v476);
																				v478 = any(&v477);
																				if v478 {
																					v481 = add64(v427, splat64(8u64 as u64));
																					v485 = lda_u16(add64(v481, cat_w(mul_r(splat(2u32 as u32), v456), R([vdupq_n_u32(0); 1]))), v477);
																					v487 = bsl_r(v477, v485, v458);
																					v489 = lda_u64(add64(a0, splat64(280u64 as u64)), v477);
																					v495 = bsl_r(v477, and_r((lo::<1, 2>(shrv64(v489, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v456), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v459);
																					v497 = bsl_r(v477, ceq_r(v487, v495), v457);
																					v498 = bic_r(v477, v417);
																					v499 = any(&v498);
																					if v499 {
																						v503 = bsl_r(v498, add_r(v456, splat(1u32 as u32)), v456);
																						(v455, v456, v457, v458, v459) = (v498, v503, v497, v487, v495);
																						continue 'l74;
																					} else {
																						(v462, v463, v464) = (v497, v487, v495);
																						break 'b79;
																					}
																				} else {
																					(v462, v463, v464) = (v457, v458, v459);
																					break 'b79;
																				}
																			} else {
																				(v462, v463, v464) = (v457, v458, v459);
																				break 'b79;
																			}
																		}
																		'b86: {
																			v465 = bic_r(v422, v417);
																			v467 = ceq_r(v462, R([vdupq_n_u32(0); 1]));
																			v468 = and_r(v465, v467);
																			v469 = bic_r(v465, v468);
																			v470 = bic_r(v469, v417);
																			v471 = any(&v470);
																			if v471 {
																				'b87: {
																					v506 = and_r(v470, v433);
																					v507 = any(&v506);
																					if v507 {
																						sta_u32(v82, v506, splat(4u32 as u32));
																						i34124edcd8da6a17(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v427);
																						v516 = orr_r(v417, v506);
																						v519 = v516;
																						break 'b87;
																					} else {
																						v519 = v417;
																						break 'b87;
																					}
																				}
																				v520 = bic_r(v470, v468);
																				v521 = bic_r(v520, v519);
																				v522 = any(&v521);
																				if v522 {
																					(v526, v527, v528) = (v521, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																					'l92: loop {
																						'b97: {
																							v529 = any(&v526);
																							if v529 {
																								v547 = lda_u32(v89, v526);
																								v549 = clt_r(v527, v547);
																								v550 = and_r(v526, v549);
																								v551 = any(&v550);
																								if v551 {
																									v554 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v555 = (words1(v527)[first(&v550)] as u32);
																									v556 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v550, a0, v555);
																									v558 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v550, v554, 0u32, v528, v556);
																									v559 = bsl_w(v550, v558, v528);
																									v560 = bic_r(v550, v519);
																									v561 = any(&v560);
																									if v561 {
																										v565 = bsl_r(v560, add_r(v527, splat(1u32 as u32)), v527);
																										(v526, v527, v528) = (v560, v565, v559);
																										continue 'l92;
																									} else {
																										v531 = v559;
																										break 'b97;
																									}
																								} else {
																									v531 = v528;
																									break 'b97;
																								}
																							} else {
																								v531 = v528;
																								break 'b97;
																							}
																						}
																						v532 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																						v533 = (words1(v413)[first(&v521)] as u32);
																						v534 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v521, v532, 0u32, v533, v531);
																						sta_u32(v82, v521, splat(1u32 as u32));
																						sta_u32(add64(a0, splat64(324u64 as u64)), v521, v413);
																						sta_u32(v74, v521, (lo::<1, 2>(shr64(v534, (32u64 as u32) % 64))));
																						v541 = lda_u32(v74, v521);
																						sta_u32(v78, v521, add_r(v541, (lo::<1, 2>(v534))));
																						v545 = orr_r(v519, v521);
																						v510 = v545;
																						break 'b86;
																					}
																				} else {
																					v510 = v519;
																					break 'b86;
																				}
																			} else {
																				v510 = v417;
																				break 'b86;
																			}
																		}
																		v511 = bic_r(v422, v510);
																		v512 = any(&v511);
																		if v512 {
																			v569 = bsl_r(v511, add_r(v413, splat(1u32 as u32)), v413);
																			(v412, v413, v414, v415, v416, v417) = (v511, v569, v451, v463, v464, v510);
																			continue 'l61;
																		} else {
																			(v403, v404, v405, v406, v407, v408) = (v510, v399, v400, v451, v463, v464);
																			break 'b62;
																		}
																	}
																} else {
																	(v403, v404, v405, v406, v407, v408) = (v417, v399, v400, v414, v415, v416);
																	break 'b62;
																}
															} else {
																(v403, v404, v405, v406, v407, v408) = (v417, v399, v400, v414, v415, v416);
																break 'b62;
															}
														}
													} else {
														(v403, v404, v405, v406, v407, v408) = (v347, v288, v289, v290, v291, v292);
														break 'b62;
													}
												}
												v409 = bic_r(v306, v403);
												v410 = any(&v409);
												if v410 {
													v573 = bsl_r(v409, add_r(v285, splat(1u32 as u32)), v285);
													(v284, v285, v286, v287, v288, v289, v290, v291, v292) = (v409, v573, v348, v403, v404, v405, v406, v407, v408);
													continue 'l37;
												} else {
													v295 = v403;
													break 'b45;
												}
											} else {
												v295 = v287;
												break 'b45;
											}
										} else {
											v295 = v287;
											break 'b45;
										}
									}
									v296 = bic_r(v231, v295);
									v297 = any(&v296);
									if v297 {
										v577 = ceq_r(v238, splat(0u32 as u32));
										v578 = and_r(v296, v577);
										v579 = orr_r(v295, v578);
										v580 = bic_r(v296, v579);
										v581 = any(&v580);
										if v581 {
											v584 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v585 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v588, v589, v590) = (v580, v584, v585);
											'l59: loop {
												'b71: {
													v591 = any(&v588);
													if v591 {
														v599 = clt_r(v589, v590);
														v600 = and_r(v588, v599);
														v601 = any(&v600);
														if v601 {
															v605 = R(core::array::from_fn(|r| vshlq_u32(add_r(v589, v590).0[r], vdupq_n_s32(-1))));
															v606 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v600, a0, v52, v605, v238);
															v608 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v606.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v609 = and_r(v600, v608);
															v610 = bic_r(v600, v608);
															v612 = bsl_r(v609, add_r(v605, splat(1u32 as u32)), v589);
															v613 = bsl_r(v610, v605, v590);
															v614 = bic_r(v600, v579);
															(v588, v589, v590) = (v614, v612, v613);
															continue 'l59;
														} else {
															break 'b71;
														}
													} else {
														break 'b71;
													}
												}
												sta_u32(v82, v580, splat(0u32 as u32));
												sta_u32(add64(a0, splat64(336u64 as u64)), v580, v238);
												sta_u32(v74, v580, v589);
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
		} else {
			return ;
		}
	} else {
		ice09d05117055da2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v46, a1);
		return ;
	}
}

