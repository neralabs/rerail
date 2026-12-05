//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i3cd46339f3516934(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v24: R<2>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v196: R<2>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v214: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v217: bool;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v237: u64;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v230: R<2>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: bool;
	let mut v258: u32;
	let mut v259: bool;
	let mut v262: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v280: R<2>;
	let mut v282: u32;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v308: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<4>;
	let mut v869: R<4>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: bool;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v350: bool;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v870: R<2>;
	let mut v871: bool;
	let mut v332: R<2>;
	let mut v326: u32;
	let mut v328: R<2>;
	let mut v359: u32;
	let mut v360: R<2>;
	let mut v361: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v352: R<2>;
	let mut v878: bool;
	let mut v1027: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v335: u32;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: u32;
	let mut v377: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v880: R<2>;
	let mut v1032: bool;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: bool;
	let mut v881: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: bool;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v1034: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v436: bool;
	let mut v900: u32;
	let mut v902: R<2>;
	let mut v905: R<2>;
	let mut v923: R<2>;
	let mut v927: R<2>;
	let mut v928: u32;
	let mut v929: u64;
	let mut v930: u32;
	let mut v931: u32;
	let mut v935: R<2>;
	let mut v936: R<4>;
	let mut v1044: u32;
	let mut v1045: u32;
	let mut v1046: bool;
	let mut v1035: R<2>;
	let mut v1036: bool;
	let mut v391: u32;
	let mut v397: u32;
	let mut v398: bool;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: bool;
	let mut v939: R<2>;
	let mut v943: R<2>;
	let mut v941: R<2>;
	let mut v937: bool;
	let mut v1054: R<2>;
	let mut v1050: bool;
	let mut v1052: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v443: u32;
	let mut v445: u32;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v910: u32;
	let mut v912: R<2>;
	let mut v915: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: R<2>;
	let mut v948: R<4>;
	let mut v1016: R<2>;
	let mut v1055: R<2>;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: R<4>;
	let mut v1100: R<4>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v467: bool;
	let mut v916: R<2>;
	let mut v917: bool;
	let mut v949: bool;
	let mut v1019: u32;
	let mut v1062: u32;
	let mut v1063: R<2>;
	let mut v1064: u32;
	let mut v1069: R<2>;
	let mut v1070: u32;
	let mut v1072: u64;
	let mut v1076: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v920: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: bool;
	let mut v1082: R<2>;
	let mut v1083: bool;
	let mut v1109: bool;
	let mut v1254: u64;
	let mut v1255: u64;
	let mut v429: R<2>;
	let mut v481: u32;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: u32;
	let mut v490: u32;
	let mut v495: u32;
	let mut v496: R<2>;
	let mut v497: u32;
	let mut v501: u32;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v957: u32;
	let mut v958: u32;
	let mut v959: bool;
	let mut v1086: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1123: bool;
	let mut v1111: R<2>;
	let mut v510: bool;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v967: R<2>;
	let mut v963: u32;
	let mut v965: R<2>;
	let mut v1126: u32;
	let mut v1127: u32;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<2>;
	let mut v1131: bool;
	let mut v1112: R<2>;
	let mut v1114: R<2>;
	let mut v1115: R<2>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: bool;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v606: R<2>;
	let mut v607: u64;
	let mut v610: R<2>;
	let mut v613: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v1134: u32;
	let mut v1135: bool;
	let mut v1137: R<2>;
	let mut v1140: R<2>;
	let mut v1152: R<2>;
	let mut v1156: R<2>;
	let mut v1157: u32;
	let mut v1158: u64;
	let mut v1159: u32;
	let mut v1160: u32;
	let mut v1164: R<2>;
	let mut v1165: R<2>;
	let mut v1166: R<2>;
	let mut v1167: R<4>;
	let mut v525: u32;
	let mut v526: u32;
	let mut v527: u32;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v972: u32;
	let mut v974: R<2>;
	let mut v977: R<2>;
	let mut v1141: R<2>;
	let mut v1142: R<2>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: bool;
	let mut v1170: R<2>;
	let mut v1174: R<2>;
	let mut v1172: R<2>;
	let mut v1168: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v532: bool;
	let mut v596: R<2>;
	let mut v618: u64;
	let mut v619: bool;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v1149: R<2>;
	let mut v1176: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1180: R<2>;
	let mut v1181: R<4>;
	let mut v1245: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v623: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v997: R<2>;
	let mut v998: R<4>;
	let mut v1182: bool;
	let mut v1248: u32;
	let mut v592: R<2>;
	let mut v550: u32;
	let mut v551: u64;
	let mut v553: u32;
	let mut v554: bool;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v1002: u32;
	let mut v1004: R<2>;
	let mut v1005: u32;
	let mut v1008: R<4>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1187: bool;
	let mut v560: u32;
	let mut v561: R<2>;
	let mut v565: R<2>;
	let mut v563: R<2>;
	let mut v632: bool;
	let mut v1012: R<2>;
	let mut v1190: u32;
	let mut v1191: u32;
	let mut v1192: R<2>;
	let mut v1193: R<2>;
	let mut v1194: R<2>;
	let mut v1195: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v1198: u32;
	let mut v1199: bool;
	let mut v1200: R<2>;
	let mut v1203: R<2>;
	let mut v569: bool;
	let mut v651: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v634: R<2>;
	let mut v637: u32;
	let mut v642: u32;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1206: R<2>;
	let mut v1207: R<2>;
	let mut v1208: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v660: R<2>;
	let mut v672: bool;
	let mut v1211: u32;
	let mut v1212: R<2>;
	let mut v1213: u32;
	let mut v1218: R<2>;
	let mut v1219: u32;
	let mut v1221: u64;
	let mut v1225: R<2>;
	let mut v1226: R<2>;
	let mut v1228: R<2>;
	let mut v1230: R<4>;
	let mut v1233: R<2>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1236: R<4>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v577: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v1237: R<2>;
	let mut v1238: bool;
	let mut v684: u32;
	let mut v686: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: u32;
	let mut v693: u32;
	let mut v698: u32;
	let mut v699: R<2>;
	let mut v700: u32;
	let mut v704: u32;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v674: R<2>;
	let mut v675: bool;
	let mut v1241: R<2>;
	let mut v714: bool;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v730: u32;
	let mut v731: u32;
	let mut v732: u32;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v737: bool;
	let mut v855: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v851: R<2>;
	let mut v750: u32;
	let mut v751: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: u32;
	let mut v756: R<2>;
	let mut v761: u32;
	let mut v762: u64;
	let mut v764: u32;
	let mut v765: bool;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v771: u32;
	let mut v772: R<2>;
	let mut v776: R<2>;
	let mut v774: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v787: R<2>;
	let mut v789: R<4>;
	let mut v792: R<2>;
	let mut v796: R<2>;
	let mut v800: R<2>;
	let mut v802: R<4>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: bool;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v838: R<2>;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v823: R<2>;
	let mut v827: R<2>;
	let mut v829: R<2>;
	let mut v847: R<2>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
				core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
				(v191, v192, v193) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = clt_r(v192, splat(v176 as u32));
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b23: {
									v212 = (words2(v192)[first(&v208) & 7] as u32);
									v213 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									v214 = (v213 != 4294967295u32);
									if v214 {
										v217 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										v218 = bsl_r(v208, splat(if v217 { u32::MAX } else { 0 }), splat(if v214 { u32::MAX } else { 0 }));
										v221 = v218;
										break 'b23;
									} else {
										v221 = splat(if v214 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v222 = v221;
								v223 = and_r(v208, v222);
								v225 = bsl_r(v223, add_r(v193, splat(1u32 as u32)), v193);
								v226 = bic_r(v208, v149);
								v227 = any(&v226);
								if v227 {
									v230 = bsl_r(v226, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v226, v230, v225);
									continue 'l13;
								} else {
									v196 = v225;
									break 'b18;
								}
							} else {
								v196 = v193;
								break 'b18;
							}
						} else {
							v196 = v193;
							break 'b18;
						}
					}
					'b24: {
						v197 = (((v178 as u64)) as *const u32).read_unaligned();
						v198 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v237 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 2])))[first(&v203) & 7] as u64);
							v238 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v237);
							v240 = bsl_r(v203, splat(if ((!v238)) { u32::MAX } else { 0 }), v201);
							v243 = v240;
							break 'b24;
						} else {
							v243 = v201;
							break 'b24;
						}
					}
					v244 = v243;
					v245 = and_r(v150, v244);
					v246 = orr_r(v149, v245);
					v247 = bic_r(v150, v246);
					v248 = any(&v247);
					if v248 {
						'b31: {
							v250 = (((v178 as u64)) as *const u32).read_unaligned();
							v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v247, v87, v250);
							v253 = (((v251.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v254 = (v253 != 0u32);
							if v254 {
								v258 = (((v251.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v259 = (v258 == 0u32);
								v262 = v259;
								break 'b31;
							} else {
								v262 = v254;
								break 'b31;
							}
						}
						'b36: {
							v263 = splat(if v262 { u32::MAX } else { 0 });
							v264 = and_r(v247, v263);
							v265 = any(&v264);
							if v265 {
								'b38: {
									if v265 {
										(v273, v274, v275, v276, v277, v278) = (v264, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b47: {
												v280 = add_r(splat(v174.wrapping_mul(8u32) as u32), v274);
												v282 = (((base_on(&v273, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v285 = add_r(add_r(splat(v282 as u32), mul_r(splat(128u32 as u32), v280)), splat(8u32 as u32));
												v288 = ld_u32(base_on(&v273, 0u64.wrapping_add((v165 as u64))), ix_on(v273, v285), 1);
												v290 = bsl_r(v273, cne_r(v288, splat(0u32 as u32)), v275);
												v291 = (words2(v290)[first(&v273) & 7] != 0);
												if ((!v291)) {
													(v301, v302, v303) = (v276, v277, v278);
													break 'b47;
												} else {
													v308 = any(&v273);
													if v308 {
														v310 = bsl_r(v273, splat(if true { u32::MAX } else { 0 }), v276);
														v311 = add_r(splat(5u32 as u32), v274);
														v315 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v273, v311), 4);
														v316 = (words2(v315)[first(&v273) & 7] as u32);
														v317 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v273, v87, v316);
														v319 = (((v317.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v320 = (v319 == 810440018u32);
														v321 = bsl_r(v273, splat(if v320 { u32::MAX } else { 0 }), v277);
														v322 = v320;
														if v322 {
															v326 = (((v317.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v328 = bsl_r(v273, add_r(v278, splat(v326 as u32)), v278);
															(v301, v302, v303) = (v310, v321, v328);
															break 'b47;
														} else {
															(v301, v302, v303) = (v310, v321, v278);
															break 'b47;
														}
													} else {
														(v301, v302, v303) = (v276, v277, v278);
														break 'b47;
													}
												}
											}
											v304 = bic_r(v273, v246);
											v305 = any(&v304);
											if v305 {
												v332 = bsl_r(v304, add_r(v274, splat(1u32 as u32)), v274);
												if v305 {
													v335 = (words2(v332)[first(&v304) & 7] as u32);
													if ((v335 < 8u32)) {
														(v273, v274, v275, v276, v277, v278) = (v304, v332, v290, v301, v302, v303);
														continue 'l37;
													} else {
														(v294, v295) = (v303, v301);
														break 'b38;
													}
												} else {
													(v294, v295) = (v303, v301);
													break 'b38;
												}
											} else {
												(v294, v295) = (v303, v301);
												break 'b38;
											}
										}
									} else {
										(v294, v295) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v296 = bic_r(v264, v246);
								v297 = any(&v296);
								if v297 {
									(v343, v344, v345, v346, v347, v348, v349) = (v296, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v294);
									'l50: loop {
										'b66: {
											v350 = any(&v343);
											if v350 {
												v359 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v360 = bsl_r(v343, splat(v359 as u32), v345);
												v361 = v359;
												v363 = clt_r(v344, splat(v361 as u32));
												v364 = and_r(v343, v363);
												v365 = any(&v364);
												if v365 {
													'b81: {
														v368 = mul_r(splat(8u32 as u32), v344);
														v371 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v368, splat(4u32 as u32))));
														v374 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v364, v371), 1);
														v375 = bsl_r(v364, v374, v346);
														v376 = (words2(v375)[first(&v364) & 7] as u32);
														v377 = (v376 != 4294967295u32);
														if v377 {
															v382 = bsl_r(v364, splat(if ((v376.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v377 { u32::MAX } else { 0 }));
															v385 = v382;
															break 'b81;
														} else {
															v385 = splat(if v377 { u32::MAX } else { 0 });
															break 'b81;
														}
													}
													'b102: {
														v386 = v385;
														v387 = and_r(v364, v386);
														v388 = any(&v387);
														if v388 {
															v391 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v397 = (((v165.wrapping_add(((v391.wrapping_add(128u32.wrapping_mul(v376)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v398 = (v397 != 0u32);
															v399 = bsl_r(v387, splat(if v398 { u32::MAX } else { 0 }), v347);
															v400 = v398;
															v401 = bsl_r(v387, splat(if v400 { u32::MAX } else { 0 }), v385);
															(v404, v405) = (v401, v399);
															break 'b102;
														} else {
															(v404, v405) = (v385, v347);
															break 'b102;
														}
													}
													'b125: {
														v406 = v404;
														v407 = and_r(v364, v406);
														v408 = any(&v407);
														if v408 {
															v412 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v368, splat(2u32 as u32))));
															v415 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v407, v412), 1);
															v416 = bsl_r(v407, v415, v348);
															v417 = (words2(v416)[first(&v407) & 7] as u32);
															v418 = ifd280203b00b7912(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v407, v87, v417);
															v420 = bsl_r(v407, add_r(v349, splat(v418 as u32)), v349);
															(v423, v424) = (v416, v420);
															break 'b125;
														} else {
															(v423, v424) = (v348, v349);
															break 'b125;
														}
													}
													v425 = bic_r(v364, v246);
													v426 = any(&v425);
													if v426 {
														v429 = bsl_r(v425, add_r(v344, splat(1u32 as u32)), v344);
														(v343, v344, v345, v346, v347, v348, v349) = (v425, v429, v360, v375, v405, v423, v424);
														continue 'l50;
													} else {
														v352 = v424;
														break 'b66;
													}
												} else {
													v352 = v349;
													break 'b66;
												}
											} else {
												v352 = v349;
												break 'b66;
											}
										}
										v353 = bic_r(v296, v246);
										v354 = v295;
										v355 = and_r(v353, v354);
										v356 = any(&v355);
										if v356 {
											(v434, v435) = (v355, splat(16u32 as u32));
											'l82: loop {
												'b105: {
													v436 = any(&v434);
													if v436 {
														v449 = clt_r(v435, mul_r(splat(2u32 as u32), v352));
														v450 = and_r(v434, v449);
														v451 = any(&v450);
														if v451 {
															v455 = bsl_r(v450, mul_r(v435, splat(2u32 as u32)), v435);
															v456 = bic_r(v450, v246);
															(v434, v435) = (v456, v455);
															continue 'l82;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v438 = bic_r(v355, v246);
												v440 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v435));
												v441 = (words2(v440)[first(&v438) & 7] as u32);
												v443 = v441.wrapping_add(4u32).wrapping_add(160u32);
												v445 = (((base_on(&v438, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												(v459, v460, v461, v462, v463, v464, v465, v466) = (v438, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v443 as u32));
												'l116: loop {
													'b142: {
														v467 = any(&v459);
														if v467 {
															v475 = clt_r(v460, splat(v445 as u32));
															v476 = and_r(v459, v475);
															v477 = any(&v476);
															if v477 {
																v481 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																v483 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), v460));
																v486 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v483), 1);
																v487 = bsl_r(v476, v486, v461);
																v488 = (words2(v487)[first(&v476) & 7] as u32);
																v490 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v495 = (((v156.wrapping_add(((v490.wrapping_add(4u32.wrapping_mul(v488)) as u64))) as u64)) as *const u32).read_unaligned();
																v496 = bsl_r(v476, splat(v495 as u32), v462);
																v497 = v495;
																v501 = (((v156.wrapping_add(((v497.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v504, v505, v506, v507, v508, v509) = (v476, splat(1u32 as u32), v463, v464, v465, v466);
																'l149: loop {
																	'b168: {
																		v510 = any(&v504);
																		if v510 {
																			v520 = clt_r(v505, splat(v501 as u32));
																			v521 = and_r(v504, v520);
																			v522 = any(&v521);
																			if v522 {
																				'b188: {
																					v525 = (words2(v460)[first(&v521) & 7] as u32);
																					v526 = (words2(v505)[first(&v521) & 7] as u32);
																					v527 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v521, v156, v165, v174, v525, v526);
																					if ((v527 == 0u32)) {
																						(v537, v538, v539, v540) = (v506, v507, v508, v509);
																						break 'b188;
																					} else {
																						v532 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v521, v156, v165, v174, v525, v526, v527);
																						if ((!v532)) {
																							(v537, v538, v539, v540) = (v506, v507, v508, v509);
																							break 'b188;
																						} else {
																							if v522 {
																								'b218: {
																									v550 = (((v101.wrapping_add((((5u32.wrapping_add(((v527.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v551 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v521, v87, v550);
																									v553 = (((v551.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v554 = (v553 == 810440018u32);
																									v555 = bsl_r(v521, splat(if v554 { u32::MAX } else { 0 }), v506);
																									v556 = v554;
																									if v556 {
																										v560 = (((v551.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v561 = bsl_r(v521, splat(v560 as u32), v507);
																										v565 = v561;
																										break 'b218;
																									} else {
																										v563 = bsl_r(v521, splat(0u32 as u32), v507);
																										v565 = v563;
																										break 'b218;
																									}
																								}
																								(v567, v568) = (v521, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v569 = any(&v567);
																										if v569 {
																											v581 = clt_r(v568, mul_r(splat(2u32 as u32), v565));
																											v582 = and_r(v567, v581);
																											v583 = any(&v582);
																											if v583 {
																												v587 = bsl_r(v582, mul_r(v568, splat(2u32 as u32)), v568);
																												v588 = bic_r(v582, v246);
																												(v567, v568) = (v588, v587);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v571 = bic_r(v521, v246);
																									v573 = bsl_r(v571, add_r(v508, splat(1u32 as u32)), v508);
																									v577 = bsl_r(v571, add_r(v509, mul_r(splat(4u32 as u32), add_r(v568, v565))), v509);
																									(v537, v538, v539, v540) = (v555, v565, v573, v577);
																									break 'b188;
																								}
																							} else {
																								(v537, v538, v539, v540) = (v506, v507, v508, v509);
																								break 'b188;
																							}
																						}
																					}
																				}
																				v541 = bic_r(v521, v246);
																				v542 = any(&v541);
																				if v542 {
																					v592 = bsl_r(v541, add_r(v505, splat(1u32 as u32)), v505);
																					(v504, v505, v506, v507, v508, v509) = (v541, v592, v537, v538, v539, v540);
																					continue 'l149;
																				} else {
																					(v512, v513, v514, v515) = (v537, v538, v539, v540);
																					break 'b168;
																				}
																			} else {
																				(v512, v513, v514, v515) = (v506, v507, v508, v509);
																				break 'b168;
																			}
																		} else {
																			(v512, v513, v514, v515) = (v506, v507, v508, v509);
																			break 'b168;
																		}
																	}
																	v516 = bic_r(v476, v246);
																	v517 = any(&v516);
																	if v517 {
																		v596 = bsl_r(v516, add_r(v460, splat(1u32 as u32)), v460);
																		(v459, v460, v461, v462, v463, v464, v465, v466) = (v516, v596, v487, v496, v512, v513, v514, v515);
																		continue 'l116;
																	} else {
																		(v469, v470) = (v514, v515);
																		break 'b142;
																	}
																}
															} else {
																(v469, v470) = (v465, v466);
																break 'b142;
															}
														} else {
															(v469, v470) = (v465, v466);
															break 'b142;
														}
													}
													v471 = bic_r(v438, v246);
													v472 = any(&v471);
													if v472 {
														'b169: {
															v600 = cgt_r(v469, splat(8u32 as u32));
															v601 = and_r(v471, v600);
															v602 = any(&v601);
															if v602 {
																{ let a = [(v251.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v601); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																v607 = v112.wrapping_add(360u64);
																(((v607 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v610 = orr_r(v246, v601);
																v613 = v610;
																break 'b169;
															} else {
																v613 = v246;
																break 'b169;
															}
														}
														v614 = bic_r(v471, v613);
														v615 = any(&v614);
														if v615 {
															v618 = (l64(cat_w(v470, R([vdupq_n_u32(0); 2])))[first(&v614) & 7] as u64);
															v619 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v614, v112, 15u32, v618);
															if ((!v619)) {
																v623 = orr_r(v613, v614);
																v269 = v623;
																break 'b36;
															} else {
																if v615 {
																	v626 = (((v181 as u64)) as *const u32).read_unaligned();
																	v627 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v614, v87, v626);
																	(v630, v631) = (v614, splat(0u32 as u32));
																	'l213: loop {
																		'b226: {
																			v632 = any(&v630);
																			if v632 {
																				v645 = clt_r(v631, v435);
																				v646 = and_r(v630, v645);
																				v647 = any(&v646);
																				if v647 {
																					v651 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v631));
																					{ let i = words2(v651); stj_u32(v646, splat(0u32 as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v655 = bic_r(v646, v613);
																					v656 = any(&v655);
																					if v656 {
																						v660 = bsl_r(v655, add_r(v631, splat(1u32 as u32)), v631);
																						(v630, v631) = (v655, v660);
																						continue 'l213;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		v634 = bic_r(v614, v613);
																		if any(&v634) { (((v627.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v435)[last(&v634)] as u32)); }
																		v637 = (words2(v440)[first(&v634) & 7] as u32);
																		if any(&v634) { (((v627.wrapping_add(((v637 as u64))) as u64)) as *mut u32).write_unaligned((words2(v469)[last(&v634)] as u32)); }
																		v642 = v637.wrapping_add(4u32).wrapping_add(160u32);
																		(v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v634, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v642 as u32));
																		'l232: loop {
																			'b243: {
																				v672 = any(&v663);
																				if v672 {
																					v678 = clt_r(v664, splat(v445 as u32));
																					v679 = and_r(v663, v678);
																					v680 = any(&v679);
																					if v680 {
																						v684 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v686 = add_r(splat(v684 as u32), mul_r(splat(4u32 as u32), v664));
																						v689 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v679, v686), 1);
																						v690 = bsl_r(v679, v689, v665);
																						v691 = (words2(v690)[first(&v679) & 7] as u32);
																						v693 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v698 = (((v156.wrapping_add(((v693.wrapping_add(4u32.wrapping_mul(v691)) as u64))) as u64)) as *const u32).read_unaligned();
																						v699 = bsl_r(v679, splat(v698 as u32), v666);
																						v700 = v698;
																						v704 = (((v156.wrapping_add(((v700.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v707, v708, v709, v710, v711, v712, v713) = (v679, splat(1u32 as u32), v667, v668, v669, v670, v671);
																						'l246: loop {
																							'b253: {
																								v714 = any(&v707);
																								if v714 {
																									v725 = clt_r(v708, splat(v704 as u32));
																									v726 = and_r(v707, v725);
																									v727 = any(&v726);
																									if v727 {
																										'b258: {
																											v730 = (words2(v664)[first(&v726) & 7] as u32);
																											v731 = (words2(v708)[first(&v726) & 7] as u32);
																											v732 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v726, v156, v165, v174, v730, v731);
																											if ((v732 == 0u32)) {
																												(v742, v743, v744, v745, v746) = (v709, v710, v711, v712, v713);
																												break 'b258;
																											} else {
																												v737 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v726, v156, v165, v174, v730, v731, v732);
																												if ((!v737)) {
																													(v742, v743, v744, v745, v746) = (v709, v710, v711, v712, v713);
																													break 'b258;
																												} else {
																													if v727 {
																														'b267: {
																															v750 = v732.wrapping_sub(1u32);
																															v751 = (v750 & 255u32);
																															v752 = bsl_r(v726, v440, v709);
																															v753 = (words2(v752)[first(&v726) & 7] as u32);
																															v754 = v753.wrapping_add(4u32);
																															v756 = add_r(splat(v754 as u32), mul_r(splat(20u32 as u32), v710));
																															v761 = (((v101.wrapping_add((((5u32.wrapping_add(v751) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v762 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v726, v87, v761);
																															v764 = (((v762.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															v765 = (v764 == 810440018u32);
																															v766 = bsl_r(v726, splat(if v765 { u32::MAX } else { 0 }), v711);
																															v767 = v765;
																															if v767 {
																																v771 = (((v762.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v772 = bsl_r(v726, splat(v771 as u32), v712);
																																v776 = v772;
																																break 'b267;
																															} else {
																																v774 = bsl_r(v726, splat(0u32 as u32), v712);
																																v776 = v774;
																																break 'b267;
																															}
																														}
																														(v778, v779) = (v726, splat(16u32 as u32));
																														'l268: loop {
																															'b273: {
																																v780 = any(&v778);
																																if v780 {
																																	v809 = clt_r(v779, mul_r(splat(2u32 as u32), v776));
																																	v810 = and_r(v778, v809);
																																	v811 = any(&v810);
																																	if v811 {
																																		v815 = bsl_r(v810, mul_r(v779, splat(2u32 as u32)), v779);
																																		v816 = bic_r(v810, v613);
																																		(v778, v779) = (v816, v815);
																																		continue 'l268;
																																	} else {
																																		break 'b273;
																																	}
																																} else {
																																	break 'b273;
																																}
																															}
																															v782 = bic_r(v726, v613);
																															v783 = add_r(v756, splat(0u32 as u32));
																															{ let i = words2(v783); stj_u32(v782, splat(v751 as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v787 = add_r(v756, splat(4u32 as u32));
																															v789 = add64(splat64(v627 as u64), cat_w(v787, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v787); stj_u32(v782, splat(v750.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v792 = add_r(v756, splat(8u32 as u32));
																															{ let i = words2(v792); stj_u32(v782, v779, |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v796 = add_r(v756, splat(12u32 as u32));
																															{ let i = words2(v796); stj_u32(v782, v713, |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v800 = add_r(v756, splat(16u32 as u32));
																															v802 = add64(splat64(v627 as u64), cat_w(v800, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v800); stj_u32(v782, add_r(v713, mul_r(splat(4u32 as u32), v779)), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v819, v820) = (v782, splat(0u32 as u32));
																															'l274: loop {
																																'b279: {
																																	v821 = any(&v819);
																																	if v821 {
																																		v832 = clt_r(v820, v779);
																																		v833 = and_r(v819, v832);
																																		v834 = any(&v833);
																																		if v834 {
																																			v838 = add_r(v713, mul_r(splat(4u32 as u32), v820));
																																			{ let i = words2(v838); stj_u32(v833, splat(0u32 as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v842 = bic_r(v833, v613);
																																			v843 = any(&v842);
																																			if v843 {
																																				v847 = bsl_r(v842, add_r(v820, splat(1u32 as u32)), v820);
																																				(v819, v820) = (v842, v847);
																																				continue 'l274;
																																			} else {
																																				break 'b279;
																																			}
																																		} else {
																																			break 'b279;
																																		}
																																	} else {
																																		break 'b279;
																																	}
																																}
																																v823 = bic_r(v782, v613);
																																v827 = bsl_r(v823, add_r(v713, mul_r(splat(4u32 as u32), add_r(v779, v776))), v713);
																																v829 = bsl_r(v823, add_r(v710, splat(1u32 as u32)), v710);
																																(v742, v743, v744, v745, v746) = (v752, v829, v766, v776, v827);
																																break 'b258;
																															}
																														}
																													} else {
																														(v742, v743, v744, v745, v746) = (v709, v710, v711, v712, v713);
																														break 'b258;
																													}
																												}
																											}
																										}
																										v747 = bic_r(v726, v613);
																										v748 = any(&v747);
																										if v748 {
																											v851 = bsl_r(v747, add_r(v708, splat(1u32 as u32)), v708);
																											(v707, v708, v709, v710, v711, v712, v713) = (v747, v851, v742, v743, v744, v745, v746);
																											continue 'l246;
																										} else {
																											(v716, v717, v718, v719, v720) = (v742, v743, v744, v745, v746);
																											break 'b253;
																										}
																									} else {
																										(v716, v717, v718, v719, v720) = (v709, v710, v711, v712, v713);
																										break 'b253;
																									}
																								} else {
																									(v716, v717, v718, v719, v720) = (v709, v710, v711, v712, v713);
																									break 'b253;
																								}
																							}
																							v721 = bic_r(v679, v613);
																							v722 = any(&v721);
																							if v722 {
																								v855 = bsl_r(v721, add_r(v664, splat(1u32 as u32)), v664);
																								(v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v721, v855, v690, v699, v716, v717, v718, v719, v720);
																								continue 'l232;
																							} else {
																								break 'b243;
																							}
																						}
																					} else {
																						break 'b243;
																					}
																				} else {
																					break 'b243;
																				}
																			}
																			v674 = bic_r(v634, v613);
																			v675 = any(&v674);
																			if v675 {
																				(((v251.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v435)[last(&v674)] as u32));
																				v269 = v613;
																				break 'b36;
																			} else {
																				v269 = v613;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v269 = v613;
																	break 'b36;
																}
															}
														} else {
															v269 = v613;
															break 'b36;
														}
													} else {
														v269 = v246;
														break 'b36;
													}
												}
											}
										} else {
											v269 = v246;
											break 'b36;
										}
									}
								} else {
									v269 = v246;
									break 'b36;
								}
							} else {
								v269 = v246;
								break 'b36;
							}
						}
						v270 = bic_r(v247, v269);
						v271 = any(&v270);
						if v271 {
							'b52: {
								if v271 {
									(v864, v865, v866, v867) = (v270, splat(0u32 as u32), splat(v54 as u32), splat64(0u64 as u64));
									'l51: loop {
										(v875, v876, v877) = (v864, splat(0u32 as u32), splat(0u32 as u32));
										'l59: loop {
											'b78: {
												v878 = any(&v875);
												if v878 {
													v890 = clt_r(v876, splat(v176 as u32));
													v891 = and_r(v875, v890);
													v892 = any(&v891);
													if v892 {
														'b94: {
															v895 = (words2(v876)[first(&v891) & 7] as u32);
															v896 = ic666c2f02a327f42(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v891, v87, v156, v159, v162, v165, v177, v168, v171, v895, v172, v174);
															v897 = (v896 != 4294967295u32);
															if v897 {
																v900 = iec4805826488c37c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v891, v156, v165, v168, v895, v172);
																v902 = bsl_r(v891, ceq_r(splat(v900 as u32), v865), splat(if v897 { u32::MAX } else { 0 }));
																v905 = v902;
																break 'b94;
															} else {
																v905 = splat(if v897 { u32::MAX } else { 0 });
																break 'b94;
															}
														}
														'b117: {
															v906 = v905;
															v907 = and_r(v891, v906);
															v908 = any(&v907);
															if v908 {
																v910 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v171, v896);
																v912 = bsl_r(v907, add_r(v877, splat(v910 as u32)), v877);
																v915 = v912;
																break 'b117;
															} else {
																v915 = v877;
																break 'b117;
															}
														}
														v916 = bic_r(v891, v269);
														v917 = any(&v916);
														if v917 {
															v920 = bsl_r(v916, add_r(v876, splat(1u32 as u32)), v876);
															(v875, v876, v877) = (v916, v920, v915);
															continue 'l59;
														} else {
															v880 = v915;
															break 'b78;
														}
													} else {
														v880 = v877;
														break 'b78;
													}
												} else {
													v880 = v877;
													break 'b78;
												}
											}
											'b97: {
												v881 = bic_r(v864, v269);
												v883 = ceq_r(v880, splat(0u32 as u32));
												v884 = and_r(v881, v883);
												v885 = bic_r(v881, v884);
												v886 = bic_r(v885, v269);
												v887 = any(&v886);
												if v887 {
													'b108: {
														v923 = add_r(splat(5u32 as u32), v865);
														v927 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v886, v923), 4);
														v928 = (words2(v927)[first(&v886) & 7] as u32);
														v929 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v886, v87, v928);
														v930 = (words2(v880)[first(&v886) & 7] as u32);
														v931 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v886, v929, v930);
														if ((v931 == 4294967295u32)) {
															v939 = bsl_r(v886, splat(268435455u32 as u32), v866);
															v943 = v939;
															break 'b108;
														} else {
															v941 = bsl_r(v886, splat(v931 as u32), v866);
															v943 = v941;
															break 'b108;
														}
													}
													(v945, v946, v947, v948) = (v886, splat(0u32 as u32), v943, v867);
													'l118: loop {
														v949 = any(&v945);
														if v949 {
															v952 = clt_r(v946, splat(v176 as u32));
															v953 = and_r(v945, v952);
															v954 = any(&v953);
															if v954 {
																'b161: {
																	v957 = (words2(v946)[first(&v953) & 7] as u32);
																	v958 = ic666c2f02a327f42(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v953, v87, v156, v159, v162, v165, v177, v168, v171, v957, v172, v174);
																	v959 = (v958 == 4294967295u32);
																	if v959 {
																		v967 = splat(if v959 { u32::MAX } else { 0 });
																		break 'b161;
																	} else {
																		v963 = iec4805826488c37c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v953, v156, v165, v168, v957, v172);
																		v965 = bsl_r(v953, cne_r(splat(v963 as u32), v865), splat(if v959 { u32::MAX } else { 0 }));
																		v967 = v965;
																		break 'b161;
																	}
																}
																'b182: {
																	v968 = v967;
																	v969 = bic_r(v953, v968);
																	v970 = any(&v969);
																	if v970 {
																		v972 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v969, v171, v958);
																		v974 = bsl_r(v969, splat(if ((v972 == 0u32)) { u32::MAX } else { 0 }), v967);
																		v977 = v974;
																		break 'b182;
																	} else {
																		v977 = v967;
																		break 'b182;
																	}
																}
																'b206: {
																	v978 = v977;
																	v979 = and_r(v953, v978);
																	v980 = bic_r(v953, v979);
																	v981 = bic_r(v980, v269);
																	v982 = any(&v981);
																	if v982 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v958).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v947)[last(&v981)] as u32));
																		v992 = cne_r(v947, splat(268435455u32 as u32));
																		v993 = and_r(v981, v992);
																		v994 = any(&v993);
																		if v994 {
																			v1002 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v993, v171, v958);
																			v1004 = bsl_r(v993, add_r(v947, splat(v1002 as u32)), v947);
																			v1005 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v993, v171, v958);
																			v1008 = bsl_w(v993, add64(v948, splat64(((v1005 as u64)) as u64)), v948);
																			(v997, v998) = (v1004, v1008);
																			break 'b206;
																		} else {
																			(v997, v998) = (v947, v948);
																			break 'b206;
																		}
																	} else {
																		(v997, v998) = (v947, v948);
																		break 'b206;
																	}
																}
																v999 = bic_r(v953, v269);
																v1000 = any(&v999);
																if v1000 {
																	v1012 = bsl_r(v999, add_r(v946, splat(1u32 as u32)), v946);
																	(v945, v946, v947, v948) = (v999, v1012, v997, v998);
																	continue 'l118;
																} else {
																	(v935, v936) = (v943, v998);
																	break 'b97;
																}
															} else {
																(v935, v936) = (v943, v948);
																break 'b97;
															}
														} else {
															(v935, v936) = (v943, v948);
															break 'b97;
														}
													}
												} else {
													(v935, v936) = (v866, v867);
													break 'b97;
												}
											}
											v937 = any(&v881);
											if v937 {
												v1016 = bsl_r(v881, add_r(v865, splat(1u32 as u32)), v865);
												if v937 {
													v1019 = (words2(v1016)[first(&v881) & 7] as u32);
													if ((v1019 < 8u32)) {
														(v864, v865, v866, v867) = (v881, v1016, v935, v936);
														continue 'l51;
													} else {
														v869 = v936;
														break 'b52;
													}
												} else {
													v869 = v936;
													break 'b52;
												}
											} else {
												v869 = v936;
												break 'b52;
											}
										}
									}
								} else {
									v869 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							v870 = bic_r(v270, v269);
							v871 = any(&v870);
							if v871 {
								(v1027, v1028, v1029, v1030, v1031) = (v870, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l69: loop {
									'b89: {
										v1032 = any(&v1027);
										if v1032 {
											v1039 = clt_r(v1028, splat(v176 as u32));
											v1040 = and_r(v1027, v1039);
											v1041 = any(&v1040);
											if v1041 {
												'b111: {
													v1044 = (words2(v1028)[first(&v1040) & 7] as u32);
													v1045 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1040, v156, v165, v168, v1044, v172, v174);
													v1046 = (v1045 == 4294967295u32);
													if v1046 {
														v1054 = splat(if v1046 { u32::MAX } else { 0 });
														break 'b111;
													} else {
														v1050 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1040, v156, v165, v168, v1044, v172);
														v1052 = bsl_r(v1040, splat(if ((!v1050)) { u32::MAX } else { 0 }), splat(if v1046 { u32::MAX } else { 0 }));
														v1054 = v1052;
														break 'b111;
													}
												}
												'b134: {
													v1055 = v1054;
													v1056 = and_r(v1040, v1055);
													v1057 = bic_r(v1040, v1056);
													v1058 = bic_r(v1057, v269);
													v1059 = any(&v1058);
													if v1059 {
														v1062 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1063 = bsl_r(v1058, splat(v1062 as u32), v1029);
														v1064 = v1062;
														v1069 = bsl_r(v1058, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1064 as u32), v1028), splat(3u32 as u32)))), v1030);
														v1070 = (words2(v1069)[first(&v1058) & 7] as u32);
														v1072 = v168.wrapping_add(((v1070 as u64)));
														(((v1072 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1031))[last(&v1058)] as u32));
														v1076 = bsl_r(v1058, add_r(v1031, splat(1u32 as u32)), v1031);
														(v1079, v1080, v1081) = (v1063, v1069, v1076);
														break 'b134;
													} else {
														(v1079, v1080, v1081) = (v1029, v1030, v1031);
														break 'b134;
													}
												}
												v1082 = bic_r(v1040, v269);
												v1083 = any(&v1082);
												if v1083 {
													v1086 = bsl_r(v1082, add_r(v1028, splat(1u32 as u32)), v1028);
													(v1027, v1028, v1029, v1030, v1031) = (v1082, v1086, v1079, v1080, v1081);
													continue 'l69;
												} else {
													v1034 = v1081;
													break 'b89;
												}
											} else {
												v1034 = v1031;
												break 'b89;
											}
										} else {
											v1034 = v1031;
											break 'b89;
										}
									}
									v1035 = bic_r(v870, v269);
									v1036 = any(&v1035);
									if v1036 {
										'b124: {
											(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1034)[last(&v1035)] as u32));
											if v1036 {
												(v1093, v1094, v1095, v1096, v1097, v1098) = (v1035, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v869);
												'l123: loop {
													(v1106, v1107, v1108) = (v1093, splat(0u32 as u32), splat(0u32 as u32));
													'l135: loop {
														'b156: {
															v1109 = any(&v1106);
															if v1109 {
																v1121 = clt_r(v1107, splat(v176 as u32));
																v1122 = and_r(v1106, v1121);
																v1123 = any(&v1122);
																if v1123 {
																	'b172: {
																		v1126 = (words2(v1107)[first(&v1122) & 7] as u32);
																		v1127 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1122, v156, v165, v168, v1126, v172, v174);
																		v1128 = ceq_r(splat(v1127 as u32), v1094);
																		v1129 = v1128;
																		v1130 = and_r(v1122, v1129);
																		v1131 = any(&v1130);
																		if v1131 {
																			v1134 = (words2(v1107)[first(&v1130) & 7] as u32);
																			v1135 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1130, v156, v165, v168, v1134, v172);
																			v1137 = bsl_r(v1130, splat(if ((!v1135)) { u32::MAX } else { 0 }), v1128);
																			v1140 = v1137;
																			break 'b172;
																		} else {
																			v1140 = v1128;
																			break 'b172;
																		}
																	}
																	v1141 = v1140;
																	v1142 = and_r(v1122, v1141);
																	v1144 = bsl_r(v1142, add_r(v1108, splat(1u32 as u32)), v1108);
																	v1145 = bic_r(v1122, v269);
																	v1146 = any(&v1145);
																	if v1146 {
																		v1149 = bsl_r(v1145, add_r(v1107, splat(1u32 as u32)), v1107);
																		(v1106, v1107, v1108) = (v1145, v1149, v1144);
																		continue 'l135;
																	} else {
																		v1111 = v1144;
																		break 'b156;
																	}
																} else {
																	v1111 = v1108;
																	break 'b156;
																}
															} else {
																v1111 = v1108;
																break 'b156;
															}
														}
														'b175: {
															v1112 = bic_r(v1093, v269);
															v1114 = ceq_r(v1111, splat(0u32 as u32));
															v1115 = and_r(v1112, v1114);
															v1116 = bic_r(v1112, v1115);
															v1117 = bic_r(v1116, v269);
															v1118 = any(&v1117);
															if v1118 {
																'b185: {
																	v1152 = add_r(splat(5u32 as u32), v1094);
																	v1156 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v1117, v1152), 4);
																	v1157 = (words2(v1156)[first(&v1117) & 7] as u32);
																	v1158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1117, v87, v1157);
																	v1159 = (words2(v1111)[first(&v1117) & 7] as u32);
																	v1160 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1117, v1158, v1159);
																	if ((v1160 == 4294967295u32)) {
																		v1170 = bsl_r(v1117, splat(268435455u32 as u32), v1095);
																		v1174 = v1170;
																		break 'b185;
																	} else {
																		v1172 = bsl_r(v1117, splat(v1160 as u32), v1095);
																		v1174 = v1172;
																		break 'b185;
																	}
																}
																(v1176, v1177, v1178, v1179, v1180, v1181) = (v1117, splat(0u32 as u32), v1096, v1097, v1174, v1098);
																'l195: loop {
																	v1182 = any(&v1176);
																	if v1182 {
																		v1185 = clt_r(v1177, splat(v176 as u32));
																		v1186 = and_r(v1176, v1185);
																		v1187 = any(&v1186);
																		if v1187 {
																			'b227: {
																				v1190 = (words2(v1177)[first(&v1186) & 7] as u32);
																				v1191 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1186, v156, v165, v168, v1190, v172, v174);
																				v1192 = cne_r(splat(v1191 as u32), v1094);
																				v1193 = v1192;
																				v1194 = bic_r(v1186, v1193);
																				v1195 = any(&v1194);
																				if v1195 {
																					v1198 = (words2(v1177)[first(&v1194) & 7] as u32);
																					v1199 = ic13004f6f291594b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1194, v156, v165, v168, v1198, v172);
																					v1200 = bsl_r(v1194, splat(if v1199 { u32::MAX } else { 0 }), v1192);
																					v1203 = v1200;
																					break 'b227;
																				} else {
																					v1203 = v1192;
																					break 'b227;
																				}
																			}
																			'b240: {
																				v1204 = v1203;
																				v1205 = and_r(v1186, v1204);
																				v1206 = bic_r(v1186, v1205);
																				v1207 = bic_r(v1206, v269);
																				v1208 = any(&v1207);
																				if v1208 {
																					v1211 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1212 = bsl_r(v1207, splat(v1211 as u32), v1178);
																					v1213 = v1211;
																					v1218 = bsl_r(v1207, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1213 as u32), v1177), splat(3u32 as u32)))), v1179);
																					v1219 = (words2(v1218)[first(&v1207) & 7] as u32);
																					v1221 = v168.wrapping_add(((v1219 as u64)));
																					(((v1221 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1180))[last(&v1207)] as u32));
																					v1225 = cne_r(v1180, splat(268435455u32 as u32));
																					v1226 = and_r(v1207, v1225);
																					v1228 = bsl_r(v1226, add_r(v1180, splat(1u32 as u32)), v1180);
																					v1230 = bsl_w(v1226, add64(v1181, splat64(1u64 as u64)), v1181);
																					(v1233, v1234, v1235, v1236) = (v1212, v1218, v1228, v1230);
																					break 'b240;
																				} else {
																					(v1233, v1234, v1235, v1236) = (v1178, v1179, v1180, v1181);
																					break 'b240;
																				}
																			}
																			v1237 = bic_r(v1186, v269);
																			v1238 = any(&v1237);
																			if v1238 {
																				v1241 = bsl_r(v1237, add_r(v1177, splat(1u32 as u32)), v1177);
																				(v1176, v1177, v1178, v1179, v1180, v1181) = (v1237, v1241, v1233, v1234, v1235, v1236);
																				continue 'l195;
																			} else {
																				(v1164, v1165, v1166, v1167) = (v1174, v1233, v1234, v1236);
																				break 'b175;
																			}
																		} else {
																			(v1164, v1165, v1166, v1167) = (v1174, v1178, v1179, v1181);
																			break 'b175;
																		}
																	} else {
																		(v1164, v1165, v1166, v1167) = (v1174, v1178, v1179, v1181);
																		break 'b175;
																	}
																}
															} else {
																(v1164, v1165, v1166, v1167) = (v1095, v1096, v1097, v1098);
																break 'b175;
															}
														}
														v1168 = any(&v1112);
														if v1168 {
															v1245 = bsl_r(v1112, add_r(v1094, splat(1u32 as u32)), v1094);
															if v1168 {
																v1248 = (words2(v1245)[first(&v1112) & 7] as u32);
																if ((v1248 < 8u32)) {
																	(v1093, v1094, v1095, v1096, v1097, v1098) = (v1112, v1245, v1164, v1165, v1166, v1167);
																	continue 'l123;
																} else {
																	v1100 = v1167;
																	break 'b124;
																}
															} else {
																v1100 = v1167;
																break 'b124;
															}
														} else {
															v1100 = v1167;
															break 'b124;
														}
													}
												}
											} else {
												v1100 = v869;
												break 'b124;
											}
										}
										v1101 = bic_r(v1035, v269);
										v1102 = any(&v1101);
										if v1102 {
											v1254 = v251.wrapping_add(344u64);
											v1255 = (((v1254 as u64)) as *const u64).read_unaligned();
											(((v1254 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1255 as u64), v1100))[last(&v1101)] as u64));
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
		} else {
			return ;
		}
	}
}

/// `rr_leaf`, called.
pub(super) unsafe fn i3cda3fbbd95a7d42(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = ifa5549b0452963ce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = ie90fbac569dc9099(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `enc_raw`, called.
pub(super) unsafe fn i3ce32af614630a3a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v58: R<2>;
	let mut v61: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = i4a4dfdeadb715db8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, add_r(splat(v20 as u32), a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i0624f476297c53ed(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
				v45 = ic6dd9dc673fc1264(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v26, v24);
				v46 = i4a4dfdeadb715db8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v44, v45);
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i0624f476297c53ed(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 2]));
					v42 = v51;
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v58 = add_r(splat(v30 as u32), mul_r(splat(8u32 as u32), add_r(splat(v24.wrapping_mul(v32) as u32), a2)));
						v61 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v58), 1);
						v42 = v61;
						break 'b3;
					} else {
						v67 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), add_r(splat(v24.wrapping_mul(v32.wrapping_add(1u32)) as u32), a2)));
						v70 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v67), 1);
						v71 = cat_w(v70, R([vdupq_n_u32(0); 2]));
						v42 = v71;
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `enc_row`, called.
pub(super) unsafe fn i3d06eb10e9bee628(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v24: u32;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v10.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(v14.wrapping_add(a1).wrapping_mul(v16).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
	return v24.checked_rem(v16).unwrap_or(0);
}

/// `merge_encruns_inner`, called.
pub(super) unsafe fn i3d2f887ad898c2df(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i058451c2e0d9d496(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i0bab71d10aa5df95(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i9b46c2b8cfa216a4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_t_hop`, called.
pub(super) unsafe fn i3d3cfdbb9e1fe385(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v7 = a3.wrapping_add(a4);
		v8 = a3.wrapping_add(1u32);
		if ((v7 < v8)) {
			v13 = v8;
			break 'b3;
		} else {
			v13 = v7;
			break 'b3;
		}
	}
	'b6: {
		v18 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 < v18)) {
			v23 = v13;
			break 'b6;
		} else {
			v23 = v18;
			break 'b6;
		}
	}
	'b9: {
		if ((v23 < v8)) {
			v28 = v8;
			break 'b9;
		} else {
			v28 = v23;
			break 'b9;
		}
	}
	return v28;
}

/// `consolidate_ranks_items_inner`, called.
pub(super) unsafe fn i3d43d2c2ec3a7131(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = ib63dd59cdbc3469b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

