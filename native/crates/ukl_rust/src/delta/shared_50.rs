//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `chains_finish_inner`, called.
pub(super) unsafe fn id429d2cddf2d547d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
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
	let mut v122: R<2>;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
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
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v256: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v241: u32;
	let mut v242: bool;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v229: R<2>;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v316: bool;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: u32;
	let mut v291: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v372: bool;
	let mut v301: R<2>;
	let mut v345: u32;
	let mut v346: bool;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v415: bool;
	let mut v310: R<2>;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v393: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v367: R<2>;
	let mut v403: R<2>;
	let mut v450: u32;
	let mut v451: bool;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v597: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<4>;
	let mut v608: R<4>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v473: bool;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v622: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v593: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v516: R<2>;
	let mut v519: R<2>;
	let mut v658: R<2>;
	let mut v659: u64;
	let mut v660: u32;
	let mut v661: R<4>;
	let mut v663: R<2>;
	let mut v664: R<4>;
	let mut v666: R<4>;
	let mut v668: R<4>;
	let mut v669: R<4>;
	let mut v670: R<2>;
	let mut v671: u32;
	let mut v673: R<2>;
	let mut v676: R<4>;
	let mut v677: R<4>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<4>;
	let mut v696: R<4>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: bool;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: bool;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v704: u32;
	let mut v705: bool;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v1102: u64;
	let mut v1104: u32;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: bool;
	let mut v559: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v573: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v733: bool;
	let mut v718: R<2>;
	let mut v719: bool;
	let mut v1112: u64;
	let mut v579: u32;
	let mut v580: u32;
	let mut v581: bool;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v577: R<2>;
	let mut v589: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v1060: R<2>;
	let mut v586: R<2>;
	let mut v741: R<2>;
	let mut v743: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v770: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v781: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: bool;
	let mut v791: R<2>;
	let mut v793: R<4>;
	let mut v794: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v811: bool;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v839: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v813: R<2>;
	let mut v1056: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v814: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v827: R<4>;
	let mut v828: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v866: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v902: R<2>;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v903: bool;
	let mut v979: bool;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v911: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: bool;
	let mut v922: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1014: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: bool;
	let mut v928: u32;
	let mut v929: u32;
	let mut v930: bool;
	let mut v931: R<2>;
	let mut v934: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v1023: R<2>;
	let mut v1024: u32;
	let mut v1025: u32;
	let mut v1026: bool;
	let mut v1027: R<2>;
	let mut v1030: R<2>;
	let mut v1047: R<2>;
	let mut v1049: R<4>;
	let mut v1050: R<2>;
	let mut v935: R<2>;
	let mut v938: R<2>;
	let mut v940: R<2>;
	let mut v946: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1034: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v947: bool;
	let mut v1044: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v955: R<2>;
	let mut v957: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v967: R<2>;
	let mut v969: R<2>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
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
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = ia9eec55b8fe0f992(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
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
												v241 = (words2(v217)[first(&v224) & 7] as u32);
												v242 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v169, v241);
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
								v231 = add64(splat64(v169 as u64), cat_w(v229, R([vdupq_n_u32(0); 2])));
								v232 = v228;
								v233 = and_r(v188, v232);
								v234 = bic_r(v188, v232);
								v236 = bsl_r(v234, splat(0u32 as u32), bsl_r(v233, splat(1u32 as u32), v183));
								{ let i = words2(v229); stj_u32(v188, v236, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										v268 = add64(splat64(v169 as u64), cat_w(v266, R([vdupq_n_u32(0); 2])));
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
											v290 = (words2(v289)[first(&v273) & 7] as u32);
											v291 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v273, v169, v170, v176, v290, v290);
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
											{ let i = words2(v266); stj_u32(v298, orr_r(v301, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												v345 = (words2(v314)[first(&v341) & 7] as u32);
												v346 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v341, v169, v170, v176, v345);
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
												v357 = add64(splat64(v169 as u64), cat_w(v355, R([vdupq_n_u32(0); 2])));
												v358 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v352, v355), 1);
												{ let i = words2(v355); stj_u32(v352, orr_r(v358, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													{ let i = words2(v393); stj_u32(v389, splat(9u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
														v450 = (words2(v407)[first(&v446) & 7] as u32);
														v451 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v446, v169, v170, v176, v450);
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
																							v579 = (words2(v562)[first(&v569) & 7] as u32);
																							v580 = (words2(v566)[first(&v569) & 7] as u32);
																							v581 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v569, v169, v170, v176, v579, v580);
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
																v663 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, splat(v660 as u32), v605);
																v664 = fla((cx.fp as u64).wrapping_add(51968), 80);
																i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, v663);
																v666 = fla((cx.fp as u64).wrapping_add(64000), 80);
																cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v653, 80);
																v668 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v664, v605, splat(0u32 as u32));
																v669 = bsl_w(v653, v668, v607);
																v670 = lo::<2, 4>(v669);
																v671 = (((v659 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 8], &v653, 176);
																v673 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, splat(v671 as u32), v605);
																i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v661, v673);
																cpyb((cx.fp as u64).wrapping_add(51968), (cx.fp as u64).wrapping_add(64000), &v653, 80);
																v676 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v653, v664, v605, splat(1u32 as u32));
																v677 = bsl_w(v653, v676, v608);
																v678 = lo::<2, 4>(v677);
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
																v704 = (words2(v605)[first(&v701) & 7] as u32);
																v705 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v701, v169, v170, v176, v704);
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
																					v793 = add64(splat64(v169 as u64), cat_w(v791, R([vdupq_n_u32(0); 2])));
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
																							{ let i = words2(v814); stj_u32(v788, v813, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v818 = ceq_r(v813, splat(4294967295u32 as u32));
																							v819 = ceq_r(v777, splat(0u32 as u32));
																							v821 = and_r(v818, v819);
																							v822 = and_r(v788, v821);
																							v824 = bsl_r(v822, add_r(v725, splat(1u32 as u32)), v725);
																							v825 = add_r(v746, splat(28u32 as u32));
																							v827 = add64(splat64(v169 as u64), cat_w(v825, R([vdupq_n_u32(0); 2])));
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
																								{ let i = words2(v872); stj_u32(v835, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																										{ let i = words2(v896); stj_u32(v883, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																													v928 = (words2(v914)[first(&v918) & 7] as u32);
																													v929 = (words2(v915)[first(&v918) & 7] as u32);
																													v930 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v918, v169, v170, v176, v928, v929);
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
																											{ let i = words2(v940); stj_u32(v924, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												{ let i = words2(v957); stj_u32(v949, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																											{ let i = words2(v969); stj_u32(v950, v741, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																												v1024 = (words2(v996)[first(&v1018) & 7] as u32);
																												v1025 = (words2(v1023)[first(&v1018) & 7] as u32);
																												v1026 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1018, v169, v172, v174, v1024, v1025);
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
																								v1049 = add64(splat64(v169 as u64), cat_w(v1047, R([vdupq_n_u32(0); 2])));
																								v1050 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v788, v1047), 1);
																								{ let i = words2(v1047); stj_u32(v788, orr_r(v1050, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v624)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v625)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v626)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v597)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v599)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v601)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v627)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v157)] as u32));
													v1089 = cne_r(v628, splat(0u32 as u32));
													v1090 = and_r(v157, v1089);
													v1091 = any(&v1090);
													if v1091 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v628)[last(&v1090)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v629)[last(&v1090)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v630)[last(&v1090)] as u32));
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
													(((v1112 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v628))[last(&v1109)] as u32));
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

/// `one_level`, called.
pub(super) unsafe fn id4334704352f5012(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v19: i64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v68: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v107: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v100: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v151: R<2>;
	let mut v158: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v183: bool;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v185: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v229: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v15 = false;
	v19 = 0i64;
	v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a1 as u64)) as *const u64).read_unaligned();
	v24 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v32 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v33 = v32.wrapping_sub(1u32);
	v35 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), a2));
	v38 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v3, v35), 1);
	v39 = add_r(a2, splat(1u32 as u32));
	v40 = i051497f9665e3d26(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v21, v33);
	(v42, v43) = (v3, a2);
	'l1: loop {
		'b6: {
			v44 = any(&v42);
			if v44 {
				'b7: {
					v46 = cgt_r(v43, splat(0u32 as u32));
					v47 = v46;
					v48 = and_r(v42, v47);
					v49 = any(&v48);
					if v49 {
						v54 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), sub_r(v43, splat(1u32 as u32))));
						v57 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v48, v54), 1);
						v58 = i2cd67e03e0507f53(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v48, a0, v40, v33, v57, v38);
						v59 = bsl_r(v48, v58, v46);
						v62 = v59;
						break 'b7;
					} else {
						v62 = v46;
						break 'b7;
					}
				}
				v63 = v62;
				v64 = and_r(v42, v63);
				v65 = any(&v64);
				if v65 {
					v68 = bsl_r(v64, sub_r(v43, splat(1u32 as u32)), v43);
					(v42, v43) = (v64, v68);
					continue 'l1;
				} else {
					(v71, v72, v73) = (v3, v39, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v71, v72, v73) = (v3, v39, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b15: {
						v77 = (((v22.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v78 = bsl_r(v71, splat(v77 as u32), v73);
						v79 = clt_r(v72, v78);
						v80 = v79;
						v81 = and_r(v71, v80);
						v82 = any(&v81);
						if v82 {
							v86 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v72));
							v89 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v81, v86), 1);
							v90 = i2cd67e03e0507f53(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v81, a0, v40, v33, v89, v38);
							v91 = bsl_r(v81, v90, v79);
							v94 = v91;
							break 'b15;
						} else {
							v94 = v79;
							break 'b15;
						}
					}
					v95 = v94;
					v96 = and_r(v71, v95);
					v97 = any(&v96);
					if v97 {
						v100 = bsl_r(v96, add_r(v72, splat(1u32 as u32)), v72);
						(v71, v72, v73) = (v96, v100, v78);
						continue 'l6;
					} else {
						(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v103, v104, v105, v106) = (v3, v43, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v107 = any(&v103);
					if v107 {
						v115 = clt_r(v104, v72);
						v116 = and_r(v103, v115);
						v117 = any(&v116);
						if v117 {
							v120 = cne_r(v104, a2);
							v121 = v120;
							v122 = and_r(v116, v121);
							v124 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), v104));
							v127 = ld_u32(base_on(&v122, 0u64.wrapping_add((v22 as u64))), ix_on(v122, v124), 1);
							v130 = and_r(v120, ceq_r(v127, splat(1u32 as u32)));
							v131 = and_r(v116, v130);
							v132 = bsl_r(v131, splat(if false { u32::MAX } else { 0 }), v105);
							v133 = orr_r(v106, v131);
							v134 = bic_r(v116, v133);
							v135 = any(&v134);
							if v135 {
								v139 = bsl_r(v134, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106) = (v134, v139, v132, v133);
								continue 'l14;
							} else {
								(v109, v110) = (v133, v132);
								break 'b22;
							}
						} else {
							(v109, v110) = (v106, v105);
							break 'b22;
						}
					} else {
						(v109, v110) = (v106, v105);
						break 'b22;
					}
				}
				'b28: {
					v111 = bic_r(v3, v109);
					v112 = any(&v111);
					if v112 {
						v142 = fla((cx.fp as u64).wrapping_add(10240), 352);
						v143 = fla((cx.fp as u64).wrapping_add(21504), 352);
						i9282a0432d95af59(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v111, a0, v28, v30, v38, v40, v33);
						v145 = fla((cx.fp as u64).wrapping_add(64000), 352);
						cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v111, 352);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v111, 352);
						v148 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v111, v142);
						(v153, v154, v155, v156, v157) = (v111, v148, splat64(v19 as u64), v109, v110);
						'l27: loop {
							'b33: {
								v158 = any(&v153);
								if v158 {
									v166 = cne_r(v154, splat(4294967295u32 as u32));
									v167 = and_r(v153, v166);
									v168 = any(&v167);
									if v168 {
										v171 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v167, a0, v28, v154);
										v172 = fla((cx.fp as u64).wrapping_add(40704), 80);
										i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v167, a0, v171);
										v174 = fla((cx.fp as u64).wrapping_add(52736), 80);
										cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v167, 80);
										v176 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v167, v172, v154, splat(v33 as u32));
										v177 = bsl_w(v167, v176, v155);
										(v180, v181, v182) = (v167, v43, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v183 = any(&v180);
												if v183 {
													v195 = clt_r(v181, v72);
													v198 = and_r(v195, ceq_r(v182, R([vdupq_n_u32(0); 2])));
													v199 = and_r(v180, v198);
													v200 = any(&v199);
													if v200 {
														'b44: {
															v203 = mul_r(splat(4u32 as u32), v181);
															v204 = add_r(splat(v26 as u32), v203);
															v207 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v199, v204), 1);
															v208 = cne_r(v207, splat(1u32 as u32));
															v209 = v208;
															v210 = and_r(v199, v209);
															v211 = any(&v210);
															if v211 {
																v214 = add_r(splat(v24 as u32), v203);
																v217 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v210, v214), 1);
																v218 = i1c4be96686446ecd(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v210, a0, v217, v33);
																v220 = bsl_r(v210, eq64(v218, v177), v208);
																v223 = v220;
																break 'b44;
															} else {
																v223 = v208;
																break 'b44;
															}
														}
														v224 = bsl_r(v199, v223, v182);
														v225 = bic_r(v199, v156);
														v226 = any(&v225);
														if v226 {
															v229 = bsl_r(v225, add_r(v181, splat(1u32 as u32)), v181);
															(v180, v181, v182) = (v225, v229, v224);
															continue 'l34;
														} else {
															v185 = v224;
															break 'b39;
														}
													} else {
														v185 = v182;
														break 'b39;
													}
												} else {
													v185 = v182;
													break 'b39;
												}
											}
											v186 = bic_r(v167, v156);
											v188 = ceq_r(v185, R([vdupq_n_u32(0); 2]));
											v189 = and_r(v186, v188);
											v190 = bsl_r(v189, splat(if false { u32::MAX } else { 0 }), v157);
											v191 = orr_r(v156, v189);
											v192 = bic_r(v167, v191);
											v193 = any(&v192);
											if v193 {
												v232 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v192, v142);
												v233 = bsl_r(v192, v232, v154);
												(v153, v154, v155, v156, v157) = (v192, v233, v177, v191, v190);
												continue 'l27;
											} else {
												(v160, v161) = (v191, v190);
												break 'b33;
											}
										}
									} else {
										(v160, v161) = (v156, v157);
										break 'b33;
									}
								} else {
									(v160, v161) = (v156, v157);
									break 'b33;
								}
							}
							v162 = bic_r(v111, v160);
							v163 = bsl_r(v162, splat(if true { u32::MAX } else { 0 }), v161);
							v151 = v163;
							break 'b28;
						}
					} else {
						v151 = v110;
						break 'b28;
					}
				}
				return v151;
			}
		}
	}
}

/// `merge_passes_items_n`, called.
pub(super) unsafe fn id48b666e30e6f298(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	v2 = k;
	v8 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v9 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
	v11 = fla((cx.fp as u64).wrapping_add(45056), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v14 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v15 = a1.wrapping_add(4u64);
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
	v18 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v19 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v20 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
	v22 = fla((cx.fp as u64).wrapping_add(28672), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v25 = (((v15 as u64)) as *const u32).read_unaligned();
	v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
	v27 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
	v28 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v30 = lda_u32(add64(v27, splat64(12u64 as u64)), v2);
	v32 = clt_r(v30, v28);
	v33 = bic_r(v2, v32);
	return bsl_r(v33, splat(0u32 as u32), v28);
}

/// `own_print`, called.
pub(super) unsafe fn id4ba6b251da54a34(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v23);
					v31 = i9848c9df7aece67d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `state_live`, called.
pub(super) unsafe fn id4c89bd7339874c3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, v11);
						v30 = fla((cx.fp as u64).wrapping_add(18432), 80);
						cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, v22, v11);
						v34 = fla((cx.fp as u64).wrapping_add(18432), 80);
						cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = i20f1fc8482c67a4a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = icaa4df5d4cf42fa9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `replace_rows_replace_inner`, called.
pub(super) unsafe fn id4e21b20247a8c7a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			iedc24515f34e6f51(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn id5454563690cafe5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v4 = k;
		v11 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v12 = fla((cx.fp as u64).wrapping_add(14080), 208);
		i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, true);
		v14 = fla((cx.fp as u64).wrapping_add(58880), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(58880), &v4, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v4, 208);
		v17 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v19);
		v21 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v22 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v23 = fla((cx.fp as u64).wrapping_add(22784), 64);
		if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v20, v22);
		v25 = fla((cx.fp as u64).wrapping_add(42496), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(42496), &v4, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v4, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v28);
		v30 = fla((cx.fp as u64).wrapping_add(39424), 64);
		cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v4, 64);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
		v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v4);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v37);
			v46 = lda_u32(add64(v40, splat64(24u64 as u64)), v37);
			v48 = clt_r(v46, v44);
			v49 = bic_r(v37, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v44);
			v51 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
			v52 = fla((cx.fp as u64).wrapping_add(25088), 216);
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v37, v11);
			v54 = fla((cx.fp as u64).wrapping_add(54784), 216);
			cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(54784), &v37, 216);
			v56 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 216);
			v57 = fla((cx.fp as u64).wrapping_add(32000), 216);
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v37, v11);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(54784), &v37, 216);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v62 = add_r(v56, v61);
			cpyb((cx.fp as u64).wrapping_add(39424), (cx.fp as u64).wrapping_add(20736), &v37, 64);
			v64 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 64);
			v66 = lda_u32(add64(v64, splat64(4u64 as u64)), v37);
			v67 = mul_r(v62, v66);
			v69 = lda_u32(add64(v51, splat64(32u64 as u64)), v37);
			v71 = clt_r(v69, v67);
			v72 = bic_r(v37, v71);
			v75 = bsl_r(v37, add_r(v50, bsl_r(v72, splat(0u32 as u32), v67)), splat(0u32 as u32));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v78;
}

/// `wv_xemit`, called.
pub(super) unsafe fn id55c6a12f7089641(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			i3bc4e6400df92251(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `rel_end`, called.
#[inline]
pub(super) unsafe fn id59c7ae05c93466d(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `ch_arity`, called.
pub(super) unsafe fn id63e1f53f35dcd10(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v14, v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v14, v29);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							v71 = bsl_r(v37, v70, v29);
							(v28, v29, v30, v31, v32) = (v37, v71, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `k0_pass_keep`'s chunk of every lane.
pub(super) unsafe fn id64964efec93431f(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i450797329b923006(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_semi_scan_inner`, called.
pub(super) unsafe fn id707314f2b36f470(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v42: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v206: u32;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v217: u32;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v202: R<2>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: bool;
	let mut v238: u64;
	let mut v239: bool;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v361: u64;
	let mut v362: R<4>;
	let mut v363: u64;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v318: R<2>;
	let mut v320: R<4>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v331: bool;
	let mut v350: R<2>;
	let mut v333: u32;
	let mut v334: R<2>;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v346: R<2>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147, v148, v149) = (v125, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v150 = any(&v143);
						if v150 {
							v157 = clt_r(v144, splat(v136 as u32));
							v158 = and_r(v143, v157);
							v159 = any(&v158);
							if v159 {
								'b23: {
									v163 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v164 = bsl_r(v158, splat(v163 as u32), v145);
									v169 = bsl_r(v158, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v164, v144), splat(3u32 as u32)))), v146);
									v172 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v158, v169), 1);
									v175 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v176 = and_r(v158, v175);
									v177 = bic_r(v158, v176);
									v178 = bic_r(v177, v124);
									v179 = any(&v178);
									if v179 {
										v182 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v178, v131, v134, v144, v140);
										v183 = v182;
										v184 = and_r(v178, v183);
										v185 = bic_r(v178, v183);
										v186 = and_r(v172, splat(268435455u32 as u32));
										v188 = bsl_r(v184, add_r(v147, v186), v147);
										v190 = bsl_r(v185, add_r(v148, v186), v148);
										v192 = bsl_r(v185, add_r(v149, splat(1u32 as u32)), v149);
										(v195, v196, v197) = (v188, v190, v192);
										break 'b23;
									} else {
										(v195, v196, v197) = (v147, v148, v149);
										break 'b23;
									}
								}
								v198 = bic_r(v158, v124);
								v199 = any(&v198);
								if v199 {
									v202 = bsl_r(v198, add_r(v144, splat(1u32 as u32)), v144);
									(v143, v144, v145, v146, v147, v148, v149) = (v198, v202, v164, v169, v195, v196, v197);
									continue 'l13;
								} else {
									(v152, v153, v154) = (v196, v195, v197);
									break 'b18;
								}
							} else {
								(v152, v153, v154) = (v148, v147, v149);
								break 'b18;
							}
						} else {
							(v152, v153, v154) = (v148, v147, v149);
							break 'b18;
						}
					}
					if v126 {
						'b28: {
							v206 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v206 != 0u32)) {
								v217 = 0u32;
								break 'b28;
							} else {
								v212 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v212);
								v215 = (((v213.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v217 = v215;
								break 'b28;
							}
						}
						v218 = v76.wrapping_add(28u64);
						v219 = (((v218 as u64)) as *const u32).read_unaligned();
						v220 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v219);
						v222 = (((v220.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v223 = 4u32.wrapping_mul(v139);
						v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v217 as u32), v152))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v229 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v228);
						if ((!v229)) {
							return ;
						} else {
							if v126 {
								v238 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v223 as u32), add_r(splat(v222 as u32), v153))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v239 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v238);
								if ((!v239)) {
									return ;
								} else {
									if v126 {
										v246 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										v248 = (((v218 as u64)) as *const u32).read_unaligned();
										v249 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v248);
										v251 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v252 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v251);
										(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v125, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v222 as u32), splat(v42 as u32), splat(v42 as u32), splat(v217 as u32));
										'l37: loop {
											'b42: {
												v265 = any(&v255);
												if v265 {
													v271 = clt_r(v256, splat(v136 as u32));
													v272 = and_r(v255, v271);
													v273 = any(&v272);
													if v273 {
														'b49: {
															v276 = v134.wrapping_add(324u64);
															v277 = (((v276 as u64)) as *const u32).read_unaligned();
															v278 = bsl_r(v272, splat(v277 as u32), v257);
															v283 = bsl_r(v272, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v278, v256), splat(3u32 as u32)))), v258);
															v286 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v272, v283), 1);
															v289 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v286.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
															v290 = and_r(v272, v289);
															v291 = bic_r(v272, v290);
															v292 = bic_r(v291, v124);
															v293 = any(&v292);
															if v293 {
																'b50: {
																	v296 = i44c8b7749dbb4dc5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v292, v131, v134, v256, v140);
																	v297 = v296;
																	v298 = and_r(v292, v297);
																	v299 = bic_r(v292, v297);
																	v300 = any(&v298);
																	if v300 {
																		v312 = (((v276 as u64)) as *const u32).read_unaligned();
																		v313 = bsl_r(v298, splat(v312 as u32), v259);
																		v318 = bsl_r(v298, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v313, v256), splat(3u32 as u32)))), v260);
																		v320 = add64(splat64(v134 as u64), cat_w(v318, R([vdupq_n_u32(0); 2])));
																		{ let i = words2(v318); stj_u32(v298, orr_r(splat(805306368u32 as u32), v261), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v325 = bsl_r(v298, add_r(v261, and_r(v286, splat(268435455u32 as u32))), v261);
																		(v328, v329, v330) = (v313, v318, v325);
																		break 'b50;
																	} else {
																		(v328, v329, v330) = (v259, v260, v261);
																		break 'b50;
																	}
																}
																v331 = any(&v299);
																if v331 {
																	v333 = (((v276 as u64)) as *const u32).read_unaligned();
																	v334 = bsl_r(v299, splat(v333 as u32), v262);
																	v339 = bsl_r(v299, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v334, v256), splat(3u32 as u32)))), v263);
																	v341 = add64(splat64(v134 as u64), cat_w(v339, R([vdupq_n_u32(0); 2])));
																	{ let i = words2(v339); stj_u32(v299, orr_r(splat(805306368u32 as u32), v264), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v346 = bsl_r(v299, add_r(v264, and_r(v286, splat(268435455u32 as u32))), v264);
																	(v303, v304, v305, v306, v307, v308) = (v328, v329, v330, v334, v339, v346);
																	break 'b49;
																} else {
																	(v303, v304, v305, v306, v307, v308) = (v328, v329, v330, v262, v263, v264);
																	break 'b49;
																}
															} else {
																(v303, v304, v305, v306, v307, v308) = (v259, v260, v261, v262, v263, v264);
																break 'b49;
															}
														}
														v309 = bic_r(v272, v124);
														v310 = any(&v309);
														if v310 {
															v350 = bsl_r(v309, add_r(v256, splat(1u32 as u32)), v256);
															(v255, v256, v257, v258, v259, v260, v261, v262, v263, v264) = (v309, v350, v278, v283, v303, v304, v305, v306, v307, v308);
															continue 'l37;
														} else {
															(v267, v268) = (v308, v305);
															break 'b42;
														}
													} else {
														(v267, v268) = (v264, v261);
														break 'b42;
													}
												} else {
													(v267, v268) = (v264, v261);
													break 'b42;
												}
											}
											if v126 {
												(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v267)[last(&v125)] as u32));
												(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v268)[last(&v125)] as u32));
												(((v249.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v361 = v252.wrapping_add(336u64);
												v362 = cat_w(v154, R([vdupq_n_u32(0); 2]));
												v363 = (((v361 as u64)) as *const u64).read_unaligned();
												(((v361 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v363 as u64), v362))[last(&v125)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
						}
					} else {
						return ;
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

/// `src_place`, called.
pub(super) unsafe fn id708690e3b58dad5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v40: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v108: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v77: R<2>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = mul_r(a4, splat(16u32 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v14); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v14);
	v18 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), v14);
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, v14), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), a4);
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, a4), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = i2a074045a945dc08(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, a4), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `wv_held_before`, called.
#[inline]
pub(super) unsafe fn id7547e9782c5aa99(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = i99ca3d4dba3a3054(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

