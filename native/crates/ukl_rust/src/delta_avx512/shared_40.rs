//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia785837f98e3b712(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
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
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<2>;
	let mut v186: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v214: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v237: u64;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v230: R<1>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: bool;
	let mut v258: u32;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v270: R<1>;
	let mut v280: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v294: R<1>;
	let mut v296: u32;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v839: u32;
	let mut v840: R<1>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v318: R<1>;
	let mut v319: R<2>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v350: bool;
	let mut v850: bool;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v339: R<1>;
	let mut v358: u32;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v352: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v852: R<1>;
	let mut v1005: bool;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: bool;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: bool;
	let mut v1007: R<1>;
	let mut v386: u32;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v873: R<1>;
	let mut v875: R<1>;
	let mut v878: R<1>;
	let mut v901: u32;
	let mut v902: u64;
	let mut v903: u32;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v910: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<2>;
	let mut v913: R<1>;
	let mut v914: R<2>;
	let mut v1015: u32;
	let mut v1016: u32;
	let mut v1017: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v427: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v920: bool;
	let mut v1025: R<1>;
	let mut v1021: R<1>;
	let mut v1023: R<1>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v883: u32;
	let mut v884: u32;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v923: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v990: u32;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: bool;
	let mut v1062: u32;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<2>;
	let mut v1068: R<2>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v435: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1033: u32;
	let mut v1034: R<1>;
	let mut v1039: R<1>;
	let mut v1041: R<2>;
	let mut v1045: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v420: R<1>;
	let mut v457: bool;
	let mut v894: R<1>;
	let mut v935: R<1>;
	let mut v937: R<1>;
	let mut v940: R<1>;
	let mut v1051: R<1>;
	let mut v1052: bool;
	let mut v1075: bool;
	let mut v1204: u64;
	let mut v1205: u64;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v1055: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: bool;
	let mut v1077: R<1>;
	let mut v470: u32;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: u32;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v461: bool;
	let mut v945: u32;
	let mut v946: u32;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v1091: u32;
	let mut v1092: u32;
	let mut v1093: bool;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v497: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v1096: R<1>;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1117: u32;
	let mut v1118: u64;
	let mut v1119: u32;
	let mut v1120: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1126: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<2>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<2>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v591: R<1>;
	let mut v592: u64;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v961: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v971: R<1>;
	let mut v972: R<2>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: bool;
	let mut v1140: bool;
	let mut v512: u32;
	let mut v513: u32;
	let mut v514: u32;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v976: u32;
	let mut v977: u32;
	let mut v979: R<1>;
	let mut v980: u32;
	let mut v983: R<2>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v1110: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: bool;
	let mut v1196: u32;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v519: bool;
	let mut v581: R<1>;
	let mut v603: u64;
	let mut v604: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v987: R<1>;
	let mut v1148: u32;
	let mut v1149: u32;
	let mut v1150: bool;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v613: u32;
	let mut v614: u64;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v1157: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v577: R<1>;
	let mut v537: u32;
	let mut v538: u64;
	let mut v540: u32;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: u32;
	let mut v549: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v619: bool;
	let mut v1158: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: bool;
	let mut v554: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v1165: u32;
	let mut v1166: R<1>;
	let mut v1171: R<1>;
	let mut v1173: R<2>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1182: R<2>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v634: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v1189: R<1>;
	let mut v1190: bool;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v562: R<1>;
	let mut v643: R<1>;
	let mut v655: bool;
	let mut v1193: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v665: u32;
	let mut v667: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v673: u32;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v709: u32;
	let mut v710: u32;
	let mut v711: u32;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v716: bool;
	let mut v830: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v826: R<1>;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v739: u32;
	let mut v740: u64;
	let mut v742: u32;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: u32;
	let mut v751: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v765: R<2>;
	let mut v768: R<1>;
	let mut v772: R<1>;
	let mut v776: R<1>;
	let mut v778: R<2>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: bool;
	let mut v813: R<1>;
	let mut v817: R<1>;
	let mut v818: bool;
	let mut v802: R<1>;
	let mut v804: R<1>;
	let mut v822: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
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
				v156 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = fla((cx.fp as u64).wrapping_add(22528), 48);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = fla((cx.fp as u64).wrapping_add(24064), 48);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				cpy(at((cx.fp as u64).wrapping_add(24064), iota(0), 48), [(v186 as u64); 16], &v150, 48);
				cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(24064), &v150, 48);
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
									v212 = (words1(v192)[first(&v208) & 15] as u32);
									v213 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									v214 = (v213 != 4294967295u32);
									if v214 {
										v217 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										v218 = bsl_r(v208, v217, splat(if v214 { u32::MAX } else { 0 }));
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
						v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v237 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 15] as u64);
							v238 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v237);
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
							v251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v247, v87, v250);
							v253 = (((v251.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v254 = (v253 != 0u32);
							if v254 {
								v258 = (((v251.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v260 = bsl_r(v247, splat(if ((v258 == 0u32)) { u32::MAX } else { 0 }), splat(if v254 { u32::MAX } else { 0 }));
								v263 = v260;
								break 'b31;
							} else {
								v263 = splat(if v254 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b35: {
							v264 = v263;
							v265 = and_r(v247, v264);
							v266 = any(&v265);
							if v266 {
								(v274, v275, v276, v277, v278, v279) = (v265, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v280 = any(&v274);
										if v280 {
											v288 = clt_r(v275, splat(8u32 as u32));
											v289 = and_r(v274, v288);
											v290 = any(&v289);
											if v290 {
												'b51: {
													v294 = add_r(splat(v174.wrapping_mul(8u32) as u32), v275);
													v296 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v299 = add_r(add_r(splat(v296 as u32), mul_r(splat(128u32 as u32), v294)), splat(8u32 as u32));
													v302 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v289, v299), 1);
													v304 = bsl_r(v289, cne_r(v302, splat(0u32 as u32)), v276);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 1]));
													v307 = and_r(v289, v306);
													v308 = bic_r(v289, v307);
													v309 = bic_r(v308, v246);
													v310 = any(&v309);
													if v310 {
														v313 = bsl_r(v309, splat(if true { u32::MAX } else { 0 }), v277);
														v314 = add_r(splat(5u32 as u32), v275);
														v318 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v309, v314), 4);
														v319 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v309, v87, v318);
														v321 = lda_u32(add64(v319, splat64(328u64 as u64)), v309);
														v323 = bsl_r(v309, ceq_r(v321, splat(810440018u32 as u32)), v278);
														v324 = v323;
														v325 = and_r(v309, v324);
														v327 = lda_u32(add64(v319, splat64(332u64 as u64)), v325);
														v329 = bsl_r(v325, add_r(v279, v327), v279);
														(v332, v333, v334) = (v313, v323, v329);
														break 'b51;
													} else {
														(v332, v333, v334) = (v277, v278, v279);
														break 'b51;
													}
												}
												v335 = bic_r(v289, v246);
												v336 = any(&v335);
												if v336 {
													v339 = bsl_r(v335, add_r(v275, splat(1u32 as u32)), v275);
													(v274, v275, v276, v277, v278, v279) = (v335, v339, v304, v332, v333, v334);
													continue 'l34;
												} else {
													(v282, v283) = (v334, v332);
													break 'b42;
												}
											} else {
												(v282, v283) = (v279, v277);
												break 'b42;
											}
										} else {
											(v282, v283) = (v279, v277);
											break 'b42;
										}
									}
									v284 = bic_r(v265, v246);
									v285 = any(&v284);
									if v285 {
										(v344, v345, v346, v347, v348, v349) = (v284, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v282);
										'l52: loop {
											'b65: {
												v350 = any(&v344);
												if v350 {
													v358 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v359 = bsl_r(v344, splat(v358 as u32), v346);
													v361 = clt_r(v345, v359);
													v362 = and_r(v344, v361);
													v363 = any(&v362);
													if v363 {
														'b82: {
															v366 = mul_r(splat(8u32 as u32), v345);
															v369 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v366, splat(4u32 as u32))));
															v372 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v362, v369), 1);
															v373 = bsl_r(v362, v372, v347);
															v374 = cne_r(v373, splat(4294967295u32 as u32));
															v375 = v374;
															v376 = and_r(v362, v375);
															v379 = and_r(v374, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v373.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v380 = v379;
															v381 = and_r(v362, v380);
															v382 = any(&v381);
															if v382 {
																v386 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v389 = add_r(add_r(splat(v386 as u32), mul_r(splat(128u32 as u32), v373)), splat(8u32 as u32));
																v392 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v381, v389), 1);
																v394 = bsl_r(v381, cne_r(v392, splat(0u32 as u32)), v379);
																v397 = v394;
																break 'b82;
															} else {
																v397 = v379;
																break 'b82;
															}
														}
														'b104: {
															v398 = v397;
															v399 = and_r(v362, v398);
															v400 = any(&v399);
															if v400 {
																v404 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v366, splat(2u32 as u32))));
																v407 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v399, v404), 1);
																v408 = bsl_r(v399, v407, v348);
																v409 = i802d65a46430d49e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v399, v87, v408);
																v411 = bsl_r(v399, add_r(v349, v409), v349);
																(v414, v415) = (v408, v411);
																break 'b104;
															} else {
																(v414, v415) = (v348, v349);
																break 'b104;
															}
														}
														v416 = bic_r(v362, v246);
														v417 = any(&v416);
														if v417 {
															v420 = bsl_r(v416, add_r(v345, splat(1u32 as u32)), v345);
															(v344, v345, v346, v347, v348, v349) = (v416, v420, v359, v373, v414, v415);
															continue 'l52;
														} else {
															v352 = v415;
															break 'b65;
														}
													} else {
														v352 = v349;
														break 'b65;
													}
												} else {
													v352 = v349;
													break 'b65;
												}
											}
											v353 = v283;
											v354 = and_r(v284, v353);
											v355 = any(&v354);
											if v355 {
												(v425, v426) = (v354, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v427 = any(&v425);
														if v427 {
															v439 = clt_r(v426, mul_r(splat(2u32 as u32), v352));
															v440 = and_r(v425, v439);
															v441 = any(&v440);
															if v441 {
																v445 = bsl_r(v440, mul_r(v426, splat(2u32 as u32)), v426);
																v446 = bic_r(v440, v246);
																(v425, v426) = (v446, v445);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v429 = bic_r(v354, v246);
													v431 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v426));
													v433 = add_r(add_r(v431, splat(4u32 as u32)), splat(160u32 as u32));
													v435 = (((base_on(&v429, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v449, v450, v451, v452, v453, v454, v455, v456) = (v429, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v433);
													'l119: loop {
														'b139: {
															v457 = any(&v449);
															if v457 {
																v464 = clt_r(v450, splat(v435 as u32));
																v465 = and_r(v449, v464);
																v466 = any(&v465);
																if v466 {
																	v470 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v472 = add_r(splat(v470 as u32), mul_r(splat(4u32 as u32), v450));
																	v475 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v465, v472), 1);
																	v476 = bsl_r(v465, v475, v451);
																	v478 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v480 = add_r(splat(v478 as u32), mul_r(splat(4u32 as u32), v476));
																	v483 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v465, v480), 1);
																	v484 = bsl_r(v465, v483, v452);
																	v485 = add_r(v484, splat(24u32 as u32));
																	v488 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v465, v485), 1);
																	(v491, v492, v493, v494, v495, v496) = (v465, splat(1u32 as u32), v453, v454, v455, v456);
																	'l145: loop {
																		'b164: {
																			v497 = any(&v491);
																			if v497 {
																				v507 = clt_r(v492, v488);
																				v508 = and_r(v491, v507);
																				v509 = any(&v508);
																				if v509 {
																					'b187: {
																						v512 = (words1(v450)[first(&v508) & 15] as u32);
																						v513 = (words1(v492)[first(&v508) & 15] as u32);
																						v514 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v508, v156, v165, v174, v512, v513);
																						if ((v514 == 0u32)) {
																							(v524, v525, v526, v527) = (v493, v494, v495, v496);
																							break 'b187;
																						} else {
																							v519 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v508, v156, v165, v174, v512, v513, v514);
																							if ((!v519)) {
																								(v524, v525, v526, v527) = (v493, v494, v495, v496);
																								break 'b187;
																							} else {
																								if v509 {
																									v537 = (((v101.wrapping_add((((5u32.wrapping_add(((v514.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v538 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v508, v87, v537);
																									v540 = (((v538.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v542 = bsl_r(v508, splat(if ((v540 == 810440018u32)) { u32::MAX } else { 0 }), v493);
																									v543 = v542;
																									v544 = and_r(v508, v543);
																									v545 = bic_r(v508, v543);
																									v547 = (((base_on(&v544, (v538.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v549 = bsl_r(v545, splat(0u32 as u32), bsl_r(v544, splat(v547 as u32), v494));
																									(v552, v553) = (v508, splat(16u32 as u32));
																									'l202: loop {
																										'b215: {
																											v554 = any(&v552);
																											if v554 {
																												v566 = clt_r(v553, mul_r(splat(2u32 as u32), v549));
																												v567 = and_r(v552, v566);
																												v568 = any(&v567);
																												if v568 {
																													v572 = bsl_r(v567, mul_r(v553, splat(2u32 as u32)), v553);
																													v573 = bic_r(v567, v246);
																													(v552, v553) = (v573, v572);
																													continue 'l202;
																												} else {
																													break 'b215;
																												}
																											} else {
																												break 'b215;
																											}
																										}
																										v556 = bic_r(v508, v246);
																										v558 = bsl_r(v556, add_r(v495, splat(1u32 as u32)), v495);
																										v562 = bsl_r(v556, add_r(v496, mul_r(splat(4u32 as u32), add_r(v553, v549))), v496);
																										(v524, v525, v526, v527) = (v542, v549, v558, v562);
																										break 'b187;
																									}
																								} else {
																									(v524, v525, v526, v527) = (v493, v494, v495, v496);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v528 = bic_r(v508, v246);
																					v529 = any(&v528);
																					if v529 {
																						v577 = bsl_r(v528, add_r(v492, splat(1u32 as u32)), v492);
																						(v491, v492, v493, v494, v495, v496) = (v528, v577, v524, v525, v526, v527);
																						continue 'l145;
																					} else {
																						(v499, v500, v501, v502) = (v524, v525, v526, v527);
																						break 'b164;
																					}
																				} else {
																					(v499, v500, v501, v502) = (v493, v494, v495, v496);
																					break 'b164;
																				}
																			} else {
																				(v499, v500, v501, v502) = (v493, v494, v495, v496);
																				break 'b164;
																			}
																		}
																		v503 = bic_r(v465, v246);
																		v504 = any(&v503);
																		if v504 {
																			v581 = bsl_r(v503, add_r(v450, splat(1u32 as u32)), v450);
																			(v449, v450, v451, v452, v453, v454, v455, v456) = (v503, v581, v476, v484, v499, v500, v501, v502);
																			continue 'l119;
																		} else {
																			(v459, v460) = (v501, v502);
																			break 'b139;
																		}
																	}
																} else {
																	(v459, v460) = (v455, v456);
																	break 'b139;
																}
															} else {
																(v459, v460) = (v455, v456);
																break 'b139;
															}
														}
														v461 = any(&v429);
														if v461 {
															'b165: {
																v585 = cgt_r(v459, splat(8u32 as u32));
																v586 = and_r(v429, v585);
																v587 = any(&v586);
																if v587 {
																	{ let a = [(v251.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v586); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v592 = v112.wrapping_add(360u64);
																	(((v592 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v595 = orr_r(v246, v586);
																	v598 = v595;
																	break 'b165;
																} else {
																	v598 = v246;
																	break 'b165;
																}
															}
															v599 = bic_r(v429, v598);
															v600 = any(&v599);
															if v600 {
																v603 = (l64(cat_w(v460, R([vdupq_n_u32(0); 1])))[first(&v599) & 15] as u64);
																v604 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v599, v112, 15u32, v603);
																v606 = splat(if ((!v604)) { u32::MAX } else { 0 });
																v607 = and_r(v599, v606);
																v608 = orr_r(v598, v607);
																v609 = bic_r(v599, v608);
																v610 = any(&v609);
																if v610 {
																	v613 = (((v181 as u64)) as *const u32).read_unaligned();
																	v614 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v609, v87, v613);
																	(v617, v618) = (v609, splat(0u32 as u32));
																	'l200: loop {
																		'b211: {
																			v619 = any(&v617);
																			if v619 {
																				v628 = clt_r(v618, v426);
																				v629 = and_r(v617, v628);
																				v630 = any(&v629);
																				if v630 {
																					v634 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v618));
																					{ let i = words1(v634); stj_u32(v629, splat(0u32 as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v638 = bic_r(v629, v608);
																					v639 = any(&v638);
																					if v639 {
																						v643 = bsl_r(v638, add_r(v618, splat(1u32 as u32)), v618);
																						(v617, v618) = (v638, v643);
																						continue 'l200;
																					} else {
																						break 'b211;
																					}
																				} else {
																					break 'b211;
																				}
																			} else {
																				break 'b211;
																			}
																		}
																		(((v614.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v609)] as u32));
																		{ let i = words1(v431); stj_u32(v609, v459, |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v646, v647, v648, v649, v650, v651, v652, v653, v654) = (v609, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v433);
																		'l218: loop {
																			'b225: {
																				v655 = any(&v646);
																				if v655 {
																					v659 = clt_r(v647, splat(v435 as u32));
																					v660 = and_r(v646, v659);
																					v661 = any(&v660);
																					if v661 {
																						v665 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v667 = add_r(splat(v665 as u32), mul_r(splat(4u32 as u32), v647));
																						v670 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v660, v667), 1);
																						v671 = bsl_r(v660, v670, v648);
																						v673 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v675 = add_r(splat(v673 as u32), mul_r(splat(4u32 as u32), v671));
																						v678 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v660, v675), 1);
																						v679 = bsl_r(v660, v678, v649);
																						v680 = add_r(v679, splat(24u32 as u32));
																						v683 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v660, v680), 1);
																						(v686, v687, v688, v689, v690, v691, v692) = (v660, splat(1u32 as u32), v650, v651, v652, v653, v654);
																						'l226: loop {
																							'b233: {
																								v693 = any(&v686);
																								if v693 {
																									v704 = clt_r(v687, v683);
																									v705 = and_r(v686, v704);
																									v706 = any(&v705);
																									if v706 {
																										'b238: {
																											v709 = (words1(v647)[first(&v705) & 15] as u32);
																											v710 = (words1(v687)[first(&v705) & 15] as u32);
																											v711 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v705, v156, v165, v174, v709, v710);
																											if ((v711 == 0u32)) {
																												(v721, v722, v723, v724, v725) = (v688, v689, v690, v691, v692);
																												break 'b238;
																											} else {
																												v716 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v705, v156, v165, v174, v709, v710, v711);
																												if ((!v716)) {
																													(v721, v722, v723, v724, v725) = (v688, v689, v690, v691, v692);
																													break 'b238;
																												} else {
																													if v706 {
																														v729 = v711.wrapping_sub(1u32);
																														v730 = (v729 & 255u32);
																														v731 = bsl_r(v705, v431, v688);
																														v732 = add_r(v731, splat(4u32 as u32));
																														v734 = add_r(v732, mul_r(splat(20u32 as u32), v689));
																														v739 = (((v101.wrapping_add((((5u32.wrapping_add(v730) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v740 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v705, v87, v739);
																														v742 = (((v740.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v744 = bsl_r(v705, splat(if ((v742 == 810440018u32)) { u32::MAX } else { 0 }), v690);
																														v745 = v744;
																														v746 = and_r(v705, v745);
																														v747 = bic_r(v705, v745);
																														v749 = (((base_on(&v746, (v740.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																														v751 = bsl_r(v747, splat(0u32 as u32), bsl_r(v746, splat(v749 as u32), v691));
																														(v754, v755) = (v705, splat(16u32 as u32));
																														'l245: loop {
																															'b250: {
																																v756 = any(&v754);
																																if v756 {
																																	v785 = clt_r(v755, mul_r(splat(2u32 as u32), v751));
																																	v786 = and_r(v754, v785);
																																	v787 = any(&v786);
																																	if v787 {
																																		v791 = bsl_r(v786, mul_r(v755, splat(2u32 as u32)), v755);
																																		v792 = bic_r(v786, v608);
																																		(v754, v755) = (v792, v791);
																																		continue 'l245;
																																	} else {
																																		break 'b250;
																																	}
																																} else {
																																	break 'b250;
																																}
																															}
																															v758 = bic_r(v705, v608);
																															v759 = add_r(v734, splat(0u32 as u32));
																															{ let i = words1(v759); stj_u32(v758, splat(v730 as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v763 = add_r(v734, splat(4u32 as u32));
																															v765 = add64(splat64(v614 as u64), cat_w(v763, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v763); stj_u32(v758, splat(v729.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v768 = add_r(v734, splat(8u32 as u32));
																															{ let i = words1(v768); stj_u32(v758, v755, |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v772 = add_r(v734, splat(12u32 as u32));
																															{ let i = words1(v772); stj_u32(v758, v692, |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v776 = add_r(v734, splat(16u32 as u32));
																															v778 = add64(splat64(v614 as u64), cat_w(v776, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v776); stj_u32(v758, add_r(v692, mul_r(splat(4u32 as u32), v755)), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v795, v796) = (v758, splat(0u32 as u32));
																															'l251: loop {
																																'b256: {
																																	v797 = any(&v795);
																																	if v797 {
																																		v807 = clt_r(v796, v755);
																																		v808 = and_r(v795, v807);
																																		v809 = any(&v808);
																																		if v809 {
																																			v813 = add_r(v692, mul_r(splat(4u32 as u32), v796));
																																			{ let i = words1(v813); stj_u32(v808, splat(0u32 as u32), |j| ((0u64.wrapping_add((v614 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v817 = bic_r(v808, v608);
																																			v818 = any(&v817);
																																			if v818 {
																																				v822 = bsl_r(v817, add_r(v796, splat(1u32 as u32)), v796);
																																				(v795, v796) = (v817, v822);
																																				continue 'l251;
																																			} else {
																																				break 'b256;
																																			}
																																		} else {
																																			break 'b256;
																																		}
																																	} else {
																																		break 'b256;
																																	}
																																}
																																v802 = bsl_r(v758, add_r(v692, mul_r(splat(4u32 as u32), add_r(v755, v751))), v692);
																																v804 = bsl_r(v758, add_r(v689, splat(1u32 as u32)), v689);
																																(v721, v722, v723, v724, v725) = (v731, v804, v744, v751, v802);
																																break 'b238;
																															}
																														}
																													} else {
																														(v721, v722, v723, v724, v725) = (v688, v689, v690, v691, v692);
																														break 'b238;
																													}
																												}
																											}
																										}
																										v726 = bic_r(v705, v608);
																										v727 = any(&v726);
																										if v727 {
																											v826 = bsl_r(v726, add_r(v687, splat(1u32 as u32)), v687);
																											(v686, v687, v688, v689, v690, v691, v692) = (v726, v826, v721, v722, v723, v724, v725);
																											continue 'l226;
																										} else {
																											(v695, v696, v697, v698, v699) = (v721, v722, v723, v724, v725);
																											break 'b233;
																										}
																									} else {
																										(v695, v696, v697, v698, v699) = (v688, v689, v690, v691, v692);
																										break 'b233;
																									}
																								} else {
																									(v695, v696, v697, v698, v699) = (v688, v689, v690, v691, v692);
																									break 'b233;
																								}
																							}
																							v700 = bic_r(v660, v608);
																							v701 = any(&v700);
																							if v701 {
																								v830 = bsl_r(v700, add_r(v647, splat(1u32 as u32)), v647);
																								(v646, v647, v648, v649, v650, v651, v652, v653, v654) = (v700, v830, v671, v679, v695, v696, v697, v698, v699);
																								continue 'l218;
																							} else {
																								break 'b225;
																							}
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			if v610 {
																				(((v251.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v426)[last(&v609)] as u32));
																				v270 = v608;
																				break 'b35;
																			} else {
																				v270 = v608;
																				break 'b35;
																			}
																		}
																	}
																} else {
																	v270 = v608;
																	break 'b35;
																}
															} else {
																v270 = v598;
																break 'b35;
															}
														} else {
															v270 = v246;
															break 'b35;
														}
													}
												}
											} else {
												v270 = v246;
												break 'b35;
											}
										}
									} else {
										v270 = v246;
										break 'b35;
									}
								}
							} else {
								v270 = v246;
								break 'b35;
							}
						}
						v271 = bic_r(v247, v270);
						v272 = any(&v271);
						if v272 {
							'b50: {
								if v272 {
									(v839, v840, v841) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l49: loop {
										(v847, v848, v849) = (v271, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v850 = any(&v847);
												if v850 {
													v861 = clt_r(v848, splat(v176 as u32));
													v862 = and_r(v847, v861);
													v863 = any(&v862);
													if v863 {
														'b84: {
															v866 = ia5fef9aaf6350f59(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v862, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v848, v172, v174);
															v867 = cne_r(v866, splat(4294967295u32 as u32));
															v868 = v867;
															v869 = and_r(v862, v868);
															v870 = any(&v869);
															if v870 {
																v873 = i5431b413c9cfecc1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v869, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v848, v172);
																v875 = bsl_r(v869, ceq_r(v873, splat(v839 as u32)), v867);
																v878 = v875;
																break 'b84;
															} else {
																v878 = v867;
																break 'b84;
															}
														}
														'b108: {
															v879 = v878;
															v880 = and_r(v862, v879);
															v881 = any(&v880);
															if v881 {
																v883 = (words1(v866)[first(&v880) & 15] as u32);
																v884 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v880, v171, v883);
																v886 = bsl_r(v880, add_r(v849, splat(v884 as u32)), v849);
																v889 = v886;
																break 'b108;
															} else {
																v889 = v849;
																break 'b108;
															}
														}
														v890 = bic_r(v862, v270);
														v891 = any(&v890);
														if v891 {
															v894 = bsl_r(v890, add_r(v848, splat(1u32 as u32)), v848);
															(v847, v848, v849) = (v890, v894, v889);
															continue 'l53;
														} else {
															v852 = v889;
															break 'b68;
														}
													} else {
														v852 = v849;
														break 'b68;
													}
												} else {
													v852 = v849;
													break 'b68;
												}
											}
											'b86: {
												v854 = ceq_r(v852, splat(0u32 as u32));
												v855 = and_r(v271, v854);
												v856 = bic_r(v271, v855);
												v857 = bic_r(v856, v270);
												v858 = any(&v857);
												if v858 {
													v901 = (((v101.wrapping_add((((5u32.wrapping_add(v839) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v902 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v857, v87, v901);
													v903 = (words1(v852)[first(&v857) & 15] as u32);
													v904 = i0d2deb9eacb86748(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v857, splat64(v902 as u64), v903);
													v906 = ceq_r(v904, splat(4294967295u32 as u32));
													v907 = and_r(v857, v906);
													v908 = bic_r(v857, v906);
													v910 = bsl_r(v908, v904, bsl_r(v907, splat(268435455u32 as u32), v840));
													(v916, v917, v918, v919) = (v857, splat(0u32 as u32), v910, v841);
													'l85: loop {
														v920 = any(&v916);
														if v920 {
															v923 = clt_r(v917, splat(v176 as u32));
															v924 = and_r(v916, v923);
															v925 = any(&v924);
															if v925 {
																'b132: {
																	v928 = ia5fef9aaf6350f59(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v924, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v917, v172, v174);
																	v929 = ceq_r(v928, splat(4294967295u32 as u32));
																	v930 = v929;
																	v931 = bic_r(v924, v930);
																	v932 = any(&v931);
																	if v932 {
																		v935 = i5431b413c9cfecc1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v931, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v917, v172);
																		v937 = bsl_r(v931, cne_r(v935, splat(v839 as u32)), v929);
																		v940 = v937;
																		break 'b132;
																	} else {
																		v940 = v929;
																		break 'b132;
																	}
																}
																'b148: {
																	v941 = v940;
																	v942 = bic_r(v924, v941);
																	v943 = any(&v942);
																	if v943 {
																		v945 = (words1(v928)[first(&v942) & 15] as u32);
																		v946 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v942, v171, v945);
																		v948 = bsl_r(v942, splat(if ((v946 == 0u32)) { u32::MAX } else { 0 }), v940);
																		v951 = v948;
																		break 'b148;
																	} else {
																		v951 = v940;
																		break 'b148;
																	}
																}
																'b168: {
																	v952 = v951;
																	v953 = and_r(v924, v952);
																	v954 = bic_r(v924, v953);
																	v955 = bic_r(v954, v270);
																	v956 = any(&v955);
																	if v956 {
																		v961 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v928), splat(3u32 as u32))));
																		{ let i = words1(v961); stj_u32(v955, v918, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v966 = cne_r(v918, splat(268435455u32 as u32));
																		v967 = and_r(v955, v966);
																		v968 = any(&v967);
																		if v968 {
																			v976 = (words1(v928)[first(&v967) & 15] as u32);
																			v977 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v171, v976);
																			v979 = bsl_r(v967, add_r(v918, splat(v977 as u32)), v918);
																			v980 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v171, v976);
																			v983 = bsl_w(v967, add64(v919, splat64(((v980 as u64)) as u64)), v919);
																			(v971, v972) = (v979, v983);
																			break 'b168;
																		} else {
																			(v971, v972) = (v918, v919);
																			break 'b168;
																		}
																	} else {
																		(v971, v972) = (v918, v919);
																		break 'b168;
																	}
																}
																v973 = bic_r(v924, v270);
																v974 = any(&v973);
																if v974 {
																	v987 = bsl_r(v973, add_r(v917, splat(1u32 as u32)), v917);
																	(v916, v917, v918, v919) = (v973, v987, v971, v972);
																	continue 'l85;
																} else {
																	(v913, v914) = (v910, v972);
																	break 'b86;
																}
															} else {
																(v913, v914) = (v910, v919);
																break 'b86;
															}
														} else {
															(v913, v914) = (v910, v919);
															break 'b86;
														}
													}
												} else {
													(v913, v914) = (v840, v841);
													break 'b86;
												}
											}
											if v272 {
												v990 = v839.wrapping_add(1u32);
												if v272 {
													if ((v990 < 8u32)) {
														(v839, v840, v841) = (v990, v913, v914);
														continue 'l49;
													} else {
														v843 = v914;
														break 'b50;
													}
												} else {
													v843 = v914;
													break 'b50;
												}
											} else {
												v843 = v914;
												break 'b50;
											}
										}
									}
								} else {
									v843 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v272 {
								(v1000, v1001, v1002, v1003, v1004) = (v271, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l62: loop {
									'b81: {
										v1005 = any(&v1000);
										if v1005 {
											v1010 = clt_r(v1001, splat(v176 as u32));
											v1011 = and_r(v1000, v1010);
											v1012 = any(&v1011);
											if v1012 {
												'b101: {
													v1015 = (words1(v1001)[first(&v1011) & 15] as u32);
													v1016 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v156, v165, v168, v1015, v172, v174);
													v1017 = (v1016 == 4294967295u32);
													if v1017 {
														v1025 = splat(if v1017 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v1021 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1011, v156, v165, v168, v1015, v172);
														v1023 = bsl_r(v1011, ceq_r(v1021, R([vdupq_n_u32(0); 1])), splat(if v1017 { u32::MAX } else { 0 }));
														v1025 = v1023;
														break 'b101;
													}
												}
												'b126: {
													v1026 = v1025;
													v1027 = and_r(v1011, v1026);
													v1028 = bic_r(v1011, v1027);
													v1029 = bic_r(v1028, v270);
													v1030 = any(&v1029);
													if v1030 {
														v1033 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1034 = bsl_r(v1029, splat(v1033 as u32), v1002);
														v1039 = bsl_r(v1029, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1034, v1001), splat(3u32 as u32)))), v1003);
														v1041 = add64(splat64(v168 as u64), cat_w(v1039, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1039); stj_u32(v1029, orr_r(splat(1610612736u32 as u32), v1004), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1045 = bsl_r(v1029, add_r(v1004, splat(1u32 as u32)), v1004);
														(v1048, v1049, v1050) = (v1034, v1039, v1045);
														break 'b126;
													} else {
														(v1048, v1049, v1050) = (v1002, v1003, v1004);
														break 'b126;
													}
												}
												v1051 = bic_r(v1011, v270);
												v1052 = any(&v1051);
												if v1052 {
													v1055 = bsl_r(v1051, add_r(v1001, splat(1u32 as u32)), v1001);
													(v1000, v1001, v1002, v1003, v1004) = (v1051, v1055, v1048, v1049, v1050);
													continue 'l62;
												} else {
													v1007 = v1050;
													break 'b81;
												}
											} else {
												v1007 = v1004;
												break 'b81;
											}
										} else {
											v1007 = v1004;
											break 'b81;
										}
									}
									if v272 {
										'b116: {
											(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1007)[last(&v271)] as u32));
											if v272 {
												(v1062, v1063, v1064, v1065, v1066) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v843);
												'l115: loop {
													(v1072, v1073, v1074) = (v271, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1075 = any(&v1072);
															if v1075 {
																v1086 = clt_r(v1073, splat(v176 as u32));
																v1087 = and_r(v1072, v1086);
																v1088 = any(&v1087);
																if v1088 {
																	'b159: {
																		v1091 = (words1(v1073)[first(&v1087) & 15] as u32);
																		v1092 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1087, v156, v165, v168, v1091, v172, v174);
																		v1093 = (v1092 == v1062);
																		if v1093 {
																			v1096 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1087, v156, v165, v168, v1091, v172);
																			v1098 = bsl_r(v1087, ceq_r(v1096, R([vdupq_n_u32(0); 1])), splat(if v1093 { u32::MAX } else { 0 }));
																			v1101 = v1098;
																			break 'b159;
																		} else {
																			v1101 = splat(if v1093 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1102 = v1101;
																	v1103 = and_r(v1087, v1102);
																	v1105 = bsl_r(v1103, add_r(v1074, splat(1u32 as u32)), v1074);
																	v1106 = bic_r(v1087, v270);
																	v1107 = any(&v1106);
																	if v1107 {
																		v1110 = bsl_r(v1106, add_r(v1073, splat(1u32 as u32)), v1073);
																		(v1072, v1073, v1074) = (v1106, v1110, v1105);
																		continue 'l127;
																	} else {
																		v1077 = v1105;
																		break 'b144;
																	}
																} else {
																	v1077 = v1074;
																	break 'b144;
																}
															} else {
																v1077 = v1074;
																break 'b144;
															}
														}
														'b161: {
															v1079 = ceq_r(v1077, splat(0u32 as u32));
															v1080 = and_r(v271, v1079);
															v1081 = bic_r(v271, v1080);
															v1082 = bic_r(v1081, v270);
															v1083 = any(&v1082);
															if v1083 {
																v1117 = (((v101.wrapping_add((((5u32.wrapping_add(v1062) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, v87, v1117);
																v1119 = (words1(v1077)[first(&v1082) & 15] as u32);
																v1120 = i0d2deb9eacb86748(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, splat64(v1118 as u64), v1119);
																v1122 = ceq_r(v1120, splat(4294967295u32 as u32));
																v1123 = and_r(v1082, v1122);
																v1124 = bic_r(v1082, v1122);
																v1126 = bsl_r(v1124, v1120, bsl_r(v1123, splat(268435455u32 as u32), v1063));
																(v1134, v1135, v1136, v1137, v1138, v1139) = (v1082, splat(0u32 as u32), v1064, v1065, v1126, v1066);
																'l160: loop {
																	v1140 = any(&v1134);
																	if v1140 {
																		v1143 = clt_r(v1135, splat(v176 as u32));
																		v1144 = and_r(v1134, v1143);
																		v1145 = any(&v1144);
																		if v1145 {
																			'b201: {
																				v1148 = (words1(v1135)[first(&v1144) & 15] as u32);
																				v1149 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1144, v156, v165, v168, v1148, v172, v174);
																				v1150 = (v1149 != v1062);
																				if v1150 {
																					v1157 = splat(if v1150 { u32::MAX } else { 0 });
																					break 'b201;
																				} else {
																					v1154 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1144, v156, v165, v168, v1148, v172);
																					v1155 = bsl_r(v1144, v1154, splat(if v1150 { u32::MAX } else { 0 }));
																					v1157 = v1155;
																					break 'b201;
																				}
																			}
																			'b212: {
																				v1158 = v1157;
																				v1159 = and_r(v1144, v1158);
																				v1160 = bic_r(v1144, v1159);
																				v1161 = bic_r(v1160, v270);
																				v1162 = any(&v1161);
																				if v1162 {
																					v1165 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1166 = bsl_r(v1161, splat(v1165 as u32), v1136);
																					v1171 = bsl_r(v1161, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1166, v1135), splat(3u32 as u32)))), v1137);
																					v1173 = add64(splat64(v168 as u64), cat_w(v1171, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1171); stj_u32(v1161, orr_r(splat(1610612736u32 as u32), v1138), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1177 = cne_r(v1138, splat(268435455u32 as u32));
																					v1178 = and_r(v1161, v1177);
																					v1180 = bsl_r(v1178, add_r(v1138, splat(1u32 as u32)), v1138);
																					v1182 = bsl_w(v1178, add64(v1139, splat64(1u64 as u64)), v1139);
																					(v1185, v1186, v1187, v1188) = (v1166, v1171, v1180, v1182);
																					break 'b212;
																				} else {
																					(v1185, v1186, v1187, v1188) = (v1136, v1137, v1138, v1139);
																					break 'b212;
																				}
																			}
																			v1189 = bic_r(v1144, v270);
																			v1190 = any(&v1189);
																			if v1190 {
																				v1193 = bsl_r(v1189, add_r(v1135, splat(1u32 as u32)), v1135);
																				(v1134, v1135, v1136, v1137, v1138, v1139) = (v1189, v1193, v1185, v1186, v1187, v1188);
																				continue 'l160;
																			} else {
																				(v1129, v1130, v1131, v1132) = (v1126, v1185, v1186, v1188);
																				break 'b161;
																			}
																		} else {
																			(v1129, v1130, v1131, v1132) = (v1126, v1136, v1137, v1139);
																			break 'b161;
																		}
																	} else {
																		(v1129, v1130, v1131, v1132) = (v1126, v1136, v1137, v1139);
																		break 'b161;
																	}
																}
															} else {
																(v1129, v1130, v1131, v1132) = (v1063, v1064, v1065, v1066);
																break 'b161;
															}
														}
														if v272 {
															v1196 = v1062.wrapping_add(1u32);
															if v272 {
																if ((v1196 < 8u32)) {
																	(v1062, v1063, v1064, v1065, v1066) = (v1196, v1129, v1130, v1131, v1132);
																	continue 'l115;
																} else {
																	v1068 = v1132;
																	break 'b116;
																}
															} else {
																v1068 = v1132;
																break 'b116;
															}
														} else {
															v1068 = v1132;
															break 'b116;
														}
													}
												}
											} else {
												v1068 = v843;
												break 'b116;
											}
										}
										if v272 {
											v1204 = v251.wrapping_add(344u64);
											v1205 = (((v1204 as u64)) as *const u64).read_unaligned();
											(((v1204 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1205 as u64), v1068))[last(&v271)] as u64));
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

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia79a82e1e8d3901e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v14 = lda_u64(add64(a0, splat64(184u64 as u64)), v1);
	v16 = lda_u32(add64(a2, splat64(220u64 as u64)), v1);
	v19 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v16, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v21, v22) = (v1, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v21);
			if v23 {
				v31 = clt_r(v22, v19);
				v32 = and_r(v21, v31);
				v33 = any(&v32);
				if v33 {
					v37 = bsl_r(v32, mul_r(v22, splat(2u32 as u32)), v22);
					(v21, v22) = (v32, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = ia7a8020c10e27be2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v1, a1, v14, v22, a3);
		sta_u64(add64(a1, cat_w(v25, R([vdupq_n_u32(0); 1]))), v1, splat64(0u64 as u64));
		return ;
	}
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7a8020c10e27be2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v42: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = i0c8131fb16078fb0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v26 = lda_u64(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lo::<1, 2>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v33 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v2);
			v37 = lo::<1, 2>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = iab5130c6c7bdf47a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7d01a57e97c657c(cx: Cx) {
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
	ic582c8ecd0c05293(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia825f2669f06aa9e(cx: Cx) {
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
	i3c6be851e2b3cca6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia82b9ee4c29217b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v182: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v210: bool;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v253: u32;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v243: u32;
	let mut v247: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: u32;
	let mut v290: R<1>;
	v14 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v14, v110);
		v112 = bic_r(v14, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v128);
			v131 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v131);
			v134 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v134);
			v137 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v137);
			v140 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v140);
			v142 = v138.wrapping_add(324u64);
			v143 = (((v142 as u64)) as *const u32).read_unaligned();
			v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v93), splat(3u32 as u32))));
			v150 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v112, v147), 1);
			v152 = cne_r(v150, splat(1610612737u32 as u32));
			v153 = and_r(v112, v152);
			v154 = orr_r(v111, v153);
			v155 = bic_r(v112, v154);
			v156 = any(&v155);
			if v156 {
				'b17: {
					v159 = (((v82 as u64)) as *const u32).read_unaligned();
					v161 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = (((v142 as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v93), splat(0u32 as u32))));
					v169 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v155, v166), 1);
					v170 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v126 as u64), v169, splat(v159 as u32));
					v171 = i14ce35e99201513c(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v126 as u64), splat64(v135 as u64), splat64(v138 as u64), v93, v159);
					v172 = i287876e9a47ae9a0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, splat64(v126 as u64), splat64(v135 as u64), splat64(v138 as u64), v93, v159, v161);
					v173 = fla((cx.fp as u64).wrapping_add(22784), 48);
					v174 = v79.wrapping_add(56u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, v175);
					v178 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, v178);
					v180 = fla((cx.fp as u64).wrapping_add(24320), 48);
					i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v79, v176, v179, 5u32, v161, 2u32);
					v182 = (cx.fp as u64).wrapping_add(30208);
					cpy(at((cx.fp as u64).wrapping_add(24320), iota(0), 48), [(v182 as u64); 16], &v155, 48);
					cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(24320), &v155, 48);
					v186 = cne_r(v171, splat(4294967295u32 as u32));
					v187 = and_r(v155, v186);
					v188 = bic_r(v155, v186);
					v189 = any(&v187);
					if v189 {
						'b18: {
							v192 = ib7da446fe859332f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v187, splat64(v65 as u64), splat64(v126 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), v173, splat64(v138 as u64), splat64(v141 as u64), v93, v170, v172, v159, v161);
							v193 = i06d5eb985a27fbee(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v187, splat64(v65 as u64), splat64(v126 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), v173, splat64(v138 as u64), v93, v170, v171);
							v194 = mul_r(splat(4u32 as u32), v192);
							v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(1u32 as u32))));
							v200 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v187, v197), 1);
							v203 = add64(v193, sx64(v200));
							v205 = lt64s(v203, splat64((0i64 as i64) as u64));
							v206 = and_r(v187, v205);
							v207 = any(&v206);
							if v207 {
								v212 = (((v174 as u64)) as *const u32).read_unaligned();
								v213 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v206, v65, v212);
								{ let a = [(v213.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v206); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v216 = v90.wrapping_add(360u64);
								(((v216 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v219 = orr_r(v154, v206);
								v222 = v219;
								break 'b18;
							} else {
								v222 = v154;
								break 'b18;
							}
						}
						v223 = bic_r(v187, v222);
						v224 = any(&v223);
						if v224 {
							v228 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(2u32 as u32))));
							v230 = add64(splat64(v141 as u64), cat_w(v228, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v228); stj_u32(v223, (lo::<1, 2>(v193)), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v233 = eq64(v193, splat64((0i64 as i64) as u64));
							v234 = eq64(v203, splat64((0i64 as i64) as u64));
							v235 = and_r(v233, splat(1));
							v238 = ceq_r(v235, and_r(v234, splat(1)));
							v239 = and_r(v223, v238);
							v240 = any(&v239);
							if v240 {
								v243 = (((v142 as u64)) as *const u32).read_unaligned();
								v247 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v243 as u32), v93), splat(3u32 as u32))));
								{ let i = words1(v247); stj_u32(v239, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b17;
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
				v210 = any(&v188);
				if v210 {
					'b27: {
						v253 = (((v142 as u64)) as *const u32).read_unaligned();
						v257 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v253 as u32), v93), splat(2u32 as u32))));
						v260 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v257), 1);
						v262 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v260.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v263 = v262;
						v264 = and_r(v188, v263);
						v265 = any(&v264);
						if v265 {
							v268 = ie99c940142d1e730(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v264, splat64(v126 as u64), splat64(v135 as u64), splat64(v138 as u64), v93, v159);
							v270 = bsl_r(v264, cne_r(v268, splat(4294967295u32 as u32)), v262);
							v273 = v270;
							break 'b27;
						} else {
							v273 = v262;
							break 'b27;
						}
					}
					v274 = v273;
					v275 = and_r(v188, v274);
					v276 = any(&v275);
					if v276 {
						v279 = ib7da446fe859332f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v275, splat64(v65 as u64), splat64(v126 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), v173, splat64(v138 as u64), splat64(v141 as u64), v93, v170, and_r(v172, splat(2147483647u32 as u32)), v159, v161);
						v281 = cne_r(v279, splat(4294967295u32 as u32));
						v282 = and_r(v275, v281);
						v283 = any(&v282);
						if v283 {
							v286 = (((v142 as u64)) as *const u32).read_unaligned();
							v290 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v286 as u32), v93), splat(3u32 as u32))));
							{ let i = words1(v290); stj_u32(v282, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88cb292b5850eca(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: bool;
	let mut v19: u32;
	let mut v41: bool;
	let mut v42: bool;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: bool;
	let mut v49: bool;
	let mut v50: bool;
	let mut v33: u32;
	let mut v70: bool;
	let mut v71: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: bool;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v94: u32;
	let mut v96: bool;
	let mut v99: bool;
	let mut v100: bool;
	let mut v224: bool;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: bool;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: u32;
	let mut v229: bool;
	let mut v230: u32;
	let mut v210: u32;
	let mut v116: u32;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v247: u32;
	let mut v252: u32;
	let mut v256: u32;
	let mut v257: u32;
	let mut v264: u32;
	let mut v265: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v131: u32;
	let mut v132: u32;
	let mut v261: bool;
	let mut v266: u32;
	let mut v267: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v273: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v160: bool;
	let mut v161: bool;
	let mut v145: u32;
	let mut v146: u32;
	let mut v167: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v148: u32;
	let mut v201: u32;
	let mut v149: bool;
	let mut v193: u32;
	let mut v194: u32;
	let mut v197: bool;
	'b4: {
		v2 = k;
		v9 = 0u32;
		v15 = false;
		v17 = (0u32 < a1);
		if v17 {
			v19 = 0u32;
			'l3: loop {
				v24 = a0.wrapping_add(((1200u32.wrapping_add(16u32.wrapping_mul(v19)).wrapping_add(8u32) as u64)));
				v25 = (((v24 as u64)) as *const u32).read_unaligned();
				(((v24 as u64)) as *mut u32).write_unaligned(((v25 & ((!4u32)))));
				v29 = any(&v2);
				if v29 {
					v33 = v19.wrapping_add(1u32);
					if v29 {
						if ((v33 < a1)) {
							v19 = v33;
							continue 'l3;
						} else {
							(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
							break 'b4;
						}
					} else {
						(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
						break 'b4;
					}
				} else {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
					break 'b4;
				}
			}
		} else {
			(v41, v42, v43, v44, v45, v46, v47, v48) = (true, v15, v9, v9, v15, v9, v9, v9);
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v49 = if any(&v2) { false } else { v41 };
			v50 = any(&v2);
			if v50 {
				if v17 {
					(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (0u32, v42, v43, v44, v45, v46, v47, v48, v49);
					'l16: loop {
						'b24: {
							v63 = 1200u32.wrapping_add(16u32.wrapping_mul(v53));
							v67 = (((a0.wrapping_add(((v63.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v68 = (v67 == 0u32);
							if v68 {
								v94 = (((a0.wrapping_add(((v63.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v96 = if any(&v2) { ((v94 > 0u32)) } else { v68 };
								v99 = v96;
								break 'b24;
							} else {
								v99 = v68;
								break 'b24;
							}
						}
						'b32: {
							v100 = if any(&v2) { v99 } else { v54 };
							if ((!v100)) {
								(v83, v84, v85, v86, v87, v88, v89) = (v55, v56, v57, v58, v59, v60, v61);
								break 'b32;
							} else {
								v106 = a0.wrapping_add(((v63.wrapping_add(8u32) as u64)));
								v107 = (((v106 as u64)) as *const u32).read_unaligned();
								v108 = if any(&v2) { v107 } else { v55 };
								if ((((v108 & 4u32)) != 0u32)) {
									(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
									break 'b32;
								} else {
									if v50 {
										v116 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
										v121 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *const u32).read_unaligned();
										v125 = (((a0.wrapping_add(((v121.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v126 = if any(&v2) { v125 } else { v56 };
										if v50 {
											if v17 {
												(v129, v130, v131, v132) = (0u32, v57, v58, v59);
												'l55: loop {
													'b62: {
														v134 = 1200u32.wrapping_add(16u32.wrapping_mul(v129));
														v138 = (((a0.wrapping_add(((v134.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v138 == 0u32);
														if v139 {
															v155 = (((a0.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v157 = if any(&v2) { ((v155 > 0u32)) } else { v139 };
															v160 = v157;
															break 'b62;
														} else {
															v160 = v139;
															break 'b62;
														}
													}
													'b67: {
														v161 = if any(&v2) { v160 } else { v130 };
														if ((!v161)) {
															(v145, v146) = (v131, v132);
															break 'b67;
														} else {
															'b74: {
																v167 = (((a0.wrapping_add(((v134 as u64))) as u64)) as *const u32).read_unaligned();
																v172 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v167)) as u64))) as u64)) as *const u32).read_unaligned();
																v176 = (((a0.wrapping_add(((v172.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v177 = if any(&v2) { v176 } else { v131 };
																if ((v177 != a3)) {
																	v183 = (((a0.wrapping_add(((v134.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v184 = if any(&v2) { v183 } else { v132 };
																	if ((((v184 & 4u32)) == 0u32)) {
																		(v145, v146) = (v177, v184);
																		break 'b67;
																	} else {
																		v148 = v184;
																		break 'b74;
																	}
																} else {
																	v148 = v132;
																	break 'b74;
																}
															}
															v149 = i7c1f0b1b1f699471(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2, v129, v126);
															if ((!v149)) {
																(v145, v146) = (v177, v148);
																break 'b67;
															} else {
																if v50 {
																	v193 = (((v106 as u64)) as *const u32).read_unaligned();
																	v194 = if any(&v2) { v193 } else { v60 };
																	(((v106 as u64)) as *mut u32).write_unaligned(((v194 | 4u32)));
																	v197 = if any(&v2) { true } else { v61 };
																	(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v177, v148, v194, v197);
																	break 'b32;
																} else {
																	(v145, v146) = (v177, v148);
																	break 'b67;
																}
															}
														}
													}
													if v50 {
														v201 = if any(&v2) { v129.wrapping_add(1u32) } else { v129 };
														if v50 {
															if ((v201 < a1)) {
																(v129, v130, v131, v132) = (v201, v161, v145, v146);
																continue 'l55;
															} else {
																(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
																break 'b32;
															}
														} else {
															(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
															break 'b32;
														}
													} else {
														(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v161, v145, v146, v60, v61);
														break 'b32;
													}
												}
											} else {
												(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
												break 'b32;
											}
										} else {
											(v83, v84, v85, v86, v87, v88, v89) = (v108, v126, v57, v58, v59, v60, v61);
											break 'b32;
										}
									} else {
										(v83, v84, v85, v86, v87, v88, v89) = (v108, v56, v57, v58, v59, v60, v61);
										break 'b32;
									}
								}
							}
						}
						if v50 {
							v210 = if any(&v2) { v53.wrapping_add(1u32) } else { v53 };
							if v50 {
								if ((v210 < a1)) {
									(v53, v54, v55, v56, v57, v58, v59, v60, v61) = (v210, v100, v83, v84, v85, v86, v87, v88, v89);
									continue 'l16;
								} else {
									(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
									break 'b13;
								}
							} else {
								(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
								break 'b13;
							}
						} else {
							(v70, v71, v72, v73, v74, v75, v76, v77) = (v89, v100, v83, v84, v85, v86, v87, v88);
							break 'b13;
						}
					}
				} else {
					(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
					break 'b13;
				}
			} else {
				(v70, v71, v72, v73, v74, v75, v76, v77) = (v49, v42, v43, v44, v45, v46, v47, v48);
				break 'b13;
			}
		}
		'b23: {
			if v50 {
				if v70 {
					(v41, v42, v43, v44, v45, v46, v47, v48) = (v70, v71, v72, v73, v74, v75, v76, v77);
					continue 'l4;
				} else {
					break 'b23;
				}
			} else {
				break 'b23;
			}
		}
		'b31: {
			if v50 {
				if v50 {
					if v17 {
						(v226, v227, v228, v229, v230) = (0u32, v9, v9, false, v9);
						'l41: loop {
							'b54: {
								v232 = 1200u32.wrapping_add(16u32.wrapping_mul(v226));
								v235 = a0.wrapping_add(((v232.wrapping_add(8u32) as u64)));
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								v237 = if any(&v2) { v236 } else { v227 };
								if ((((v237 & 4u32)) != 0u32)) {
									v247 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u32).read_unaligned();
									v252 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v247)) as u64))) as u64)) as *const u32).read_unaligned();
									v256 = (((a0.wrapping_add(((v252.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v257 = if any(&v2) { v256 } else { v228 };
									if ((v257 == a4)) {
										v261 = if any(&v2) { true } else { v229 };
										(v264, v265) = (v257, v261);
										break 'b54;
									} else {
										(v264, v265) = (v257, v229);
										break 'b54;
									}
								} else {
									(v264, v265) = (v228, v229);
									break 'b54;
								}
							}
							v266 = (((v235 as u64)) as *const u32).read_unaligned();
							v267 = if any(&v2) { v266 } else { v230 };
							(((v235 as u64)) as *mut u32).write_unaligned(((v267 & ((!4u32)))));
							if v50 {
								v273 = if any(&v2) { v226.wrapping_add(1u32) } else { v226 };
								if v50 {
									if ((v273 < a1)) {
										(v226, v227, v228, v229, v230) = (v273, v237, v264, v265, v267);
										continue 'l41;
									} else {
										v224 = v265;
										break 'b31;
									}
								} else {
									v224 = v265;
									break 'b31;
								}
							} else {
								v224 = v265;
								break 'b31;
							}
						}
					} else {
						v224 = false;
						break 'b31;
					}
				} else {
					v224 = false;
					break 'b31;
				}
			} else {
				v224 = v15;
				break 'b31;
			}
		}
		return v224;
	}
}

/// `sk_label_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8cbc6043b56e471(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: u64;
	let mut v69: u64;
	v4 = k;
	v15 = ge64s(a1, splat64((0i64 as i64) as u64));
	v20 = ceq_r(and_r(v15, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
	v21 = and_r(v4, v20);
	v22 = bic_r(v4, v21);
	v23 = any(&v22);
	if v23 {
		v25 = if0c6b6f72458a80c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v22, a0, a1);
		v26 = a0.wrapping_add(18768u64);
		v29 = add64(splat64(v26 as u64), mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
		v30 = add64(v29, splat64(8u64 as u64));
		v31 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v22, v25), 16);
		v32 = v31;
		v34 = lt64(splat64(a2 as u64), v32);
		v35 = bic_r(v22, v34);
		v37 = bsl_w(v22, bsl_w(v35, v32, splat64(a2 as u64)), splat64(a2 as u64));
		v39 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v22, v25), 16);
		v40 = ne64(v39, a1);
		v43 = orr_r(v40, eq64(v37, splat64(0u64 as u64)));
		v44 = and_r(v22, v43);
		v45 = orr_r(v21, v44);
		v46 = bic_r(v22, v45);
		v47 = any(&v46);
		if v47 {
			v50 = a0.wrapping_add(64u64);
			v52 = mul64(mul64(splat64(2u64 as u64), v32), v37);
			v54 = sub64(v52, mul64(v37, v37));
			v55 = (((v50 as u64)) as *const u64).read_unaligned();
			(((v50 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v55 as u64), v54))[last(&v46)] as u64));
			v58 = v37;
			v59 = ld_u64((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v25), 16);
			{ let i = words1(v25); stj_u64(v46, sub64(v59, v58), |j| ((0u64.wrapping_add((v26 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v63 = eq64(v32, v37);
			v64 = and_r(v46, v63);
			v65 = any(&v64);
			if v65 {
				v68 = a0.wrapping_add(72u64);
				v69 = (((v68 as u64)) as *const u64).read_unaligned();
				(((v68 as u64)) as *mut u64).write_unaligned(v69.wrapping_add(1u64));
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

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8cfdcc753b63817(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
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
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, v57);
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
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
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
			v120 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v121 = fla((cx.fp as u64).wrapping_add(27648), 208);
			i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v65, v68, true);
			v123 = fla((cx.fp as u64).wrapping_add(65536), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(65536), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v126 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v127 = v65.wrapping_add(4u64);
			v128 = (((v127 as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v128);
			v130 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v132 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v129, v131);
			v134 = fla((cx.fp as u64).wrapping_add(49152), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(49152), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v137 = (((v127 as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v137);
			v139 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v141 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v51, v141);
			v143 = fla((cx.fp as u64).wrapping_add(46080), 64);
			cpyb((cx.fp as u64).wrapping_add(46080), (cx.fp as u64).wrapping_add(34304), &v6, 64);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 64);
			v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v6);
			v148 = fla((cx.fp as u64).wrapping_add(41984), 104);
			idf42c7c789694004(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, splat64(v142 as u64), v120, v147);
			v150 = fla((cx.fp as u64).wrapping_add(71680), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(71680), &v6, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v6, 104);
			ie8ce0b8ea9fd033c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v120, v126, v139, v77, a30, a31, a28);
			return ;
		}
	}
}

