//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i369e312528f52d0f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v92 = (cx.fp as u64 + 60928);
		{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v26)] as *const u8, (v90 as u64) as *mut u8, 176); }
		{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v26)] as *const u8, (v89 as u64) as *mut u8, 176); }
		v95 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v26, a5, a3, a27);
		v97 = ceq_r(v95, splat(4294967295u32 as u32));
		v98 = and_r(v26, v97);
		v99 = bic_r(v26, v98);
		v100 = any(&v99);
		if v100 {
			'b7: {
				v104 = (words1(v95)[first(&v99)] as u32);
				v105 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v99, a5, a3, v104);
				v107 = lda_u32(add64(a3, splat64(12u64 as u64)), v99);
				v112 = bsl_w(v99, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v95, v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v114 = lda_u32(add64(a3, splat64(16u64 as u64)), v99);
				v118 = bsl_w(v99, add64(splat64(a2 as u64), cat_w(mul_r(v95, v114), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v124 = mul64(cat_w(mul_r(v95, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v126 = bsl_w(v99, add64(splat64(a4 as u64), v124), splat64(a4 as u64));
				v128 = bsl_w(v99, add64(splat64(a5 as u64), v124), splat64(a5 as u64));
				v131 = add_r(mul_r(sub_r(splat(a27 as u32), v105), splat(16u32 as u32)), a28);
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
						i2e6f59fb60e74fe9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, splat64(v89 as u64), v118);
						v173 = fla(cx.fp as u64 + 58880, 216);
						cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v160, 216);
						break 'b12;
					} else {
						i63b75410a61f6d71(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v89, v165);
						v177 = (cx.fp as u64 + 58880);
						cpy(at((cx.fp as u64 + 26880), iota(0), 216), [(v177 as u64); 16], &v160, 216);
						break 'b12;
					}
				}
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v160, 216);
				v182 = lda_u32(add64(v112, splat64(44u64 as u64)), v160);
				v183 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v89, v182);
				v184 = ic955a0334a7bbdb3(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, splat64(v89 as u64), v118);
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
												v252 = i7db1a49186c12eb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v233, v250, v251);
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
											v304 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v283, v300, v301, v302, v303, v303);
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
												v362 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v354, v358, v359, v360, v361);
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
														v470 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v462, v466, v467, v468, v469);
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
																							v603 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v588, v598, v599, v600, v601, v602);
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
																v679 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v671, v89, v678, v627, 0u32);
																v680 = lo::<1, 2>(v679);
																v681 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
																v682 = i34c6459356728b3e(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v671, v89, v681, v627, 1u32);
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
																v711 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v704, v707, v708, v709, v710);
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
																													v936 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v921, v931, v932, v933, v934, v935);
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
													v1030 = ib8cde21de794421c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v160, v1028, v1029);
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
		i323ba5f719750bb5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v26, a0, a1, a2, v83, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

