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
pub(super) unsafe fn if6de8fc11c6cfbf6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v256: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v241: u32;
	let mut v242: bool;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v316: bool;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v291: bool;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v372: bool;
	let mut v301: R<1>;
	let mut v345: u32;
	let mut v346: bool;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v415: bool;
	let mut v310: R<1>;
	let mut v355: R<1>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v393: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v430: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v367: R<1>;
	let mut v403: R<1>;
	let mut v450: u32;
	let mut v451: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v473: bool;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v622: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v593: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v658: R<1>;
	let mut v659: u64;
	let mut v660: u32;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v666: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<1>;
	let mut v671: u32;
	let mut v673: R<1>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v704: u32;
	let mut v705: bool;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v1102: u64;
	let mut v1104: u32;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v573: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v733: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v1112: u64;
	let mut v579: u32;
	let mut v580: u32;
	let mut v581: bool;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v589: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v1060: R<1>;
	let mut v586: R<1>;
	let mut v741: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v781: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v791: R<1>;
	let mut v793: R<2>;
	let mut v794: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v811: bool;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v813: R<1>;
	let mut v1056: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v852: R<1>;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v814: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v827: R<2>;
	let mut v828: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v866: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v902: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v903: bool;
	let mut v979: bool;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v911: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v922: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: bool;
	let mut v928: u32;
	let mut v929: u32;
	let mut v930: bool;
	let mut v931: R<1>;
	let mut v934: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v1023: R<1>;
	let mut v1024: u32;
	let mut v1025: u32;
	let mut v1026: bool;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1047: R<1>;
	let mut v1049: R<2>;
	let mut v1050: R<1>;
	let mut v935: R<1>;
	let mut v938: R<1>;
	let mut v940: R<1>;
	let mut v946: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v947: bool;
	let mut v1044: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v955: R<1>;
	let mut v957: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v967: R<1>;
	let mut v969: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				v161 = (cx.fp as u64).wrapping_add(19968);
				v162 = (cx.fp as u64).wrapping_add(26624);
				i798404389f09bf9b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = i88bfc9619ca7e0e3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v177 = v169.wrapping_add(504u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				(v181, v182, v183) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l13: loop {
					'b18: {
						v184 = any(&v181);
						if v184 {
							v187 = clt_r(v182, splat(v170 as u32));
							v188 = and_r(v181, v187);
							v189 = any(&v188);
							if v189 {
								'b25: {
									v193 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v182));
									v196 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v193), 1);
									v197 = add_r(v193, splat(4u32 as u32));
									v200 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v197), 1);
									v201 = add_r(v193, splat(12u32 as u32));
									v204 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v201), 1);
									v205 = ceq_r(v204, splat(0u32 as u32));
									v208 = and_r(v205, cgt_r(v200, splat(0u32 as u32)));
									v209 = and_r(v188, v208);
									v210 = any(&v209);
									if v210 {
										'b29: {
											v214 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v196));
											v217 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v214), 1);
											v218 = add_r(v217, splat(20u32 as u32));
											v221 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v218), 1);
											v222 = cne_r(v221, splat(0u32 as u32));
											v223 = v222;
											v224 = and_r(v209, v223);
											v225 = any(&v224);
											if v225 {
												v241 = (words1(v217)[first(&v224) & 7] as u32);
												v242 = i2a0c3f557608b1c6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v169, v241);
												v243 = bsl_r(v224, splat(if v242 { u32::MAX } else { 0 }), v222);
												v246 = v243;
												break 'b29;
											} else {
												v246 = v222;
												break 'b29;
											}
										}
										v247 = bsl_r(v209, v246, splat(if false { u32::MAX } else { 0 }));
										v228 = v247;
										break 'b25;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v229 = add_r(v193, splat(8u32 as u32));
								v231 = add64(splat64(v169 as u64), cat_w(v229, R([vdupq_n_u32(0); 1])));
								v232 = v228;
								v233 = and_r(v188, v232);
								v234 = bic_r(v188, v232);
								v236 = bsl_r(v234, splat(0u32 as u32), bsl_r(v233, splat(1u32 as u32), v183));
								{ let i = words1(v229); stj_u32(v188, v236, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v238 = bic_r(v188, v156);
								v239 = any(&v238);
								if v239 {
									v250 = bsl_r(v238, add_r(v182, splat(1u32 as u32)), v182);
									(v181, v182, v183) = (v238, v250, v236);
									continue 'l13;
								} else {
									(v253, v254, v255) = (v157, splat(0u32 as u32), splat(v58 as u32));
									break 'b18;
								}
							} else {
								(v253, v254, v255) = (v157, splat(0u32 as u32), splat(v58 as u32));
								break 'b18;
							}
						} else {
							(v253, v254, v255) = (v157, splat(0u32 as u32), splat(v58 as u32));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v256 = any(&v253);
							if v256 {
								v259 = clt_r(v254, splat(v170 as u32));
								v260 = and_r(v253, v259);
								v261 = any(&v260);
								if v261 {
									'b36: {
										v265 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v254));
										v266 = add_r(v265, splat(8u32 as u32));
										v268 = add64(splat64(v169 as u64), cat_w(v266, R([vdupq_n_u32(0); 1])));
										v269 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v260, v266), 1);
										v271 = cne_r(and_r(v269, splat(1u32 as u32)), splat(0u32 as u32));
										v272 = v271;
										v273 = and_r(v260, v272);
										v274 = any(&v273);
										if v274 {
											v279 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v273, v265), 1);
											v281 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v279));
											v284 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v273, v281), 1);
											v285 = add_r(v284, splat(8u32 as u32));
											v288 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v273, v285), 1);
											v289 = bsl_r(v273, v288, v255);
											v290 = (words1(v289)[first(&v273) & 7] as u32);
											v291 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v273, v169, v170, v176, v290, v290);
											v292 = bsl_r(v273, splat(if v291 { u32::MAX } else { 0 }), v271);
											(v295, v296) = (v292, v289);
											break 'b36;
										} else {
											(v295, v296) = (v271, v255);
											break 'b36;
										}
									}
									'b46: {
										v297 = v295;
										v298 = and_r(v260, v297);
										v299 = any(&v298);
										if v299 {
											v301 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v298, v266), 1);
											{ let i = words1(v266); stj_u32(v298, orr_r(v301, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v306 = bic_r(v260, v156);
									v307 = any(&v306);
									if v307 {
										v310 = bsl_r(v306, add_r(v254, splat(1u32 as u32)), v254);
										(v253, v254, v255) = (v306, v310, v296);
										continue 'l18;
									} else {
										(v313, v314, v315) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v313, v314, v315) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v313, v314, v315) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v316 = any(&v313);
								if v316 {
									v319 = clt_r(v314, splat(v170 as u32));
									v320 = and_r(v313, v319);
									v321 = any(&v320);
									if v321 {
										'b47: {
											v325 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v314));
											v326 = add_r(v325, splat(12u32 as u32));
											v329 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v320, v326), 1);
											v330 = ceq_r(v329, splat(0u32 as u32));
											v331 = v330;
											v332 = and_r(v320, v331);
											v333 = add_r(v325, splat(4u32 as u32));
											v336 = ld_u32(base_on(&v332, 0u64.wrapping_add((v169 as u64))), ix_on(v332, v333), 1);
											v339 = bsl_r(v320, and_r(v330, cgt_r(v336, splat(0u32 as u32))), v315);
											v340 = v339;
											v341 = and_r(v320, v340);
											v342 = any(&v341);
											if v342 {
												v345 = (words1(v314)[first(&v341) & 7] as u32);
												v346 = i36bb80b3bc7cc456(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v341, v169, v170, v176, v345);
												v347 = bsl_r(v341, splat(if v346 { u32::MAX } else { 0 }), v339);
												v350 = v347;
												break 'b47;
											} else {
												v350 = v339;
												break 'b47;
											}
										}
										'b59: {
											v351 = v350;
											v352 = and_r(v320, v351);
											v353 = any(&v352);
											if v353 {
												v355 = add_r(v325, splat(8u32 as u32));
												v357 = add64(splat64(v169 as u64), cat_w(v355, R([vdupq_n_u32(0); 1])));
												v358 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v352, v355), 1);
												{ let i = words1(v355); stj_u32(v352, orr_r(v358, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v363 = bic_r(v320, v156);
										v364 = any(&v363);
										if v364 {
											v367 = bsl_r(v363, add_r(v314, splat(1u32 as u32)), v314);
											(v313, v314, v315) = (v363, v367, v339);
											continue 'l28;
										} else {
											(v370, v371) = (v157, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v370, v371) = (v157, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v370, v371) = (v157, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v372 = any(&v370);
									if v372 {
										v375 = clt_r(v371, splat(v170 as u32));
										v376 = and_r(v370, v375);
										v377 = any(&v376);
										if v377 {
											'b60: {
												v381 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v371));
												v382 = add_r(v381, splat(8u32 as u32));
												v385 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v376, v382), 1);
												v388 = cne_r(and_r(v385, splat(8u32 as u32)), splat(0u32 as u32));
												v389 = and_r(v376, v388);
												v390 = any(&v389);
												if v390 {
													v393 = add_r(v381, splat(12u32 as u32));
													{ let i = words1(v393); stj_u32(v389, splat(9u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v399 = bic_r(v376, v156);
											v400 = any(&v399);
											if v400 {
												v403 = bsl_r(v399, add_r(v371, splat(1u32 as u32)), v371);
												(v370, v371) = (v399, v403);
												continue 'l39;
											} else {
												(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v415 = any(&v406);
										if v415 {
											v424 = clt_r(v407, splat(v170 as u32));
											v425 = and_r(v406, v424);
											v426 = any(&v425);
											if v426 {
												'b73: {
													v430 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v407));
													v433 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v425, v430), 1);
													v434 = add_r(v430, splat(4u32 as u32));
													v437 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v425, v434), 1);
													v438 = add_r(v430, splat(12u32 as u32));
													v441 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v425, v438), 1);
													v443 = cne_r(v441, splat(0u32 as u32));
													v444 = and_r(v425, v443);
													v445 = bic_r(v425, v444);
													v446 = bic_r(v445, v156);
													v447 = any(&v446);
													if v447 {
														v450 = (words1(v407)[first(&v446) & 7] as u32);
														v451 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v446, v169, v170, v176, v450);
														(v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v446, splat(0u32 as u32), v408, v409, v410, v411, v412, v413, v414);
														'l72: loop {
															v473 = any(&v464);
															if v473 {
																v476 = clt_r(v465, v437);
																v477 = and_r(v464, v476);
																v478 = any(&v477);
																if v478 {
																	'b92: {
																		v483 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(v433, v465)));
																		v486 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v477, v483), 1);
																		v487 = add_r(v486, splat(20u32 as u32));
																		v490 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v477, v487), 1);
																		v492 = ceq_r(v490, splat(0u32 as u32));
																		v493 = and_r(v477, v492);
																		v494 = bsl_r(v493, splat(0u32 as u32), v466);
																		v495 = bic_r(v477, v493);
																		v497 = ceq_r(v490, splat(2u32 as u32));
																		v498 = and_r(v495, v497);
																		v499 = bsl_r(v498, splat(3u32 as u32), v494);
																		v500 = orr_r(v493, v498);
																		v501 = bic_r(v495, v500);
																		v502 = add_r(v486, splat(16u32 as u32));
																		v505 = ld_u32(base_on(&v501, 0u64.wrapping_add((v169 as u64))), ix_on(v501, v502), 1);
																		v507 = ceq_r(v505, splat(4294967295u32 as u32));
																		v508 = and_r(v501, v507);
																		v509 = bic_r(v501, v507);
																		v511 = bsl_r(v509, splat(2u32 as u32), bsl_r(v508, splat(1u32 as u32), v467));
																		v512 = bsl_r(v501, v511, v499);
																		if v451 {
																			v516 = bsl_r(v477, ceq_r(v512, splat(3u32 as u32)), splat(if v451 { u32::MAX } else { 0 }));
																			v519 = v516;
																			break 'b92;
																		} else {
																			v519 = splat(if v451 { u32::MAX } else { 0 });
																			break 'b92;
																		}
																	}
																	'b103: {
																		v520 = v519;
																		v521 = and_r(v477, v520);
																		v522 = bic_r(v477, v521);
																		v523 = bic_r(v522, v156);
																		v524 = any(&v523);
																		if v524 {
																			'b110: {
																				v527 = ceq_r(v512, splat(0u32 as u32));
																				v528 = and_r(v523, v527);
																				v529 = bic_r(v523, v527);
																				v531 = bsl_r(v528, add_r(v468, splat(1u32 as u32)), v468);
																				v533 = ceq_r(v512, splat(1u32 as u32));
																				v534 = and_r(v529, v533);
																				v535 = bic_r(v529, v533);
																				v537 = bsl_r(v534, add_r(v469, splat(1u32 as u32)), v469);
																				v538 = ceq_r(v512, splat(2u32 as u32));
																				v539 = v538;
																				v540 = and_r(v535, v539);
																				v541 = bic_r(v535, v539);
																				v543 = bsl_r(v540, add_r(v470, splat(1u32 as u32)), v470);
																				v545 = bsl_r(v541, add_r(v471, splat(1u32 as u32)), v471);
																				v546 = and_r(v523, v539);
																				v547 = any(&v546);
																				if v547 {
																					'b117: {
																						v559 = add_r(add_r(v486, splat(48u32 as u32)), splat(4u32 as u32));
																						v562 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v546, v559), 1);
																						v563 = add_r(v486, splat(8u32 as u32));
																						v566 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v546, v563), 1);
																						v567 = ceq_r(v562, v566);
																						v568 = v567;
																						v569 = bic_r(v546, v568);
																						v570 = any(&v569);
																						if v570 {
																							v579 = (words1(v562)[first(&v569) & 7] as u32);
																							v580 = (words1(v566)[first(&v569) & 7] as u32);
																							v581 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v569, v169, v170, v176, v579, v580);
																							v582 = bsl_r(v569, splat(if v581 { u32::MAX } else { 0 }), v567);
																							v585 = v582;
																							break 'b117;
																						} else {
																							v585 = v567;
																							break 'b117;
																						}
																					}
																					v586 = bsl_r(v546, v585, v538);
																					v573 = v586;
																					break 'b110;
																				} else {
																					v573 = v538;
																					break 'b110;
																				}
																			}
																			v574 = v573;
																			v575 = and_r(v523, v574);
																			v577 = bsl_r(v575, add_r(v472, splat(1u32 as u32)), v472);
																			(v550, v551, v552, v553, v554) = (v531, v537, v543, v545, v577);
																			break 'b103;
																		} else {
																			(v550, v551, v552, v553, v554) = (v468, v469, v470, v471, v472);
																			break 'b103;
																		}
																	}
																	v555 = bic_r(v477, v156);
																	v556 = any(&v555);
																	if v556 {
																		v589 = bsl_r(v555, add_r(v465, splat(1u32 as u32)), v465);
																		(v464, v465, v466, v467, v468, v469, v470, v471, v472) = (v555, v589, v512, v511, v550, v551, v552, v553, v554);
																		continue 'l72;
																	} else {
																		(v454, v455, v456, v457, v458, v459, v460) = (v512, v511, v550, v551, v552, v553, v554);
																		break 'b73;
																	}
																} else {
																	(v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472);
																	break 'b73;
																}
															} else {
																(v454, v455, v456, v457, v458, v459, v460) = (v466, v467, v468, v469, v470, v471, v472);
																break 'b73;
															}
														}
													} else {
														(v454, v455, v456, v457, v458, v459, v460) = (v408, v409, v410, v411, v412, v413, v414);
														break 'b73;
													}
												}
												v461 = bic_r(v425, v156);
												v462 = any(&v461);
												if v462 {
													v593 = bsl_r(v461, add_r(v407, splat(1u32 as u32)), v407);
													(v406, v407, v408, v409, v410, v411, v412, v413, v414) = (v461, v593, v454, v455, v456, v457, v458, v459, v460);
													continue 'l50;
												} else {
													(v417, v418, v419, v420, v421) = (v456, v457, v458, v460, v459);
													break 'b63;
												}
											} else {
												(v417, v418, v419, v420, v421) = (v410, v411, v412, v414, v413);
												break 'b63;
											}
										} else {
											(v417, v418, v419, v420, v421) = (v410, v411, v412, v414, v413);
											break 'b63;
										}
									}
									if v158 {
										v597 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v417));
										v599 = add_r(v597, mul_r(splat(4u32 as u32), v418));
										v601 = add_r(v599, mul_r(splat(4u32 as u32), v419));
										(v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v420, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v622 = any(&v604);
												if v622 {
													v633 = clt_r(v605, splat(v170 as u32));
													v634 = and_r(v604, v633);
													v635 = any(&v634);
													if v635 {
														'b93: {
															v639 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v605));
															v642 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v634, v639), 1);
															v643 = add_r(v639, splat(4u32 as u32));
															v646 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v634, v643), 1);
															v647 = add_r(v639, splat(12u32 as u32));
															v650 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v634, v647), 1);
															v652 = cne_r(v650, splat(0u32 as u32));
															v653 = and_r(v634, v652);
															v654 = any(&v653);
															if v654 {
																v658 = bsl_r(v653, add_r(v606, splat(1u32 as u32)), v606);
																v659 = (cx.fp as u64).wrapping_add(20144);
																v660 = (((v659 as u64)) as *const u32).read_unaligned();
																v661 = fla((cx.fp as u64).wrapping_add(45568), 176);
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 8], &v653, 176);
																v663 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, splat(v660 as u32), v605);
																v664 = fla((cx.fp as u64).wrapping_add(51968), 80);
																i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, v663);
																v666 = fla((cx.fp as u64).wrapping_add(64000), 80);
																cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v653, 80);
																v668 = ibbc3e68d3e190c07(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v664, v605, splat(0u32 as u32));
																v669 = bsl_w(v653, v668, v607);
																v670 = lo::<1, 2>(v669);
																v671 = (((v659 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 8], &v653, 176);
																v673 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, splat(v671 as u32), v605);
																i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, v673);
																cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v653, 80);
																v676 = ibbc3e68d3e190c07(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v664, v605, splat(1u32 as u32));
																v677 = bsl_w(v653, v676, v608);
																v678 = lo::<1, 2>(v677);
																v679 = ceq_r(v609, splat(0u32 as u32));
																v681 = orr_r(v679, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v670.0[r]), vreinterpretq_s32_u32(v610.0[r])))));
																v682 = ceq_r(v670, v610);
																v686 = orr_r(v681, and_r(v682, clt_r(v678, v611)));
																v687 = and_r(v653, v686);
																v688 = bsl_r(v687, v670, v610);
																v689 = bsl_r(v687, v678, v611);
																v690 = bsl_r(v687, v650, v609);
																(v693, v694, v695, v696, v697, v698, v699) = (v653, v658, v669, v677, v690, v688, v689);
																break 'b93;
															} else {
																(v693, v694, v695, v696, v697, v698, v699) = (v60, v606, v607, v608, v609, v610, v611);
																break 'b93;
															}
														}
														'b105: {
															v700 = bic_r(v634, v693);
															v701 = bic_r(v700, v156);
															v702 = any(&v701);
															if v702 {
																v704 = (words1(v605)[first(&v701) & 7] as u32);
																v705 = ibe48561a3e8105a2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v701, v169, v170, v176, v704);
																(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v701, splat(0u32 as u32), v612, v613, v614, v615, v616, v617, v618, v619, v620, v621);
																'l104: loop {
																	v733 = any(&v721);
																	if v733 {
																		v736 = clt_r(v722, v646);
																		v737 = and_r(v721, v736);
																		v738 = any(&v737);
																		if v738 {
																			'b122: {
																				v741 = add_r(v642, v722);
																				v743 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v741));
																				v746 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v737, v743), 1);
																				v747 = add_r(v746, splat(24u32 as u32));
																				v750 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v737, v747), 1);
																				v751 = add_r(v746, splat(48u32 as u32));
																				v752 = add_r(v746, splat(20u32 as u32));
																				v755 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v737, v752), 1);
																				v757 = ceq_r(v755, splat(0u32 as u32));
																				v758 = and_r(v737, v757);
																				v759 = bsl_r(v758, splat(0u32 as u32), v723);
																				v760 = bic_r(v737, v758);
																				v762 = ceq_r(v755, splat(2u32 as u32));
																				v763 = and_r(v760, v762);
																				v764 = bsl_r(v763, splat(3u32 as u32), v759);
																				v765 = orr_r(v758, v763);
																				v766 = bic_r(v760, v765);
																				v767 = add_r(v746, splat(16u32 as u32));
																				v770 = ld_u32(base_on(&v766, 0u64.wrapping_add((v169 as u64))), ix_on(v766, v767), 1);
																				v772 = ceq_r(v770, splat(4294967295u32 as u32));
																				v773 = and_r(v766, v772);
																				v774 = bic_r(v766, v772);
																				v776 = bsl_r(v774, splat(2u32 as u32), bsl_r(v773, splat(1u32 as u32), v724));
																				v777 = bsl_r(v766, v776, v764);
																				if v705 {
																					v781 = bsl_r(v737, ceq_r(v777, splat(3u32 as u32)), splat(if v705 { u32::MAX } else { 0 }));
																					v784 = v781;
																					break 'b122;
																				} else {
																					v784 = splat(if v705 { u32::MAX } else { 0 });
																					break 'b122;
																				}
																			}
																			'b126: {
																				v785 = v784;
																				v786 = and_r(v737, v785);
																				v787 = bic_r(v737, v786);
																				v788 = bic_r(v787, v156);
																				v789 = any(&v788);
																				if v789 {
																					v791 = add_r(v746, splat(8u32 as u32));
																					v793 = add64(splat64(v169 as u64), cat_w(v791, R([vdupq_n_u32(0); 1])));
																					v794 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v788, v791), 1);
																					(v808, v809, v810) = (v788, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l125: loop {
																						'b133: {
																							v811 = any(&v808);
																							if v811 {
																								v839 = clt_r(v809, splat(8u32 as u32));
																								v842 = and_r(v839, ceq_r(v810, splat(4294967295u32 as u32)));
																								v843 = and_r(v808, v842);
																								v844 = any(&v843);
																								if v844 {
																									v847 = cne_r(v794, splat(0u32 as u32));
																									v848 = v847;
																									v849 = and_r(v843, v848);
																									v852 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v809)));
																									v855 = ld_u32(base_on(&v849, 0u64.wrapping_add((v169 as u64))), ix_on(v849, v852), 1);
																									v858 = and_r(v847, ceq_r(v855, v794));
																									v859 = and_r(v843, v858);
																									v860 = bsl_r(v859, v809, v810);
																									v861 = bic_r(v843, v156);
																									v862 = any(&v861);
																									if v862 {
																										v866 = bsl_r(v861, add_r(v809, splat(1u32 as u32)), v809);
																										(v808, v809, v810) = (v861, v866, v860);
																										continue 'l125;
																									} else {
																										v813 = v860;
																										break 'b133;
																									}
																								} else {
																									v813 = v810;
																									break 'b133;
																								}
																							} else {
																								v813 = v810;
																								break 'b133;
																							}
																						}
																						'b138: {
																							v814 = add_r(v746, splat(44u32 as u32));
																							{ let i = words1(v814); stj_u32(v788, v813, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v818 = ceq_r(v813, splat(4294967295u32 as u32));
																							v819 = ceq_r(v777, splat(0u32 as u32));
																							v821 = and_r(v818, v819);
																							v822 = and_r(v788, v821);
																							v824 = bsl_r(v822, add_r(v725, splat(1u32 as u32)), v725);
																							v825 = add_r(v746, splat(28u32 as u32));
																							v827 = add64(splat64(v169 as u64), cat_w(v825, R([vdupq_n_u32(0); 1])));
																							v828 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v788, v825), 1);
																							v830 = cgt_r(v828, v726);
																							v831 = and_r(v788, v830);
																							v832 = ld_u32(base_on(&v831, 0u64.wrapping_add((v169 as u64))), ix_on(v831, v825), 1);
																							v833 = bsl_r(v831, v832, v726);
																							v834 = v819;
																							v835 = and_r(v788, v834);
																							v836 = bic_r(v788, v834);
																							v837 = any(&v835);
																							if v837 {
																								v870 = bsl_r(v835, add_r(v727, splat(1u32 as u32)), v727);
																								v872 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v727));
																								{ let i = words1(v872); stj_u32(v835, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v878 = v870;
																								break 'b138;
																							} else {
																								v878 = v727;
																								break 'b138;
																							}
																						}
																						'b143: {
																							v879 = any(&v836);
																							if v879 {
																								'b144: {
																									v882 = ceq_r(v777, splat(1u32 as u32));
																									v883 = and_r(v836, v882);
																									v884 = bic_r(v836, v882);
																									v885 = any(&v883);
																									if v885 {
																										v894 = bsl_r(v883, add_r(v728, splat(1u32 as u32)), v728);
																										v896 = add_r(v597, mul_r(splat(4u32 as u32), v728));
																										{ let i = words1(v896); stj_u32(v883, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										v902 = v894;
																										break 'b144;
																									} else {
																										v902 = v728;
																										break 'b144;
																									}
																								}
																								v903 = any(&v884);
																								if v903 {
																									'b157: {
																										v905 = ceq_r(v777, splat(2u32 as u32));
																										v906 = v905;
																										v907 = and_r(v884, v906);
																										v908 = any(&v907);
																										if v908 {
																											'b162: {
																												v911 = add_r(v751, splat(4u32 as u32));
																												v914 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v907, v911), 1);
																												v915 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v907, v791), 1);
																												v916 = ceq_r(v914, v915);
																												v917 = v916;
																												v918 = bic_r(v907, v917);
																												v919 = any(&v918);
																												if v919 {
																													v928 = (words1(v914)[first(&v918) & 7] as u32);
																													v929 = (words1(v915)[first(&v918) & 7] as u32);
																													v930 = i7188d1705309eff1(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v918, v169, v170, v176, v928, v929);
																													v931 = bsl_r(v918, splat(if v930 { u32::MAX } else { 0 }), v916);
																													v934 = v931;
																													break 'b162;
																												} else {
																													v934 = v916;
																													break 'b162;
																												}
																											}
																											v935 = bsl_r(v907, v934, v905);
																											v922 = v935;
																											break 'b157;
																										} else {
																											v922 = v905;
																											break 'b157;
																										}
																									}
																									'b166: {
																										v923 = v922;
																										v924 = and_r(v884, v923);
																										v925 = bic_r(v884, v923);
																										v926 = any(&v924);
																										if v926 {
																											v938 = bsl_r(v924, add_r(v729, splat(1u32 as u32)), v729);
																											v940 = add_r(v599, mul_r(splat(4u32 as u32), v729));
																											{ let i = words1(v940); stj_u32(v924, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v946 = v938;
																											break 'b166;
																										} else {
																											v946 = v729;
																											break 'b166;
																										}
																									}
																									v947 = any(&v925);
																									if v947 {
																										'b173: {
																											v949 = and_r(v925, v906);
																											v950 = bic_r(v925, v906);
																											v951 = any(&v949);
																											if v951 {
																												v955 = bsl_r(v949, add_r(v730, splat(1u32 as u32)), v730);
																												v957 = add_r(v599, mul_r(splat(4u32 as u32), v730));
																												{ let i = words1(v957); stj_u32(v949, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v963 = v955;
																												break 'b173;
																											} else {
																												v963 = v730;
																												break 'b173;
																											}
																										}
																										v964 = any(&v950);
																										if v964 {
																											v967 = bsl_r(v950, add_r(v731, splat(1u32 as u32)), v731);
																											v969 = add_r(v601, mul_r(splat(4u32 as u32), v731));
																											{ let i = words1(v969); stj_u32(v950, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v888, v889, v890, v891) = (v902, v946, v963, v967);
																											break 'b143;
																										} else {
																											(v888, v889, v890, v891) = (v902, v946, v963, v731);
																											break 'b143;
																										}
																									} else {
																										(v888, v889, v890, v891) = (v902, v946, v730, v731);
																										break 'b143;
																									}
																								} else {
																									(v888, v889, v890, v891) = (v902, v729, v730, v731);
																									break 'b143;
																								}
																							} else {
																								(v888, v889, v890, v891) = (v728, v729, v730, v731);
																								break 'b143;
																							}
																						}
																						(v975, v976, v977, v978) = (v788, splat(0u32 as u32), v751, v732);
																						'l145: loop {
																							'b154: {
																								v979 = any(&v975);
																								if v979 {
																									v985 = clt_r(v976, v750);
																									v986 = and_r(v975, v985);
																									v987 = any(&v986);
																									if v987 {
																										'b165: {
																											v992 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v977), 1);
																											v993 = add_r(v977, splat(4u32 as u32));
																											v996 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v993), 1);
																											v997 = add_r(v977, splat(8u32 as u32));
																											v1000 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v997), 1);
																											v1001 = add_r(v977, splat(12u32 as u32));
																											v1004 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v1001), 1);
																											v1005 = add_r(v977, splat(28u32 as u32));
																											v1008 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v986, v1005), 1);
																											v1009 = cne_r(v992, splat(5u32 as u32));
																											v1011 = and_r(v1009, cne_r(v992, splat(7u32 as u32)));
																											v1014 = and_r(v1011, ceq_r(and_r(v1004, splat(255u32 as u32)), splat(255u32 as u32)));
																											v1016 = and_r(v1014, cne_r(v1008, splat(0u32 as u32)));
																											v1017 = v1016;
																											v1018 = and_r(v986, v1017);
																											v1019 = any(&v1018);
																											if v1019 {
																												v1023 = orr_r(v1000, R(core::array::from_fn(|r| vshlq_u32(v1008.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v1024 = (words1(v996)[first(&v1018) & 7] as u32);
																												v1025 = (words1(v1023)[first(&v1018) & 7] as u32);
																												v1026 = i002a1e15ec7d22af(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1018, v169, v172, v174, v1024, v1025);
																												v1027 = bsl_r(v1018, splat(if v1026 { u32::MAX } else { 0 }), v1016);
																												v1030 = v1027;
																												break 'b165;
																											} else {
																												v1030 = v1016;
																												break 'b165;
																											}
																										}
																										v1031 = v1030;
																										v1032 = and_r(v986, v1031);
																										v1034 = bsl_r(v1032, add_r(v978, splat(1u32 as u32)), v978);
																										v1039 = bsl_r(v986, add_r(v977, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1000)))), v977);
																										v1040 = bic_r(v986, v156);
																										v1041 = any(&v1040);
																										if v1041 {
																											v1044 = bsl_r(v1040, add_r(v976, splat(1u32 as u32)), v976);
																											(v975, v976, v977, v978) = (v1040, v1044, v1039, v1034);
																											continue 'l145;
																										} else {
																											(v981, v982) = (v1039, v1034);
																											break 'b154;
																										}
																									} else {
																										(v981, v982) = (v977, v978);
																										break 'b154;
																									}
																								} else {
																									(v981, v982) = (v977, v978);
																									break 'b154;
																								}
																							}
																							if v705 {
																								v1047 = add_r(v981, splat(12u32 as u32));
																								v1049 = add64(splat64(v169 as u64), cat_w(v1047, R([vdupq_n_u32(0); 1])));
																								v1050 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v788, v1047), 1);
																								{ let i = words1(v1047); stj_u32(v788, orr_r(v1050, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v982);
																								break 'b126;
																							} else {
																								(v797, v798, v799, v800, v801, v802, v803, v804) = (v824, v833, v878, v888, v889, v890, v891, v982);
																								break 'b126;
																							}
																						}
																					}
																				} else {
																					(v797, v798, v799, v800, v801, v802, v803, v804) = (v725, v726, v727, v728, v729, v730, v731, v732);
																					break 'b126;
																				}
																			}
																			v805 = bic_r(v737, v156);
																			v806 = any(&v805);
																			if v806 {
																				v1056 = bsl_r(v805, add_r(v722, splat(1u32 as u32)), v722);
																				(v721, v722, v723, v724, v725, v726, v727, v728, v729, v730, v731, v732) = (v805, v1056, v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																				continue 'l104;
																			} else {
																				(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v777, v776, v797, v798, v799, v800, v801, v802, v803, v804);
																				break 'b105;
																			}
																		} else {
																			(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																			break 'b105;
																		}
																	} else {
																		(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v723, v724, v725, v726, v727, v728, v729, v730, v731, v732);
																		break 'b105;
																	}
																}
															} else {
																(v708, v709, v710, v711, v712, v713, v714, v715, v716, v717) = (v612, v613, v614, v615, v616, v617, v618, v619, v620, v621);
																break 'b105;
															}
														}
														v718 = bic_r(v634, v156);
														v719 = any(&v718);
														if v719 {
															v1060 = bsl_r(v718, add_r(v605, splat(1u32 as u32)), v605);
															(v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621) = (v718, v1060, v694, v695, v696, v697, v698, v699, v708, v709, v710, v711, v712, v713, v714, v715, v716, v717);
															continue 'l74;
														} else {
															(v624, v625, v626, v627, v628, v629, v630) = (v717, v694, v711, v710, v697, v698, v699);
															break 'b85;
														}
													} else {
														(v624, v625, v626, v627, v628, v629, v630) = (v621, v606, v615, v614, v609, v610, v611);
														break 'b85;
													}
												} else {
													(v624, v625, v626, v627, v628, v629, v630) = (v621, v606, v615, v614, v609, v610, v611);
													break 'b85;
												}
											}
											if v158 {
												'b100: {
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v624)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v625)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v626)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v417)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v597)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v419)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v599)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v601)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v627)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v420)[last(&v157)] as u32));
													v1089 = cne_r(v628, splat(0u32 as u32));
													v1090 = and_r(v157, v1089);
													v1091 = any(&v1090);
													if v1091 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v1090)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v629)[last(&v1090)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v1090)] as u32));
														break 'b100;
													} else {
														break 'b100;
													}
												}
												v1102 = v119.wrapping_add(408u64);
												v1104 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1102 as u64)) as *mut u32).write_unaligned(v1104.wrapping_sub(320u32));
												v1108 = cne_r(v625, splat(0u32 as u32));
												v1109 = and_r(v157, v1108);
												v1110 = any(&v1109);
												if v1110 {
													v1112 = v119.wrapping_add(360u64);
													(((v1112 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v628))[last(&v1109)] as u32));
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

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6f96c072e29518c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i32b8a03b91aff0e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if727016684e71345(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i2931834f6d7fb064(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 7] as u32);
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

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7412588b2f00c8c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(0u64 as u64)), v3);
			v16 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<1, 2>(cat_w(v14, R([vdupq_n_u32(0); 1]))), splat(63)));
				v30 = i727053bfb68607b8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i932811da9dddee21(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if754b108c0718046(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = i799c3d3b78c7f4b5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned((words1(a1)[last(&v13)] as u32));
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v8, v6);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if77a30b23f83bbf2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v145: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v163: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v178: u32;
	let mut v204: u32;
	let mut v199: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v217: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v227: u64;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v246: u32;
	let mut v250: u32;
	let mut v232: u32;
	let mut v258: u32;
	let mut v253: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v335: u64;
	let mut v348: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: u32;
	let mut v358: u32;
	let mut v340: u32;
	let mut v366: u32;
	let mut v361: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v389: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: u32;
	let mut v412: u32;
	let mut v394: u32;
	let mut v420: u32;
	let mut v415: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v433: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u64;
	let mut v456: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v460: u32;
	let mut v462: u32;
	let mut v466: u32;
	let mut v448: u32;
	let mut v474: u32;
	let mut v469: u32;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v487: u32;
	let mut v490: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v497: u64;
	let mut v510: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v514: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v502: u32;
	let mut v523: u32;
	let mut v525: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v536: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v542: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v546: u64;
	let mut v551: u32;
	v13 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v13, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v13, v111);
		v113 = bic_r(v13, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v125 = v83.wrapping_add(16u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v126.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v132 = v80.wrapping_add(52u64);
						v133 = (((v132 as u64)) as *const u32).read_unaligned();
						v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v133);
						v136 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = v136.wrapping_add(128u32.wrapping_mul(v138.wrapping_mul(8u32).wrapping_add(0u32)));
						if v114 {
							v150 = 0u32;
							'l16: loop {
								v152 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v152);
								v154 = 4u32.wrapping_mul(v150);
								v157 = v153.wrapping_add(((344u32.wrapping_add(v154) as u64)));
								v158 = (((v132 as u64)) as *const u32).read_unaligned();
								v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v158);
								v163 = (((v159.wrapping_add(((v142.wrapping_add(v154) as u64))) as u64)) as *const u32).read_unaligned();
								(((v157 as u64)) as *mut u32).write_unaligned(v163);
								if v114 {
									v178 = v150.wrapping_add(1u32);
									if v114 {
										if ((v178 < 32u32)) {
											v150 = v178;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v166 = v80.wrapping_add(20u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v167);
					v169 = (((v66 as u64)) as *const u64).read_unaligned();
					v170 = (((v166 as u64)) as *const u32).read_unaligned();
					v171 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v169, v170);
					v173 = (((v171.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v168, v173);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v145 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v186 = v80.wrapping_add(52u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v187);
						v190 = (((v188.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v192 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v196 = v190.wrapping_add(128u32.wrapping_mul(v192.wrapping_mul(8u32).wrapping_add(1u32)));
						if v114 {
							v204 = 0u32;
							'l27: loop {
								v206 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v206);
								v208 = 4u32.wrapping_mul(v204);
								v211 = v207.wrapping_add(((344u32.wrapping_add(v208) as u64)));
								v212 = (((v186 as u64)) as *const u32).read_unaligned();
								v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v212);
								v217 = (((v213.wrapping_add(((v196.wrapping_add(v208) as u64))) as u64)) as *const u32).read_unaligned();
								(((v211 as u64)) as *mut u32).write_unaligned(v217);
								if v114 {
									v232 = v204.wrapping_add(1u32);
									if v114 {
										if ((v232 < 32u32)) {
											v204 = v232;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v220 = v80.wrapping_add(24u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v221);
					v223 = (((v66 as u64)) as *const u64).read_unaligned();
					v224 = (((v220 as u64)) as *const u32).read_unaligned();
					v225 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v223, v224);
					v227 = (((v225.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v222, v227);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v199 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v240 = v80.wrapping_add(52u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v241);
						v244 = (((v242.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v246 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v250 = v244.wrapping_add(128u32.wrapping_mul(v246.wrapping_mul(8u32).wrapping_add(2u32)));
						if v114 {
							v258 = 0u32;
							'l40: loop {
								v260 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v260);
								v262 = 4u32.wrapping_mul(v258);
								v265 = v261.wrapping_add(((344u32.wrapping_add(v262) as u64)));
								v266 = (((v240 as u64)) as *const u32).read_unaligned();
								v267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v266);
								v271 = (((v267.wrapping_add(((v250.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v271);
								if v114 {
									v286 = v258.wrapping_add(1u32);
									if v114 {
										if ((v286 < 32u32)) {
											v258 = v286;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v274 = v80.wrapping_add(28u64);
					v275 = (((v274 as u64)) as *const u32).read_unaligned();
					v276 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v275);
					v277 = (((v66 as u64)) as *const u64).read_unaligned();
					v278 = (((v274 as u64)) as *const u32).read_unaligned();
					v279 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v277, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v276, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v253 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v253.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v80.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v114 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v114 {
									v340 = v312.wrapping_add(1u32);
									if v114 {
										if ((v340 < 32u32)) {
											v312 = v340;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v328 = v80.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v329);
					v331 = (((v66 as u64)) as *const u64).read_unaligned();
					v332 = (((v328 as u64)) as *const u32).read_unaligned();
					v333 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v331, v332);
					v335 = (((v333.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v330, v335);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v348 = v80.wrapping_add(52u64);
						v349 = (((v348 as u64)) as *const u32).read_unaligned();
						v350 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v349);
						v352 = (((v350.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v354 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v358 = v352.wrapping_add(128u32.wrapping_mul(v354.wrapping_mul(8u32).wrapping_add(4u32)));
						if v114 {
							v366 = 0u32;
							'l66: loop {
								v368 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v369 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v368);
								v370 = 4u32.wrapping_mul(v366);
								v373 = v369.wrapping_add(((344u32.wrapping_add(v370) as u64)));
								v374 = (((v348 as u64)) as *const u32).read_unaligned();
								v375 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v374);
								v379 = (((v375.wrapping_add(((v358.wrapping_add(v370) as u64))) as u64)) as *const u32).read_unaligned();
								(((v373 as u64)) as *mut u32).write_unaligned(v379);
								if v114 {
									v394 = v366.wrapping_add(1u32);
									if v114 {
										if ((v394 < 32u32)) {
											v366 = v394;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v382 = v80.wrapping_add(36u64);
					v383 = (((v382 as u64)) as *const u32).read_unaligned();
					v384 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v383);
					v385 = (((v66 as u64)) as *const u64).read_unaligned();
					v386 = (((v382 as u64)) as *const u32).read_unaligned();
					v387 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v385, v386);
					v389 = (((v387.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v384, v389);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v361 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v361.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v402 = v80.wrapping_add(52u64);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v403);
						v406 = (((v404.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v408 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v412 = v406.wrapping_add(128u32.wrapping_mul(v408.wrapping_mul(8u32).wrapping_add(5u32)));
						if v114 {
							v420 = 0u32;
							'l79: loop {
								v422 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v423 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v422);
								v424 = 4u32.wrapping_mul(v420);
								v427 = v423.wrapping_add(((344u32.wrapping_add(v424) as u64)));
								v428 = (((v402 as u64)) as *const u32).read_unaligned();
								v429 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v428);
								v433 = (((v429.wrapping_add(((v412.wrapping_add(v424) as u64))) as u64)) as *const u32).read_unaligned();
								(((v427 as u64)) as *mut u32).write_unaligned(v433);
								if v114 {
									v448 = v420.wrapping_add(1u32);
									if v114 {
										if ((v448 < 32u32)) {
											v420 = v448;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v436 = v80.wrapping_add(40u64);
					v437 = (((v436 as u64)) as *const u32).read_unaligned();
					v438 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v437);
					v439 = (((v66 as u64)) as *const u64).read_unaligned();
					v440 = (((v436 as u64)) as *const u32).read_unaligned();
					v441 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v439, v440);
					v443 = (((v441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v438, v443);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v415 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v415.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v456 = v80.wrapping_add(52u64);
						v457 = (((v456 as u64)) as *const u32).read_unaligned();
						v458 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v457);
						v460 = (((v458.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v462 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v466 = v460.wrapping_add(128u32.wrapping_mul(v462.wrapping_mul(8u32).wrapping_add(6u32)));
						if v114 {
							v474 = 0u32;
							'l92: loop {
								v476 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v477 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v476);
								v478 = 4u32.wrapping_mul(v474);
								v481 = v477.wrapping_add(((344u32.wrapping_add(v478) as u64)));
								v482 = (((v456 as u64)) as *const u32).read_unaligned();
								v483 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v482);
								v487 = (((v483.wrapping_add(((v466.wrapping_add(v478) as u64))) as u64)) as *const u32).read_unaligned();
								(((v481 as u64)) as *mut u32).write_unaligned(v487);
								if v114 {
									v502 = v474.wrapping_add(1u32);
									if v114 {
										if ((v502 < 32u32)) {
											v474 = v502;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v490 = v80.wrapping_add(44u64);
					v491 = (((v490 as u64)) as *const u32).read_unaligned();
					v492 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v491);
					v493 = (((v66 as u64)) as *const u64).read_unaligned();
					v494 = (((v490 as u64)) as *const u32).read_unaligned();
					v495 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v493, v494);
					v497 = (((v495.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v492, v497);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v469 = (((v125 as u64)) as *const u32).read_unaligned();
			if ((((v469.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v510 = v80.wrapping_add(52u64);
					v511 = (((v510 as u64)) as *const u32).read_unaligned();
					v512 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v511);
					v514 = (((v512.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v516 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v520 = v514.wrapping_add(128u32.wrapping_mul(v516.wrapping_mul(8u32).wrapping_add(7u32)));
					if v114 {
						v523 = 0u32;
						'l104: loop {
							v525 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v526 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v525);
							v527 = 4u32.wrapping_mul(v523);
							v530 = v526.wrapping_add(((344u32.wrapping_add(v527) as u64)));
							v531 = (((v510 as u64)) as *const u32).read_unaligned();
							v532 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v531);
							v536 = (((v532.wrapping_add(((v520.wrapping_add(v527) as u64))) as u64)) as *const u32).read_unaligned();
							(((v530 as u64)) as *mut u32).write_unaligned(v536);
							if v114 {
								v551 = v523.wrapping_add(1u32);
								if v114 {
									if ((v551 < 32u32)) {
										v523 = v551;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v539 = v80.wrapping_add(48u64);
				v540 = (((v539 as u64)) as *const u32).read_unaligned();
				v541 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v540);
				v542 = (((v66 as u64)) as *const u64).read_unaligned();
				v543 = (((v539 as u64)) as *const u32).read_unaligned();
				v544 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v542, v543);
				v546 = (((v544.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v541, v546);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if784376706aa5140(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<2>;
	v0 = k;
	v6 = i8471c5fdd776fcfd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i9ceb5744e9fa177a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<1, 2>(v7)));
}

/// `ix_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7fb179e2bb1b571(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v107: bool;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v149: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(20u64 as u64));
			v25 = lda_u32(v24, v0);
			v26 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v27 = lda_u32(v24, v0);
			v28 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v30 = cne_r(v26, v28);
			v31 = and_r(v0, v30);
			v32 = clt_r(v26, v28);
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = add64(a0, splat64(32u64 as u64));
					v41 = lda_u32(v40, v33);
					v43 = cge_r(v26, v41);
					v44 = and_r(v33, v43);
					v45 = any(&v44);
					if v45 {
						v49 = lda_u64(add64(a0, splat64(256u64 as u64)), v44);
						v50 = lda_u32(v40, v44);
						v52 = i49b01dce98aaedee(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v49, sub_r(v26, v50));
						v53 = add64(a0, splat64(40u64 as u64));
						v54 = lda_u32(v24, v44);
						v56 = i7479799bf37b262e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a1); let w1 = words1(v54); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v57 = lda_u32(v24, v44);
						v59 = i7479799bf37b262e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a2); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v61 = ne64(v56, v59);
						v62 = bic_r(v44, v61);
						v64 = and_r(lt64s(v56, v59), splat(1));
						v69 = bsl_r(v44, cne_r(bsl_r(v62, and_r(clt_r(a1, a2), splat(1)), v64), R([vdupq_n_u32(0); 1])), v32);
						v70 = orr_r(v31, v44);
						(v73, v74) = (v70, v69);
						break 'b8;
					} else {
						(v73, v74) = (v31, v32);
						break 'b8;
					}
				}
				v75 = bic_r(v33, v73);
				v76 = any(&v75);
				if v76 {
					'b14: {
						v79 = lda_u32(add64(a0, splat64(28u64 as u64)), v75);
						v81 = cge_r(v26, v79);
						v82 = and_r(v75, v81);
						v83 = any(&v82);
						if v83 {
							v87 = lda_u32(add64(a0, splat64(36u64 as u64)), v82);
							v89 = add_r(v87, mul_r(v26, splat(120u32 as u32)));
							v90 = add64(a0, splat64(8u64 as u64));
							v91 = lda_u64(v90, v82);
							v95 = lda_u32(add64(v91, cat_w(add_r(v89, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
							(v103, v104, v105, v106) = (v82, splat(0u32 as u32), v74, v73);
							'l13: loop {
								'b21: {
									v107 = any(&v103);
									if v107 {
										v117 = clt_r(v104, v95);
										v118 = and_r(v103, v117);
										v119 = any(&v118);
										if v119 {
											v122 = lda_u64(v90, v118);
											v125 = add64(add64(v122, cat_w(v89, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
											v129 = lda_u16(add64(v125, cat_w(mul_r(splat(2u32 as u32), v104), R([vdupq_n_u32(0); 1]))), v118);
											v130 = v129;
											v131 = add64(a0, splat64(40u64 as u64));
											v132 = lda_u32(v24, v118);
											v134 = i7479799bf37b262e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a1); let w1 = words1(v132); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v135 = lda_u32(v24, v118);
											v137 = i7479799bf37b262e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a2); let w1 = words1(v135); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v139 = ne64(v134, v137);
											v140 = and_r(v118, v139);
											v142 = bsl_r(v140, lt64s(v134, v137), v105);
											v143 = orr_r(v106, v140);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v149 = bsl_r(v144, add_r(v104, splat(1u32 as u32)), v104);
												(v103, v104, v105, v106) = (v144, v149, v142, v143);
												continue 'l13;
											} else {
												(v109, v110) = (v143, v142);
												break 'b21;
											}
										} else {
											(v109, v110) = (v106, v105);
											break 'b21;
										}
									} else {
										(v109, v110) = (v106, v105);
										break 'b21;
									}
								}
								v111 = bic_r(v82, v109);
								v113 = bsl_r(v111, clt_r(a1, a2), v110);
								v114 = orr_r(v109, v111);
								(v98, v99) = (v114, v113);
								break 'b14;
							}
						} else {
							(v98, v99) = (v73, v74);
							break 'b14;
						}
					}
					v100 = bic_r(v75, v98);
					v101 = any(&v100);
					if v101 {
						v152 = lda_u64(a0, v100);
						v153 = add64(a0, splat64(16u64 as u64));
						v154 = lda_u32(v153, v100);
						v159 = lda_u64(add64(v152, cat_w(add_r(v154, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v100);
						v160 = lo::<1, 2>(v159);
						v161 = add64(a0, splat64(24u64 as u64));
						v162 = lda_u32(v161, v100);
						v163 = and_r(v160, v162);
						v164 = lda_u64(a0, v100);
						v165 = lda_u32(v153, v100);
						v170 = lda_u64(add64(v164, cat_w(add_r(v165, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v100);
						v171 = lo::<1, 2>(v170);
						v172 = lda_u32(v161, v100);
						v173 = and_r(v171, v172);
						v175 = cne_r(v163, v173);
						v176 = and_r(v100, v175);
						v178 = bsl_r(v176, clt_r(v163, v173), v99);
						v179 = orr_r(v98, v176);
						v180 = bic_r(v100, v179);
						v182 = bsl_r(v180, clt_r(a1, a2), v178);
						v38 = v182;
						break 'b5;
					} else {
						v38 = v99;
						break 'b5;
					}
				} else {
					v38 = v74;
					break 'b5;
				}
			} else {
				v38 = v32;
				break 'b5;
			}
		} else {
			v36 = i590fa2fb744f26da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wave_source_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if817f609cf48bf0d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v50: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v117: R<1>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: R<1>;
	v10 = k;
	v50 = 0u64;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(7936);
	v61 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v88 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v93 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v88, splat(v93 as u32));
			v95 = v94;
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v100 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v101 = (v100 != 0u32);
					if v101 {
						v116 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v114 = bsl_r(v96, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
						v116 = v114;
						break 'b8;
					}
				}
				v117 = bsl_r(v96, v116, v94);
				v104 = v117;
				break 'b7;
			} else {
				v104 = v94;
				break 'b7;
			}
		}
		v105 = v104;
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			v120 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v120);
			v123 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v123);
			v126 = (((v124.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v126 as u32), v88), splat(3u32 as u32))));
			v133 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v107, v130), 1);
			v134 = (((v77 as u64)) as *const u32).read_unaligned();
			v137 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
			v138 = and_r(v107, v137);
			v139 = orr_r(v106, v138);
			v140 = bic_r(v107, v139);
			v141 = any(&v140);
			if v141 {
				v144 = v74.wrapping_add(20u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v60, v145);
				v147 = ie8f2ba6bcec6733b(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v121, v146, v124, v88, v134, 1u32);
				v149 = ceq_r(v147, splat(4294967295u32 as u32));
				v150 = and_r(v140, v149);
				v151 = orr_r(v139, v150);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					'b17: {
						v156 = (cx.fp as u64).wrapping_add(21248);
						v157 = v74.wrapping_add(24u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v158);
						v161 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v161);
						v164 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v166 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v167 = (cx.fp as u64).wrapping_add(22784);
						ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, v159, v162, 8u32, v164, v166);
						v169 = (cx.fp as u64).wrapping_add(28160);
						core::ptr::copy((v169 as u64) as *const u8, (v167 as u64) as *mut u8, 48);
						core::ptr::copy((v167 as u64) as *const u8, (v156 as u64) as *mut u8, 48);
						v172 = i3a64b358151b10ca(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v121, v124, v88, v134);
						v173 = v172;
						v174 = and_r(v152, v173);
						v175 = bic_r(v152, v173);
						v176 = any(&v174);
						if v176 {
							v180 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v60, v180);
							v184 = v181;
							break 'b17;
						} else {
							v184 = v50;
							break 'b17;
						}
					}
					'b20: {
						v185 = any(&v175);
						if v185 {
							v188 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v60, v188);
							v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
							v193 = v190;
							break 'b20;
						} else {
							v193 = splat64(v184 as u64);
							break 'b20;
						}
					}
					v195 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v196 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v195);
					v198 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v198);
					v200 = (((v144 as u64)) as *const u32).read_unaligned();
					v201 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v200);
					v202 = (((v157 as u64)) as *const u32).read_unaligned();
					v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v202);
					v205 = if350889ca15dbbf8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v60 as u64), splat64(v121 as u64), splat64(v196 as u64), splat64(v199 as u64), splat64(v201 as u64), splat64(v203 as u64), splat64(v156 as u64), splat64(v124 as u64), v88, v147, 1u32, v193, and_r(v133, splat(268435455u32 as u32)));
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
	}
}

