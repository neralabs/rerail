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
pub(super) unsafe fn if583636a00e11169(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v173: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v182: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v265: bool;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v250: u32;
	let mut v251: bool;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v326: bool;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: u32;
	let mut v300: u32;
	let mut v301: bool;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v383: bool;
	let mut v311: R<1>;
	let mut v355: u32;
	let mut v356: u32;
	let mut v357: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v426: bool;
	let mut v320: R<1>;
	let mut v366: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v404: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v441: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v378: R<1>;
	let mut v414: R<1>;
	let mut v461: u32;
	let mut v462: u32;
	let mut v463: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v485: bool;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v633: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v606: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v671: R<1>;
	let mut v672: R<2>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v700: u32;
	let mut v701: u32;
	let mut v702: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v1100: u64;
	let mut v1102: u32;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: bool;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v585: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v730: bool;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v1110: u64;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: u32;
	let mut v594: bool;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v602: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v1058: R<1>;
	let mut v599: R<1>;
	let mut v738: R<1>;
	let mut v740: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v788: R<1>;
	let mut v790: R<2>;
	let mut v791: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v808: bool;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v836: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v810: R<1>;
	let mut v1054: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v811: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v824: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v863: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v893: R<1>;
	let mut v899: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v900: bool;
	let mut v977: bool;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: bool;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: bool;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v919: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1009: R<1>;
	let mut v1012: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1017: bool;
	let mut v925: u32;
	let mut v926: u32;
	let mut v927: u32;
	let mut v928: bool;
	let mut v929: R<1>;
	let mut v932: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v1021: R<1>;
	let mut v1022: u32;
	let mut v1023: u32;
	let mut v1024: bool;
	let mut v1025: R<1>;
	let mut v1028: R<1>;
	let mut v1045: R<1>;
	let mut v1047: R<2>;
	let mut v1048: R<1>;
	let mut v933: R<1>;
	let mut v936: R<1>;
	let mut v938: R<1>;
	let mut v944: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v945: bool;
	let mut v1042: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v953: R<1>;
	let mut v955: R<1>;
	let mut v961: R<1>;
	let mut v962: bool;
	let mut v965: R<1>;
	let mut v967: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (cx.fp as u64 + 7936);
	v94 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v96 = (cx.fp as u64 + 62464);
	{ let f = [(v96 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v28)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v103 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v121 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v126 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v121, splat(v126 as u32));
			v128 = v127;
			v129 = bic_r(v28, v128);
			v130 = any(&v129);
			if v130 {
				'b8: {
					v133 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v134 = (v133 != 0u32);
					if v134 {
						v149 = splat(if v134 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v145 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v147 = bsl_r(v129, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v149 = v147;
						break 'b8;
					}
				}
				v150 = bsl_r(v129, v149, v127);
				v137 = v150;
				break 'b7;
			} else {
				v137 = v127;
				break 'b7;
			}
		}
		v138 = v137;
		v139 = and_r(v28, v138);
		v140 = bic_r(v28, v139);
		v141 = any(&v140);
		if v141 {
			v153 = cne_r(v121, splat(0u32 as u32));
			v154 = and_r(v140, v153);
			v155 = orr_r(v139, v154);
			v156 = bic_r(v140, v155);
			v157 = any(&v156);
			if v157 {
				'b15: {
					v160 = fla(cx.fp as u64 + 19968, 208);
					v161 = fla(cx.fp as u64 + 26624, 208);
					v163 = splat(if ((v110 == v110)) { u32::MAX } else { 0 });
					v164 = bic_r(v156, v163);
					v165 = any(&v164);
					if v165 {
						i8c07052169919586(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, splat64(v93 as u64), splat64(v110 as u64));
						v169 = fla(cx.fp as u64 + 59904, 208);
						cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 59904), &v156, 208);
						break 'b15;
					} else {
						ia31befaf92bbd0f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v110);
						v173 = (cx.fp as u64 + 59904);
						cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v173 as u64); 8], &v156, 208);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v156, 208);
				v178 = (((v107.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, v93, v178);
				v180 = iddb39ac71a517c88(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v156, splat64(v93 as u64), splat64(v110 as u64));
				v182 = (((v179.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v184 = (((v179.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v186 = (((v179.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v187 = v179.wrapping_add(504u64);
				v188 = (((v187 as u64)) as *const u32).read_unaligned();
				(v190, v191, v192) = (v156, splat(0u32 as u32), splat(v58 as u32));
				'l16: loop {
					'b21: {
						v193 = any(&v190);
						if v193 {
							v196 = clt_r(v191, v180);
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								'b28: {
									v202 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v191));
									v205 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v202), 1);
									v206 = add_r(v202, splat(4u32 as u32));
									v209 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v206), 1);
									v210 = add_r(v202, splat(12u32 as u32));
									v213 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v197, v210), 1);
									v214 = ceq_r(v213, splat(0u32 as u32));
									v217 = and_r(v214, cgt_r(v209, splat(0u32 as u32)));
									v218 = and_r(v197, v217);
									v219 = any(&v218);
									if v219 {
										'b32: {
											v223 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v205));
											v226 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v223), 1);
											v227 = add_r(v226, splat(20u32 as u32));
											v230 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v218, v227), 1);
											v231 = cne_r(v230, splat(0u32 as u32));
											v232 = v231;
											v233 = and_r(v218, v232);
											v234 = any(&v233);
											if v234 {
												v250 = (words1(v226)[first(&v233)] as u32);
												v251 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v233, v179, v250);
												v252 = bsl_r(v233, splat(if v251 { u32::MAX } else { 0 }), v231);
												v255 = v252;
												break 'b32;
											} else {
												v255 = v231;
												break 'b32;
											}
										}
										v256 = bsl_r(v218, v255, splat(if false { u32::MAX } else { 0 }));
										v237 = v256;
										break 'b28;
									} else {
										v237 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v238 = add_r(v202, splat(8u32 as u32));
								v240 = add64(splat64(v179 as u64), cat_w(v238, R([vdupq_n_u32(0); 1])));
								v241 = v237;
								v242 = and_r(v197, v241);
								v243 = bic_r(v197, v241);
								v245 = bsl_r(v243, splat(0u32 as u32), bsl_r(v242, splat(1u32 as u32), v192));
								{ let i = words1(v238); stj_u32(v197, v245, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v247 = bic_r(v197, v155);
								v248 = any(&v247);
								if v248 {
									v259 = bsl_r(v247, add_r(v191, splat(1u32 as u32)), v191);
									(v190, v191, v192) = (v247, v259, v245);
									continue 'l16;
								} else {
									(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
									break 'b21;
								}
							} else {
								(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
								break 'b21;
							}
						} else {
							(v262, v263, v264) = (v156, splat(0u32 as u32), splat(v58 as u32));
							break 'b21;
						}
					}
					'l21: loop {
						'b31: {
							v265 = any(&v262);
							if v265 {
								v268 = clt_r(v263, v180);
								v269 = and_r(v262, v268);
								v270 = any(&v269);
								if v270 {
									'b39: {
										v274 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v263));
										v275 = add_r(v274, splat(8u32 as u32));
										v277 = add64(splat64(v179 as u64), cat_w(v275, R([vdupq_n_u32(0); 1])));
										v278 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v269, v275), 1);
										v280 = cne_r(and_r(v278, splat(1u32 as u32)), splat(0u32 as u32));
										v281 = v280;
										v282 = and_r(v269, v281);
										v283 = any(&v282);
										if v283 {
											v288 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v274), 1);
											v290 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v288));
											v293 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v290), 1);
											v294 = add_r(v293, splat(8u32 as u32));
											v297 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v282, v294), 1);
											v298 = bsl_r(v282, v297, v264);
											v299 = (words1(v180)[first(&v282)] as u32);
											v300 = (words1(v298)[first(&v282)] as u32);
											v301 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v282, v179, v299, v186, v300, v300);
											v302 = bsl_r(v282, splat(if v301 { u32::MAX } else { 0 }), v280);
											(v305, v306) = (v302, v298);
											break 'b39;
										} else {
											(v305, v306) = (v280, v264);
											break 'b39;
										}
									}
									'b49: {
										v307 = v305;
										v308 = and_r(v269, v307);
										v309 = any(&v308);
										if v309 {
											v311 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v308, v275), 1);
											{ let i = words1(v275); stj_u32(v308, orr_r(v311, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v316 = bic_r(v269, v155);
									v317 = any(&v316);
									if v317 {
										v320 = bsl_r(v316, add_r(v263, splat(1u32 as u32)), v263);
										(v262, v263, v264) = (v316, v320, v306);
										continue 'l21;
									} else {
										(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b31;
									}
								} else {
									(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b31;
								}
							} else {
								(v323, v324, v325) = (v156, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b31;
							}
						}
						'l31: loop {
							'b42: {
								v326 = any(&v323);
								if v326 {
									v329 = clt_r(v324, v180);
									v330 = and_r(v323, v329);
									v331 = any(&v330);
									if v331 {
										'b50: {
											v335 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v324));
											v336 = add_r(v335, splat(12u32 as u32));
											v339 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v330, v336), 1);
											v340 = ceq_r(v339, splat(0u32 as u32));
											v341 = v340;
											v342 = and_r(v330, v341);
											v343 = add_r(v335, splat(4u32 as u32));
											v346 = ld_u32(base_on(&v342, 0u64.wrapping_add((v179 as u64))), ix_on(v342, v343), 1);
											v349 = bsl_r(v330, and_r(v340, cgt_r(v346, splat(0u32 as u32))), v325);
											v350 = v349;
											v351 = and_r(v330, v350);
											v352 = any(&v351);
											if v352 {
												v355 = (words1(v180)[first(&v351)] as u32);
												v356 = (words1(v324)[first(&v351)] as u32);
												v357 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v351, v179, v355, v186, v356);
												v358 = bsl_r(v351, splat(if v357 { u32::MAX } else { 0 }), v349);
												v361 = v358;
												break 'b50;
											} else {
												v361 = v349;
												break 'b50;
											}
										}
										'b62: {
											v362 = v361;
											v363 = and_r(v330, v362);
											v364 = any(&v363);
											if v364 {
												v366 = add_r(v335, splat(8u32 as u32));
												v368 = add64(splat64(v179 as u64), cat_w(v366, R([vdupq_n_u32(0); 1])));
												v369 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v363, v366), 1);
												{ let i = words1(v366); stj_u32(v363, orr_r(v369, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v374 = bic_r(v330, v155);
										v375 = any(&v374);
										if v375 {
											v378 = bsl_r(v374, add_r(v324, splat(1u32 as u32)), v324);
											(v323, v324, v325) = (v374, v378, v349);
											continue 'l31;
										} else {
											(v381, v382) = (v156, splat(0u32 as u32));
											break 'b42;
										}
									} else {
										(v381, v382) = (v156, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v381, v382) = (v156, splat(0u32 as u32));
									break 'b42;
								}
							}
							'l42: loop {
								'b53: {
									v383 = any(&v381);
									if v383 {
										v386 = clt_r(v382, v180);
										v387 = and_r(v381, v386);
										v388 = any(&v387);
										if v388 {
											'b63: {
												v392 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v382));
												v393 = add_r(v392, splat(8u32 as u32));
												v396 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v387, v393), 1);
												v399 = cne_r(and_r(v396, splat(8u32 as u32)), splat(0u32 as u32));
												v400 = and_r(v387, v399);
												v401 = any(&v400);
												if v401 {
													v404 = add_r(v392, splat(12u32 as u32));
													{ let i = words1(v404); stj_u32(v400, splat(9u32 as u32), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v410 = bic_r(v387, v155);
											v411 = any(&v410);
											if v411 {
												v414 = bsl_r(v410, add_r(v382, splat(1u32 as u32)), v382);
												(v381, v382) = (v410, v414);
												continue 'l42;
											} else {
												(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v156, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v426 = any(&v417);
										if v426 {
											v435 = clt_r(v418, v180);
											v436 = and_r(v417, v435);
											v437 = any(&v436);
											if v437 {
												'b76: {
													v441 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v418));
													v444 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v441), 1);
													v445 = add_r(v441, splat(4u32 as u32));
													v448 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v445), 1);
													v449 = add_r(v441, splat(12u32 as u32));
													v452 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v436, v449), 1);
													v454 = cne_r(v452, splat(0u32 as u32));
													v455 = and_r(v436, v454);
													v456 = bic_r(v436, v455);
													v457 = bic_r(v456, v155);
													v458 = any(&v457);
													if v458 {
														v461 = (words1(v180)[first(&v457)] as u32);
														v462 = (words1(v418)[first(&v457)] as u32);
														v463 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v457, v179, v461, v186, v462);
														(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v457, splat(0u32 as u32), v419, v420, v421, v422, v423, v424, v425);
														'l75: loop {
															v485 = any(&v476);
															if v485 {
																v488 = clt_r(v477, v448);
																v489 = and_r(v476, v488);
																v490 = any(&v489);
																if v490 {
																	'b95: {
																		v495 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(v444, v477)));
																		v498 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v489, v495), 1);
																		v499 = add_r(v498, splat(20u32 as u32));
																		v502 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v489, v499), 1);
																		v504 = ceq_r(v502, splat(0u32 as u32));
																		v505 = and_r(v489, v504);
																		v506 = bsl_r(v505, splat(0u32 as u32), v478);
																		v507 = bic_r(v489, v505);
																		v509 = ceq_r(v502, splat(2u32 as u32));
																		v510 = and_r(v507, v509);
																		v511 = bsl_r(v510, splat(3u32 as u32), v506);
																		v512 = orr_r(v505, v510);
																		v513 = bic_r(v507, v512);
																		v514 = add_r(v498, splat(16u32 as u32));
																		v517 = ld_u32(base_on(&v513, 0u64.wrapping_add((v179 as u64))), ix_on(v513, v514), 1);
																		v519 = ceq_r(v517, splat(4294967295u32 as u32));
																		v520 = and_r(v513, v519);
																		v521 = bic_r(v513, v519);
																		v523 = bsl_r(v521, splat(2u32 as u32), bsl_r(v520, splat(1u32 as u32), v479));
																		v524 = bsl_r(v513, v523, v511);
																		if v463 {
																			v528 = bsl_r(v489, ceq_r(v524, splat(3u32 as u32)), splat(if v463 { u32::MAX } else { 0 }));
																			v531 = v528;
																			break 'b95;
																		} else {
																			v531 = splat(if v463 { u32::MAX } else { 0 });
																			break 'b95;
																		}
																	}
																	'b106: {
																		v532 = v531;
																		v533 = and_r(v489, v532);
																		v534 = bic_r(v489, v533);
																		v535 = bic_r(v534, v155);
																		v536 = any(&v535);
																		if v536 {
																			'b113: {
																				v539 = ceq_r(v524, splat(0u32 as u32));
																				v540 = and_r(v535, v539);
																				v541 = bic_r(v535, v539);
																				v543 = bsl_r(v540, add_r(v480, splat(1u32 as u32)), v480);
																				v545 = ceq_r(v524, splat(1u32 as u32));
																				v546 = and_r(v541, v545);
																				v547 = bic_r(v541, v545);
																				v549 = bsl_r(v546, add_r(v481, splat(1u32 as u32)), v481);
																				v550 = ceq_r(v524, splat(2u32 as u32));
																				v551 = v550;
																				v552 = and_r(v547, v551);
																				v553 = bic_r(v547, v551);
																				v555 = bsl_r(v552, add_r(v482, splat(1u32 as u32)), v482);
																				v557 = bsl_r(v553, add_r(v483, splat(1u32 as u32)), v483);
																				v558 = and_r(v535, v551);
																				v559 = any(&v558);
																				if v559 {
																					'b120: {
																						v571 = add_r(add_r(v498, splat(48u32 as u32)), splat(4u32 as u32));
																						v574 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v558, v571), 1);
																						v575 = add_r(v498, splat(8u32 as u32));
																						v578 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v558, v575), 1);
																						v579 = ceq_r(v574, v578);
																						v580 = v579;
																						v581 = bic_r(v558, v580);
																						v582 = any(&v581);
																						if v582 {
																							v591 = (words1(v180)[first(&v581)] as u32);
																							v592 = (words1(v574)[first(&v581)] as u32);
																							v593 = (words1(v578)[first(&v581)] as u32);
																							v594 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v581, v179, v591, v186, v592, v593);
																							v595 = bsl_r(v581, splat(if v594 { u32::MAX } else { 0 }), v579);
																							v598 = v595;
																							break 'b120;
																						} else {
																							v598 = v579;
																							break 'b120;
																						}
																					}
																					v599 = bsl_r(v558, v598, v550);
																					v585 = v599;
																					break 'b113;
																				} else {
																					v585 = v550;
																					break 'b113;
																				}
																			}
																			v586 = v585;
																			v587 = and_r(v535, v586);
																			v589 = bsl_r(v587, add_r(v484, splat(1u32 as u32)), v484);
																			(v562, v563, v564, v565, v566) = (v543, v549, v555, v557, v589);
																			break 'b106;
																		} else {
																			(v562, v563, v564, v565, v566) = (v480, v481, v482, v483, v484);
																			break 'b106;
																		}
																	}
																	v567 = bic_r(v489, v155);
																	v568 = any(&v567);
																	if v568 {
																		v602 = bsl_r(v567, add_r(v477, splat(1u32 as u32)), v477);
																		(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v567, v602, v524, v523, v562, v563, v564, v565, v566);
																		continue 'l75;
																	} else {
																		(v466, v467, v468, v469, v470, v471, v472) = (v524, v523, v562, v563, v564, v565, v566);
																		break 'b76;
																	}
																} else {
																	(v466, v467, v468, v469, v470, v471, v472) = (v478, v479, v480, v481, v482, v483, v484);
																	break 'b76;
																}
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v478, v479, v480, v481, v482, v483, v484);
																break 'b76;
															}
														}
													} else {
														(v466, v467, v468, v469, v470, v471, v472) = (v419, v420, v421, v422, v423, v424, v425);
														break 'b76;
													}
												}
												v473 = bic_r(v436, v155);
												v474 = any(&v473);
												if v474 {
													v606 = bsl_r(v473, add_r(v418, splat(1u32 as u32)), v418);
													(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v473, v606, v466, v467, v468, v469, v470, v471, v472);
													continue 'l53;
												} else {
													(v428, v429, v430, v431, v432) = (v468, v469, v470, v472, v471);
													break 'b66;
												}
											} else {
												(v428, v429, v430, v431, v432) = (v421, v422, v423, v425, v424);
												break 'b66;
											}
										} else {
											(v428, v429, v430, v431, v432) = (v421, v422, v423, v425, v424);
											break 'b66;
										}
									}
									if v157 {
										v610 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v428));
										v612 = add_r(v610, mul_r(splat(4u32 as u32), v429));
										v614 = add_r(v612, mul_r(splat(4u32 as u32), v430));
										(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v156, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v431, splat(0u32 as u32), splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v633 = any(&v617);
												if v633 {
													v644 = clt_r(v618, v180);
													v645 = and_r(v617, v644);
													v646 = any(&v645);
													if v646 {
														'b96: {
															v650 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v618));
															v653 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v650), 1);
															v654 = add_r(v650, splat(4u32 as u32));
															v657 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v654), 1);
															v658 = add_r(v650, splat(12u32 as u32));
															v661 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v645, v658), 1);
															v663 = cne_r(v661, splat(0u32 as u32));
															v664 = and_r(v645, v663);
															v665 = any(&v664);
															if v665 {
																v669 = bsl_r(v664, add_r(v619, splat(1u32 as u32)), v619);
																v670 = fla(cx.fp as u64 + 20144, 208);
																v671 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v672 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v664, v93, v671, v618, 0u32);
																v673 = lo::<1, 2>(v672);
																v674 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																v675 = icb3ef3c12dc0fc73(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v664, v93, v674, v618, 1u32);
																v676 = lo::<1, 2>(v675);
																v677 = ceq_r(v620, splat(0u32 as u32));
																v679 = orr_r(v677, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v673.0[r]), vreinterpretq_s32_u32(v621.0[r])))));
																v680 = ceq_r(v673, v621);
																v684 = orr_r(v679, and_r(v680, clt_r(v676, v622)));
																v685 = and_r(v664, v684);
																v686 = bsl_r(v685, v673, v621);
																v687 = bsl_r(v685, v676, v622);
																v688 = bsl_r(v685, v661, v620);
																(v691, v692, v693, v694, v695) = (v664, v669, v688, v686, v687);
																break 'b96;
															} else {
																(v691, v692, v693, v694, v695) = (v60, v619, v620, v621, v622);
																break 'b96;
															}
														}
														'b108: {
															v696 = bic_r(v645, v691);
															v697 = bic_r(v696, v155);
															v698 = any(&v697);
															if v698 {
																v700 = (words1(v180)[first(&v697)] as u32);
																v701 = (words1(v618)[first(&v697)] as u32);
																v702 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v697, v179, v700, v186, v701);
																(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v697, splat(0u32 as u32), v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
																'l107: loop {
																	v730 = any(&v718);
																	if v730 {
																		v733 = clt_r(v719, v657);
																		v734 = and_r(v718, v733);
																		v735 = any(&v734);
																		if v735 {
																			'b125: {
																				v738 = add_r(v653, v719);
																				v740 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v738));
																				v743 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v740), 1);
																				v744 = add_r(v743, splat(24u32 as u32));
																				v747 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v744), 1);
																				v748 = add_r(v743, splat(48u32 as u32));
																				v749 = add_r(v743, splat(20u32 as u32));
																				v752 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v734, v749), 1);
																				v754 = ceq_r(v752, splat(0u32 as u32));
																				v755 = and_r(v734, v754);
																				v756 = bsl_r(v755, splat(0u32 as u32), v720);
																				v757 = bic_r(v734, v755);
																				v759 = ceq_r(v752, splat(2u32 as u32));
																				v760 = and_r(v757, v759);
																				v761 = bsl_r(v760, splat(3u32 as u32), v756);
																				v762 = orr_r(v755, v760);
																				v763 = bic_r(v757, v762);
																				v764 = add_r(v743, splat(16u32 as u32));
																				v767 = ld_u32(base_on(&v763, 0u64.wrapping_add((v179 as u64))), ix_on(v763, v764), 1);
																				v769 = ceq_r(v767, splat(4294967295u32 as u32));
																				v770 = and_r(v763, v769);
																				v771 = bic_r(v763, v769);
																				v773 = bsl_r(v771, splat(2u32 as u32), bsl_r(v770, splat(1u32 as u32), v721));
																				v774 = bsl_r(v763, v773, v761);
																				if v702 {
																					v778 = bsl_r(v734, ceq_r(v774, splat(3u32 as u32)), splat(if v702 { u32::MAX } else { 0 }));
																					v781 = v778;
																					break 'b125;
																				} else {
																					v781 = splat(if v702 { u32::MAX } else { 0 });
																					break 'b125;
																				}
																			}
																			'b129: {
																				v782 = v781;
																				v783 = and_r(v734, v782);
																				v784 = bic_r(v734, v783);
																				v785 = bic_r(v784, v155);
																				v786 = any(&v785);
																				if v786 {
																					v788 = add_r(v743, splat(8u32 as u32));
																					v790 = add64(splat64(v179 as u64), cat_w(v788, R([vdupq_n_u32(0); 1])));
																					v791 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v788), 1);
																					(v805, v806, v807) = (v785, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l128: loop {
																						'b136: {
																							v808 = any(&v805);
																							if v808 {
																								v836 = clt_r(v806, splat(8u32 as u32));
																								v839 = and_r(v836, ceq_r(v807, splat(4294967295u32 as u32)));
																								v840 = and_r(v805, v839);
																								v841 = any(&v840);
																								if v841 {
																									v844 = cne_r(v791, splat(0u32 as u32));
																									v845 = v844;
																									v846 = and_r(v840, v845);
																									v849 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v806)));
																									v852 = ld_u32(base_on(&v846, 0u64.wrapping_add((v179 as u64))), ix_on(v846, v849), 1);
																									v855 = and_r(v844, ceq_r(v852, v791));
																									v856 = and_r(v840, v855);
																									v857 = bsl_r(v856, v806, v807);
																									v858 = bic_r(v840, v155);
																									v859 = any(&v858);
																									if v859 {
																										v863 = bsl_r(v858, add_r(v806, splat(1u32 as u32)), v806);
																										(v805, v806, v807) = (v858, v863, v857);
																										continue 'l128;
																									} else {
																										v810 = v857;
																										break 'b136;
																									}
																								} else {
																									v810 = v807;
																									break 'b136;
																								}
																							} else {
																								v810 = v807;
																								break 'b136;
																							}
																						}
																						'b141: {
																							v811 = add_r(v743, splat(44u32 as u32));
																							{ let i = words1(v811); stj_u32(v785, v810, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v815 = ceq_r(v810, splat(4294967295u32 as u32));
																							v816 = ceq_r(v774, splat(0u32 as u32));
																							v818 = and_r(v815, v816);
																							v819 = and_r(v785, v818);
																							v821 = bsl_r(v819, add_r(v722, splat(1u32 as u32)), v722);
																							v822 = add_r(v743, splat(28u32 as u32));
																							v824 = add64(splat64(v179 as u64), cat_w(v822, R([vdupq_n_u32(0); 1])));
																							v825 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v822), 1);
																							v827 = cgt_r(v825, v723);
																							v828 = and_r(v785, v827);
																							v829 = ld_u32(base_on(&v828, 0u64.wrapping_add((v179 as u64))), ix_on(v828, v822), 1);
																							v830 = bsl_r(v828, v829, v723);
																							v831 = v816;
																							v832 = and_r(v785, v831);
																							v833 = bic_r(v785, v831);
																							v834 = any(&v832);
																							if v834 {
																								v867 = bsl_r(v832, add_r(v724, splat(1u32 as u32)), v724);
																								v869 = add_r(splat(v188 as u32), mul_r(splat(4u32 as u32), v724));
																								{ let i = words1(v869); stj_u32(v832, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v875 = v867;
																								break 'b141;
																							} else {
																								v875 = v724;
																								break 'b141;
																							}
																						}
																						'b146: {
																							v876 = any(&v833);
																							if v876 {
																								'b147: {
																									v879 = ceq_r(v774, splat(1u32 as u32));
																									v880 = and_r(v833, v879);
																									v881 = bic_r(v833, v879);
																									v882 = any(&v880);
																									if v882 {
																										v891 = bsl_r(v880, add_r(v725, splat(1u32 as u32)), v725);
																										v893 = add_r(v610, mul_r(splat(4u32 as u32), v725));
																										{ let i = words1(v893); stj_u32(v880, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v899 = v891;
																										break 'b147;
																									} else {
																										v899 = v725;
																										break 'b147;
																									}
																								}
																								v900 = any(&v881);
																								if v900 {
																									'b160: {
																										v902 = ceq_r(v774, splat(2u32 as u32));
																										v903 = v902;
																										v904 = and_r(v881, v903);
																										v905 = any(&v904);
																										if v905 {
																											'b165: {
																												v908 = add_r(v748, splat(4u32 as u32));
																												v911 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v904, v908), 1);
																												v912 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v904, v788), 1);
																												v913 = ceq_r(v911, v912);
																												v914 = v913;
																												v915 = bic_r(v904, v914);
																												v916 = any(&v915);
																												if v916 {
																													v925 = (words1(v180)[first(&v915)] as u32);
																													v926 = (words1(v911)[first(&v915)] as u32);
																													v927 = (words1(v912)[first(&v915)] as u32);
																													v928 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v915, v179, v925, v186, v926, v927);
																													v929 = bsl_r(v915, splat(if v928 { u32::MAX } else { 0 }), v913);
																													v932 = v929;
																													break 'b165;
																												} else {
																													v932 = v913;
																													break 'b165;
																												}
																											}
																											v933 = bsl_r(v904, v932, v902);
																											v919 = v933;
																											break 'b160;
																										} else {
																											v919 = v902;
																											break 'b160;
																										}
																									}
																									'b169: {
																										v920 = v919;
																										v921 = and_r(v881, v920);
																										v922 = bic_r(v881, v920);
																										v923 = any(&v921);
																										if v923 {
																											v936 = bsl_r(v921, add_r(v726, splat(1u32 as u32)), v726);
																											v938 = add_r(v612, mul_r(splat(4u32 as u32), v726));
																											{ let i = words1(v938); stj_u32(v921, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v944 = v936;
																											break 'b169;
																										} else {
																											v944 = v726;
																											break 'b169;
																										}
																									}
																									v945 = any(&v922);
																									if v945 {
																										'b176: {
																											v947 = and_r(v922, v903);
																											v948 = bic_r(v922, v903);
																											v949 = any(&v947);
																											if v949 {
																												v953 = bsl_r(v947, add_r(v727, splat(1u32 as u32)), v727);
																												v955 = add_r(v612, mul_r(splat(4u32 as u32), v727));
																												{ let i = words1(v955); stj_u32(v947, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v961 = v953;
																												break 'b176;
																											} else {
																												v961 = v727;
																												break 'b176;
																											}
																										}
																										v962 = any(&v948);
																										if v962 {
																											v965 = bsl_r(v948, add_r(v728, splat(1u32 as u32)), v728);
																											v967 = add_r(v614, mul_r(splat(4u32 as u32), v728));
																											{ let i = words1(v967); stj_u32(v948, v738, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v885, v886, v887, v888) = (v899, v944, v961, v965);
																											break 'b146;
																										} else {
																											(v885, v886, v887, v888) = (v899, v944, v961, v728);
																											break 'b146;
																										}
																									} else {
																										(v885, v886, v887, v888) = (v899, v944, v727, v728);
																										break 'b146;
																									}
																								} else {
																									(v885, v886, v887, v888) = (v899, v726, v727, v728);
																									break 'b146;
																								}
																							} else {
																								(v885, v886, v887, v888) = (v725, v726, v727, v728);
																								break 'b146;
																							}
																						}
																						(v973, v974, v975, v976) = (v785, splat(0u32 as u32), v748, v729);
																						'l148: loop {
																							'b157: {
																								v977 = any(&v973);
																								if v977 {
																									v983 = clt_r(v974, v747);
																									v984 = and_r(v973, v983);
																									v985 = any(&v984);
																									if v985 {
																										'b168: {
																											v990 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v975), 1);
																											v991 = add_r(v975, splat(4u32 as u32));
																											v994 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v991), 1);
																											v995 = add_r(v975, splat(8u32 as u32));
																											v998 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v995), 1);
																											v999 = add_r(v975, splat(12u32 as u32));
																											v1002 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v999), 1);
																											v1003 = add_r(v975, splat(28u32 as u32));
																											v1006 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v984, v1003), 1);
																											v1007 = cne_r(v990, splat(5u32 as u32));
																											v1009 = and_r(v1007, cne_r(v990, splat(7u32 as u32)));
																											v1012 = and_r(v1009, ceq_r(and_r(v1002, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1014 = and_r(v1012, cne_r(v1006, splat(0u32 as u32)));
																											v1015 = v1014;
																											v1016 = and_r(v984, v1015);
																											v1017 = any(&v1016);
																											if v1017 {
																												v1021 = orr_r(v998, R(core::array::from_fn(|r| vshlq_u32(v1006.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1022 = (words1(v994)[first(&v1016)] as u32);
																												v1023 = (words1(v1021)[first(&v1016)] as u32);
																												v1024 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1016, v179, v182, v184, v1022, v1023);
																												v1025 = bsl_r(v1016, splat(if v1024 { u32::MAX } else { 0 }), v1014);
																												v1028 = v1025;
																												break 'b168;
																											} else {
																												v1028 = v1014;
																												break 'b168;
																											}
																										}
																										v1029 = v1028;
																										v1030 = and_r(v984, v1029);
																										v1032 = bsl_r(v1030, add_r(v976, splat(1u32 as u32)), v976);
																										v1037 = bsl_r(v984, add_r(v975, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v998)))), v975);
																										v1038 = bic_r(v984, v155);
																										v1039 = any(&v1038);
																										if v1039 {
																											v1042 = bsl_r(v1038, add_r(v974, splat(1u32 as u32)), v974);
																											(v973, v974, v975, v976) = (v1038, v1042, v1037, v1032);
																											continue 'l148;
																										} else {
																											(v979, v980) = (v1037, v1032);
																											break 'b157;
																										}
																									} else {
																										(v979, v980) = (v975, v976);
																										break 'b157;
																									}
																								} else {
																									(v979, v980) = (v975, v976);
																									break 'b157;
																								}
																							}
																							if v702 {
																								v1045 = add_r(v979, splat(12u32 as u32));
																								v1047 = add64(splat64(v179 as u64), cat_w(v1045, R([vdupq_n_u32(0); 1])));
																								v1048 = ld_u32((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v785, v1045), 1);
																								{ let i = words1(v1045); stj_u32(v785, orr_r(v1048, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v794, v795, v796, v797, v798, v799, v800, v801) = (v821, v830, v875, v885, v886, v887, v888, v980);
																								break 'b129;
																							} else {
																								(v794, v795, v796, v797, v798, v799, v800, v801) = (v821, v830, v875, v885, v886, v887, v888, v980);
																								break 'b129;
																							}
																						}
																					}
																				} else {
																					(v794, v795, v796, v797, v798, v799, v800, v801) = (v722, v723, v724, v725, v726, v727, v728, v729);
																					break 'b129;
																				}
																			}
																			v802 = bic_r(v734, v155);
																			v803 = any(&v802);
																			if v803 {
																				v1054 = bsl_r(v802, add_r(v719, splat(1u32 as u32)), v719);
																				(v718, v719, v720, v721, v722, v723, v724, v725, v726, v727, v728, v729) = (v802, v1054, v774, v773, v794, v795, v796, v797, v798, v799, v800, v801);
																				continue 'l107;
																			} else {
																				(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v774, v773, v794, v795, v796, v797, v798, v799, v800, v801);
																				break 'b108;
																			}
																		} else {
																			(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																			break 'b108;
																		}
																	} else {
																		(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v720, v721, v722, v723, v724, v725, v726, v727, v728, v729);
																		break 'b108;
																	}
																}
															} else {
																(v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
																break 'b108;
															}
														}
														v715 = bic_r(v645, v155);
														v716 = any(&v715);
														if v716 {
															v1058 = bsl_r(v715, add_r(v618, splat(1u32 as u32)), v618);
															(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v715, v1058, v692, v693, v694, v695, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714);
															continue 'l77;
														} else {
															(v635, v636, v637, v638, v639, v640, v641) = (v714, v692, v708, v707, v693, v694, v695);
															break 'b88;
														}
													} else {
														(v635, v636, v637, v638, v639, v640, v641) = (v632, v619, v626, v625, v620, v621, v622);
														break 'b88;
													}
												} else {
													(v635, v636, v637, v638, v639, v640, v641) = (v632, v619, v626, v625, v620, v621, v622);
													break 'b88;
												}
											}
											if v157 {
												'b103: {
													(((v179.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v635)[last(&v156)] as u32));
													(((v179.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v636)[last(&v156)] as u32));
													(((v179.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v637)[last(&v156)] as u32));
													(((v179.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v428)[last(&v156)] as u32));
													(((v187 as u64)) as *mut u32).write_unaligned(v188);
													(((v179.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v156)] as u32));
													(((v179.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v156)] as u32));
													(((v179.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v156)] as u32));
													(((v179.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v612)[last(&v156)] as u32));
													(((v179.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v432)[last(&v156)] as u32));
													(((v179.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v614)[last(&v156)] as u32));
													(((v179.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v638)[last(&v156)] as u32));
													(((v179.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v431)[last(&v156)] as u32));
													v1087 = cne_r(v639, splat(0u32 as u32));
													v1088 = and_r(v156, v1087);
													v1089 = any(&v1088);
													if v1089 {
														(((v179.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v639)[last(&v1088)] as u32));
														(((v179.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v640)[last(&v1088)] as i32));
														(((v179.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v641)[last(&v1088)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1100 = v118.wrapping_add(408u64);
												v1102 = (((v179.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1100 as u64)) as *mut u32).write_unaligned(v1102.wrapping_sub(320u32));
												v1106 = cne_r(v636, splat(0u32 as u32));
												v1107 = and_r(v156, v1106);
												v1108 = any(&v1107);
												if v1108 {
													v1110 = v118.wrapping_add(360u64);
													(((v1110 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v639))[last(&v1107)] as u32));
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
	}
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5bc0bdb04252e5a(cx: Cx) {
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
	i295899f74dce63a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c8fd4fa12a7a84(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i4fae30445d3e08b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i4fae30445d3e08b8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = i3bcacb247f48eeb1(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i098f00c767462d3d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `runs_net_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5e2d9be170ab347(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6028c13a2918406(cx: Cx) {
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
	i6f01965814db8936(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if611ac99791f9739(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v3: R<1>;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	'b5: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(8u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v31 = add64(a0, splat64(44u64 as u64));
				v32 = lda_u32(v31, v0);
				v33 = ceq_r(v32, splat(4u32 as u32));
				v34 = v33;
				v35 = and_r(v0, v34);
				v37 = lda_u32(add64(a0, splat64(36u64 as u64)), v35);
				v40 = and_r(v33, ceq_r(v37, splat(1u32 as u32)));
				v41 = and_r(v0, v40);
				v42 = any(&v41);
				if v42 {
					v48 = ceq_r(v30, splat(1u32 as u32));
					v49 = v48;
					v50 = and_r(v41, v49);
					v51 = lda_u64(v22, v50);
					v57 = lda_u32(add64(v51, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v59 = lda_u32(add64(a0, splat64(40u64 as u64)), v50);
					v61 = and_r(v48, ceq_r(v57, v59));
					(v64, v65) = (v41, v61);
					break 'b6;
				} else {
					(v64, v65) = (v3, splat(if v13 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v66 = bic_r(v0, v64);
			v67 = lda_u32(v31, v66);
			v69 = ceq_r(v67, splat(4u32 as u32));
			v70 = and_r(v66, v69);
			v72 = bsl_r(v70, ceq_r(v30, splat(3u32 as u32)), v65);
			v73 = orr_r(v64, v70);
			v74 = bic_r(v66, v73);
			v76 = bsl_r(v74, ceq_r(v30, splat(0u32 as u32)), v72);
			v46 = v76;
			break 'b5;
		} else {
			v44 = icd57392b283eeafe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if65b22d837e82410(cx: Cx) {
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
	idc1ec176551623c2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6baea0647d1fe76(cx: Cx) {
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
	idd3e8aa1c24dc863(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6ff2810b3881631(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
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
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if745e570d8861c89(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v149: u32;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	v21 = k;
	v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = fla(cx.fp as u64 + 6216, 80);
	v31 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	{ let i = words1(iota(0)); stj_u64(v21, splat64(v31 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b5: {
			v37 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6196, 80);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v128 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 > 0u32);
				v132 = v129;
				break 'b5;
			} else {
				v132 = v48;
				break 'b5;
			}
		}
		'b8: {
			if v132 {
				v135 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v138 = v135;
				break 'b8;
			} else {
				v138 = 4294967295u32;
				break 'b8;
			}
		}
		'b11: {
			{ let i = words1(iota(0)); stj_u32(v21, splat(v138 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v140 = fla(cx.fp as u64 + 6188, 80);
			v141 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v142 = i27e0bf1315d40efb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v141);
			{ let i = words1(iota(0)); stj_u32(v21, v142, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v144 = fla(cx.fp as u64 + 6192, 80);
			v145 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v147 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v147 < v149)) {
				v154 = v147;
				break 'b11;
			} else {
				v154 = v149;
				break 'b11;
			}
		}
		{ let i = words1(iota(0)); stj_u32(v21, add_r(v145, splat(v154 as u32)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v157 = fla(cx.fp as u64 + 6200, 80);
		v158 = v29.wrapping_add(344u64);
		v159 = (((v158 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v159 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v161 = fla(cx.fp as u64 + 6204, 80);
		v163 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v163 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v165 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v158.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6176, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v170 = fla(cx.fp as u64 + 6184, 80);
		{ let i = words1(iota(0)); stj_u32(v21, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 8704, 80);
		cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 6144), &v21, 80);
		return ;
	} else {
		v50 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 6144, 80);
		v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v54 as u64))) as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 6152, 80);
		v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v60 as u64))) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 6160, 80);
		v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v66 as u64))) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v70 = fla(cx.fp as u64 + 6188, 80);
		v71 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v21);
		{ let i = words1(iota(0)); stj_u32(v21, v73, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 6184, 80);
		v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v77 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v79 = fla(cx.fp as u64 + 6176, 80);
		v80 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = and_r(v21, v82);
		v84 = v29.wrapping_add(392u64);
		v85 = (((base_on(&v83, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		v88 = and_r(v81, splat(if ((v85 != 0u64)) { u32::MAX } else { 0 }));
		v89 = and_r(v21, v88);
		v90 = bic_r(v21, v88);
		v91 = (((base_on(&v89, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, bsl_w(v90, splat64(0u64 as u64), splat64(v29.wrapping_add(((v91 as u64))) as u64)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v96 = fla(cx.fp as u64 + 6192, 80);
		v97 = id5d40b1f59d4dba5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, splat64(v29 as u64));
		{ let i = words1(iota(0)); stj_u32(v21, v97, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 6196, 80);
		v100 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v102 = lda_u32(add64(v100, splat64(4u64 as u64)), v21);
		v105 = cne_r(and_r(v102, splat(64u32 as u32)), splat(0u32 as u32));
		v106 = and_r(v21, v105);
		v107 = bic_r(v21, v105);
		v108 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v110 = lda_u32(add64(v108, splat64(208u64 as u64)), v106);
		{ let i = words1(iota(0)); stj_u32(v21, bsl_r(v107, splat(4294967295u32 as u32), v110), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6200, 80);
		v114 = v29.wrapping_add(432u64);
		v115 = (((v114 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v115 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v117 = fla(cx.fp as u64 + 6204, 80);
		v119 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v119 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v121 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v114.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v124 = fla(cx.fp as u64 + 8704, 80);
		cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 6144), &v21, 80);
		return ;
	}
}

/// `state_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if777e31731de1395(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = ceq_r(a1, splat(4294967295u32 as u32));
			v14 = bic_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla(cx.fp as u64 + 5888, 80);
					v22 = (l64(a0)[first(&v14)] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						ie3c8f1b9e696ec49(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, a0, a1);
						v30 = fla(cx.fp as u64 + 17920, 80);
						cpyb((cx.fp as u64 + 5888), (cx.fp as u64 + 17920), &v14, 80);
						break 'b8;
					} else {
						ib0cff2155b45e686(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v14, v22, a1);
						v34 = fla(cx.fp as u64 + 17920, 80);
						cpyb((cx.fp as u64 + 5888), (cx.fp as u64 + 17920), &v14, 80);
						break 'b8;
					}
				}
				v38 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v39 = bsl_r(v14, v38, splat(0u32 as u32));
				v19 = v39;
				break 'b5;
			} else {
				v19 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v17 = i222c47861c161e09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7a3703b6df8677c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v33: R<1>;
	let mut v58: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
	'l1: loop {
		'b6: {
			v29 = any(&v24);
			if v29 {
				v37 = cle_r(v25, splat(v22 as u32));
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v42 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v38, splat64(a0 as u64), splat(a1 as u32), v25);
					v43 = add_r(v42, splat(24u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v43), 1);
					v47 = bsl_r(v38, v46, v26);
					v49 = ceq_r(v47, a2);
					v50 = and_r(v38, v49);
					v51 = bsl_r(v50, v42, v27);
					v52 = orr_r(v28, v50);
					v53 = bic_r(v38, v52);
					v54 = any(&v53);
					if v54 {
						v58 = bsl_r(v53, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27, v28) = (v53, v58, v47, v51, v52);
						continue 'l1;
					} else {
						(v31, v32) = (v52, v51);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v1, v31);
		return bsl_r(v33, splat(4294967295u32 as u32), v32);
	}
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7fe831f3f88891a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_columns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if805c62db663345c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v32: u32;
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
			v30 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i7b3ab3aea877805d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if82c976ab858300b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
			v126 = ic83a5d3c3daa8ab0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, splat64(v118 as u64), splat64(v124 as u64), splat64(v121 as u64), v85, v125, 1u32);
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
						i64cd8e412ca97cf5(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, splat64(v138 as u64), splat64(v141 as u64), 8u32, v143, v145);
						v158 = fla(cx.fp as u64 + 27648, 48);
						cpyb((cx.fp as u64 + 22272), (cx.fp as u64 + 27648), &v131, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
						v162 = (cx.fp as u64 + 27648);
						cpy(at((cx.fp as u64 + 22272), iota(0), 48), [(v162 as u64); 8], &v131, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22272), &v131, 48);
				v167 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v167);
				v170 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v170);
				v172 = (((v122 as u64)) as *const u32).read_unaligned();
				v173 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v172);
				v174 = (((v136 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v174);
				v176 = ic5a2bd446b1ac265(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, splat64(v57 as u64), splat64(v118 as u64), splat64(v168 as u64), splat64(v171 as u64), splat64(v173 as u64), splat64(v175 as u64), v135, splat64(v121 as u64), v85, v126, 1u32, splat64(0u64 as u64), splat(0u32 as u32));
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

