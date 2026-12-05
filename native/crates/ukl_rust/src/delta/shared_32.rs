//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i8383fe9f76334299(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v217: R<2>;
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
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v269: R<2>;
	let mut v279: bool;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v293: R<2>;
	let mut v295: u32;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v836: u32;
	let mut v837: R<2>;
	let mut v838: R<4>;
	let mut v840: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v317: R<2>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v349: bool;
	let mut v847: bool;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v1001: R<2>;
	let mut v338: R<2>;
	let mut v357: u32;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v351: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v849: R<2>;
	let mut v1002: bool;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: bool;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v1004: R<2>;
	let mut v385: u32;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v898: u32;
	let mut v899: u64;
	let mut v900: u32;
	let mut v901: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: R<4>;
	let mut v910: R<2>;
	let mut v911: R<4>;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1014: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v426: bool;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v878: bool;
	let mut v917: bool;
	let mut v1022: R<2>;
	let mut v1018: R<2>;
	let mut v1020: R<2>;
	let mut v403: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v880: u32;
	let mut v881: u32;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v987: u32;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1027: bool;
	let mut v1059: u32;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<4>;
	let mut v1065: R<4>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: u32;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v1030: u32;
	let mut v1031: R<2>;
	let mut v1036: R<2>;
	let mut v1038: R<4>;
	let mut v1042: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1069: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v419: R<2>;
	let mut v456: bool;
	let mut v891: R<2>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	let mut v937: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v1072: bool;
	let mut v1201: u64;
	let mut v1202: u64;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: bool;
	let mut v1052: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: bool;
	let mut v1074: R<2>;
	let mut v469: u32;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: u32;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v460: bool;
	let mut v942: u32;
	let mut v943: u32;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v1088: u32;
	let mut v1089: u32;
	let mut v1090: bool;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: R<2>;
	let mut v1079: R<2>;
	let mut v1080: bool;
	let mut v496: bool;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v953: bool;
	let mut v1093: R<2>;
	let mut v1095: R<2>;
	let mut v1098: R<2>;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1116: u32;
	let mut v1117: R<2>;
	let mut v1119: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1123: R<2>;
	let mut v1131: R<2>;
	let mut v1132: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1135: R<2>;
	let mut v1136: R<4>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v590: R<2>;
	let mut v591: u64;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v958: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v968: R<2>;
	let mut v969: R<4>;
	let mut v1099: R<2>;
	let mut v1100: R<2>;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1104: bool;
	let mut v1137: bool;
	let mut v511: u32;
	let mut v512: u32;
	let mut v513: u32;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v973: u32;
	let mut v974: u32;
	let mut v976: R<2>;
	let mut v977: u32;
	let mut v980: R<4>;
	let mut v970: R<2>;
	let mut v971: bool;
	let mut v1107: R<2>;
	let mut v1140: R<2>;
	let mut v1141: R<2>;
	let mut v1142: bool;
	let mut v1193: u32;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v518: bool;
	let mut v580: R<2>;
	let mut v602: u64;
	let mut v603: bool;
	let mut v984: R<2>;
	let mut v1145: u32;
	let mut v1146: u32;
	let mut v1147: bool;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v607: R<2>;
	let mut v1154: R<2>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v576: R<2>;
	let mut v536: u32;
	let mut v537: u64;
	let mut v539: u32;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: u32;
	let mut v548: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1157: R<2>;
	let mut v1158: R<2>;
	let mut v1159: bool;
	let mut v553: bool;
	let mut v616: bool;
	let mut v1162: u32;
	let mut v1163: R<2>;
	let mut v1168: R<2>;
	let mut v1170: R<4>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1177: R<2>;
	let mut v1179: R<4>;
	let mut v1182: R<2>;
	let mut v1183: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<4>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: bool;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v1186: R<2>;
	let mut v1187: bool;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v561: R<2>;
	let mut v631: R<2>;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v1190: R<2>;
	let mut v640: R<2>;
	let mut v652: bool;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v662: u32;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v670: u32;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v680: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v706: u32;
	let mut v707: u32;
	let mut v708: u32;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v713: bool;
	let mut v827: R<2>;
	let mut v723: R<2>;
	let mut v724: bool;
	let mut v823: R<2>;
	let mut v726: u32;
	let mut v727: u32;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v731: R<2>;
	let mut v736: u32;
	let mut v737: u64;
	let mut v739: u32;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v746: u32;
	let mut v748: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: bool;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v760: R<2>;
	let mut v762: R<4>;
	let mut v765: R<2>;
	let mut v769: R<2>;
	let mut v773: R<2>;
	let mut v775: R<4>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v810: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v799: R<2>;
	let mut v801: R<2>;
	let mut v819: R<2>;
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
										v217 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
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
						'b35: {
							v263 = splat(if v262 { u32::MAX } else { 0 });
							v264 = and_r(v247, v263);
							v265 = any(&v264);
							if v265 {
								(v273, v274, v275, v276, v277, v278) = (v264, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v279 = any(&v273);
										if v279 {
											v287 = clt_r(v274, splat(8u32 as u32));
											v288 = and_r(v273, v287);
											v289 = any(&v288);
											if v289 {
												'b51: {
													v293 = add_r(splat(v174.wrapping_mul(8u32) as u32), v274);
													v295 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v298 = add_r(add_r(splat(v295 as u32), mul_r(splat(128u32 as u32), v293)), splat(8u32 as u32));
													v301 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v288, v298), 1);
													v303 = bsl_r(v288, cne_r(v301, splat(0u32 as u32)), v275);
													v305 = ceq_r(v303, R([vdupq_n_u32(0); 2]));
													v306 = and_r(v288, v305);
													v307 = bic_r(v288, v306);
													v308 = bic_r(v307, v246);
													v309 = any(&v308);
													if v309 {
														v312 = bsl_r(v308, splat(if true { u32::MAX } else { 0 }), v276);
														v313 = add_r(splat(5u32 as u32), v274);
														v317 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v308, v313), 4);
														v318 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v308, v87, v317);
														v320 = lda_u32(add64(v318, splat64(328u64 as u64)), v308);
														v322 = bsl_r(v308, ceq_r(v320, splat(810440018u32 as u32)), v277);
														v323 = v322;
														v324 = and_r(v308, v323);
														v326 = lda_u32(add64(v318, splat64(332u64 as u64)), v324);
														v328 = bsl_r(v324, add_r(v278, v326), v278);
														(v331, v332, v333) = (v312, v322, v328);
														break 'b51;
													} else {
														(v331, v332, v333) = (v276, v277, v278);
														break 'b51;
													}
												}
												v334 = bic_r(v288, v246);
												v335 = any(&v334);
												if v335 {
													v338 = bsl_r(v334, add_r(v274, splat(1u32 as u32)), v274);
													(v273, v274, v275, v276, v277, v278) = (v334, v338, v303, v331, v332, v333);
													continue 'l34;
												} else {
													(v281, v282) = (v333, v331);
													break 'b42;
												}
											} else {
												(v281, v282) = (v278, v276);
												break 'b42;
											}
										} else {
											(v281, v282) = (v278, v276);
											break 'b42;
										}
									}
									v283 = bic_r(v264, v246);
									v284 = any(&v283);
									if v284 {
										(v343, v344, v345, v346, v347, v348) = (v283, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v281);
										'l52: loop {
											'b65: {
												v349 = any(&v343);
												if v349 {
													v357 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v358 = bsl_r(v343, splat(v357 as u32), v345);
													v360 = clt_r(v344, v358);
													v361 = and_r(v343, v360);
													v362 = any(&v361);
													if v362 {
														'b82: {
															v365 = mul_r(splat(8u32 as u32), v344);
															v368 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v365, splat(4u32 as u32))));
															v371 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v361, v368), 1);
															v372 = bsl_r(v361, v371, v346);
															v373 = cne_r(v372, splat(4294967295u32 as u32));
															v374 = v373;
															v375 = and_r(v361, v374);
															v378 = and_r(v373, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v372.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v379 = v378;
															v380 = and_r(v361, v379);
															v381 = any(&v380);
															if v381 {
																v385 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v388 = add_r(add_r(splat(v385 as u32), mul_r(splat(128u32 as u32), v372)), splat(8u32 as u32));
																v391 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v380, v388), 1);
																v393 = bsl_r(v380, cne_r(v391, splat(0u32 as u32)), v378);
																v396 = v393;
																break 'b82;
															} else {
																v396 = v378;
																break 'b82;
															}
														}
														'b104: {
															v397 = v396;
															v398 = and_r(v361, v397);
															v399 = any(&v398);
															if v399 {
																v403 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v365, splat(2u32 as u32))));
																v406 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v398, v403), 1);
																v407 = bsl_r(v398, v406, v347);
																v408 = id0f0da11be57cc13(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v398, v87, v407);
																v410 = bsl_r(v398, add_r(v348, v408), v348);
																(v413, v414) = (v407, v410);
																break 'b104;
															} else {
																(v413, v414) = (v347, v348);
																break 'b104;
															}
														}
														v415 = bic_r(v361, v246);
														v416 = any(&v415);
														if v416 {
															v419 = bsl_r(v415, add_r(v344, splat(1u32 as u32)), v344);
															(v343, v344, v345, v346, v347, v348) = (v415, v419, v358, v372, v413, v414);
															continue 'l52;
														} else {
															v351 = v414;
															break 'b65;
														}
													} else {
														v351 = v348;
														break 'b65;
													}
												} else {
													v351 = v348;
													break 'b65;
												}
											}
											v352 = v282;
											v353 = and_r(v283, v352);
											v354 = any(&v353);
											if v354 {
												(v424, v425) = (v353, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v426 = any(&v424);
														if v426 {
															v438 = clt_r(v425, mul_r(splat(2u32 as u32), v351));
															v439 = and_r(v424, v438);
															v440 = any(&v439);
															if v440 {
																v444 = bsl_r(v439, mul_r(v425, splat(2u32 as u32)), v425);
																v445 = bic_r(v439, v246);
																(v424, v425) = (v445, v444);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v428 = bic_r(v353, v246);
													v430 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v425));
													v432 = add_r(add_r(v430, splat(4u32 as u32)), splat(160u32 as u32));
													v434 = (((base_on(&v428, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v448, v449, v450, v451, v452, v453, v454, v455) = (v428, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v432);
													'l119: loop {
														'b139: {
															v456 = any(&v448);
															if v456 {
																v463 = clt_r(v449, splat(v434 as u32));
																v464 = and_r(v448, v463);
																v465 = any(&v464);
																if v465 {
																	v469 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v471 = add_r(splat(v469 as u32), mul_r(splat(4u32 as u32), v449));
																	v474 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v464, v471), 1);
																	v475 = bsl_r(v464, v474, v450);
																	v477 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v479 = add_r(splat(v477 as u32), mul_r(splat(4u32 as u32), v475));
																	v482 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v464, v479), 1);
																	v483 = bsl_r(v464, v482, v451);
																	v484 = add_r(v483, splat(24u32 as u32));
																	v487 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v464, v484), 1);
																	(v490, v491, v492, v493, v494, v495) = (v464, splat(1u32 as u32), v452, v453, v454, v455);
																	'l145: loop {
																		'b164: {
																			v496 = any(&v490);
																			if v496 {
																				v506 = clt_r(v491, v487);
																				v507 = and_r(v490, v506);
																				v508 = any(&v507);
																				if v508 {
																					'b187: {
																						v511 = (words2(v449)[first(&v507) & 7] as u32);
																						v512 = (words2(v491)[first(&v507) & 7] as u32);
																						v513 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v156, v165, v174, v511, v512);
																						if ((v513 == 0u32)) {
																							(v523, v524, v525, v526) = (v492, v493, v494, v495);
																							break 'b187;
																						} else {
																							v518 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v156, v165, v174, v511, v512, v513);
																							if ((!v518)) {
																								(v523, v524, v525, v526) = (v492, v493, v494, v495);
																								break 'b187;
																							} else {
																								if v508 {
																									v536 = (((v101.wrapping_add((((5u32.wrapping_add(((v513.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v537 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v87, v536);
																									v539 = (((v537.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v541 = bsl_r(v507, splat(if ((v539 == 810440018u32)) { u32::MAX } else { 0 }), v492);
																									v542 = v541;
																									v543 = and_r(v507, v542);
																									v544 = bic_r(v507, v542);
																									v546 = (((base_on(&v543, (v537.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v548 = bsl_r(v544, splat(0u32 as u32), bsl_r(v543, splat(v546 as u32), v493));
																									(v551, v552) = (v507, splat(16u32 as u32));
																									'l203: loop {
																										'b214: {
																											v553 = any(&v551);
																											if v553 {
																												v565 = clt_r(v552, mul_r(splat(2u32 as u32), v548));
																												v566 = and_r(v551, v565);
																												v567 = any(&v566);
																												if v567 {
																													v571 = bsl_r(v566, mul_r(v552, splat(2u32 as u32)), v552);
																													v572 = bic_r(v566, v246);
																													(v551, v552) = (v572, v571);
																													continue 'l203;
																												} else {
																													break 'b214;
																												}
																											} else {
																												break 'b214;
																											}
																										}
																										v555 = bic_r(v507, v246);
																										v557 = bsl_r(v555, add_r(v494, splat(1u32 as u32)), v494);
																										v561 = bsl_r(v555, add_r(v495, mul_r(splat(4u32 as u32), add_r(v552, v548))), v495);
																										(v523, v524, v525, v526) = (v541, v548, v557, v561);
																										break 'b187;
																									}
																								} else {
																									(v523, v524, v525, v526) = (v492, v493, v494, v495);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v527 = bic_r(v507, v246);
																					v528 = any(&v527);
																					if v528 {
																						v576 = bsl_r(v527, add_r(v491, splat(1u32 as u32)), v491);
																						(v490, v491, v492, v493, v494, v495) = (v527, v576, v523, v524, v525, v526);
																						continue 'l145;
																					} else {
																						(v498, v499, v500, v501) = (v523, v524, v525, v526);
																						break 'b164;
																					}
																				} else {
																					(v498, v499, v500, v501) = (v492, v493, v494, v495);
																					break 'b164;
																				}
																			} else {
																				(v498, v499, v500, v501) = (v492, v493, v494, v495);
																				break 'b164;
																			}
																		}
																		v502 = bic_r(v464, v246);
																		v503 = any(&v502);
																		if v503 {
																			v580 = bsl_r(v502, add_r(v449, splat(1u32 as u32)), v449);
																			(v448, v449, v450, v451, v452, v453, v454, v455) = (v502, v580, v475, v483, v498, v499, v500, v501);
																			continue 'l119;
																		} else {
																			(v458, v459) = (v500, v501);
																			break 'b139;
																		}
																	}
																} else {
																	(v458, v459) = (v454, v455);
																	break 'b139;
																}
															} else {
																(v458, v459) = (v454, v455);
																break 'b139;
															}
														}
														v460 = any(&v428);
														if v460 {
															'b165: {
																v584 = cgt_r(v458, splat(8u32 as u32));
																v585 = and_r(v428, v584);
																v586 = any(&v585);
																if v586 {
																	{ let a = [(v251.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v585); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v591 = v112.wrapping_add(360u64);
																	(((v591 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v594 = orr_r(v246, v585);
																	v597 = v594;
																	break 'b165;
																} else {
																	v597 = v246;
																	break 'b165;
																}
															}
															v598 = bic_r(v428, v597);
															v599 = any(&v598);
															if v599 {
																v602 = (l64(cat_w(v459, R([vdupq_n_u32(0); 2])))[first(&v598) & 7] as u64);
																v603 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v598, v112, 15u32, v602);
																if ((!v603)) {
																	v607 = orr_r(v597, v598);
																	v269 = v607;
																	break 'b35;
																} else {
																	if v599 {
																		v610 = (((v181 as u64)) as *const u32).read_unaligned();
																		v611 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v598, v87, v610);
																		(v614, v615) = (v598, splat(0u32 as u32));
																		'l204: loop {
																			'b217: {
																				v616 = any(&v614);
																				if v616 {
																					v625 = clt_r(v615, v425);
																					v626 = and_r(v614, v625);
																					v627 = any(&v626);
																					if v627 {
																						v631 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v615));
																						{ let i = words2(v631); stj_u32(v626, splat(0u32 as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v635 = bic_r(v626, v597);
																						v636 = any(&v635);
																						if v636 {
																							v640 = bsl_r(v635, add_r(v615, splat(1u32 as u32)), v615);
																							(v614, v615) = (v635, v640);
																							continue 'l204;
																						} else {
																							break 'b217;
																						}
																					} else {
																						break 'b217;
																					}
																				} else {
																					break 'b217;
																				}
																			}
																			(((v611.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v425)[last(&v598)] as u32));
																			{ let i = words2(v430); stj_u32(v598, v458, |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v643, v644, v645, v646, v647, v648, v649, v650, v651) = (v598, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v432);
																			'l222: loop {
																				'b227: {
																					v652 = any(&v643);
																					if v652 {
																						v656 = clt_r(v644, splat(v434 as u32));
																						v657 = and_r(v643, v656);
																						v658 = any(&v657);
																						if v658 {
																							v662 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																							v664 = add_r(splat(v662 as u32), mul_r(splat(4u32 as u32), v644));
																							v667 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v657, v664), 1);
																							v668 = bsl_r(v657, v667, v645);
																							v670 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v672 = add_r(splat(v670 as u32), mul_r(splat(4u32 as u32), v668));
																							v675 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v657, v672), 1);
																							v676 = bsl_r(v657, v675, v646);
																							v677 = add_r(v676, splat(24u32 as u32));
																							v680 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v657, v677), 1);
																							(v683, v684, v685, v686, v687, v688, v689) = (v657, splat(1u32 as u32), v647, v648, v649, v650, v651);
																							'l228: loop {
																								'b235: {
																									v690 = any(&v683);
																									if v690 {
																										v701 = clt_r(v684, v680);
																										v702 = and_r(v683, v701);
																										v703 = any(&v702);
																										if v703 {
																											'b240: {
																												v706 = (words2(v644)[first(&v702) & 7] as u32);
																												v707 = (words2(v684)[first(&v702) & 7] as u32);
																												v708 = ia765f8cc2826a82b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v702, v156, v165, v174, v706, v707);
																												if ((v708 == 0u32)) {
																													(v718, v719, v720, v721, v722) = (v685, v686, v687, v688, v689);
																													break 'b240;
																												} else {
																													v713 = i7e694d076d2cea0a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v702, v156, v165, v174, v706, v707, v708);
																													if ((!v713)) {
																														(v718, v719, v720, v721, v722) = (v685, v686, v687, v688, v689);
																														break 'b240;
																													} else {
																														if v703 {
																															v726 = v708.wrapping_sub(1u32);
																															v727 = (v726 & 255u32);
																															v728 = bsl_r(v702, v430, v685);
																															v729 = add_r(v728, splat(4u32 as u32));
																															v731 = add_r(v729, mul_r(splat(20u32 as u32), v686));
																															v736 = (((v101.wrapping_add((((5u32.wrapping_add(v727) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v737 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v702, v87, v736);
																															v739 = (((v737.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															v741 = bsl_r(v702, splat(if ((v739 == 810440018u32)) { u32::MAX } else { 0 }), v687);
																															v742 = v741;
																															v743 = and_r(v702, v742);
																															v744 = bic_r(v702, v742);
																															v746 = (((base_on(&v743, (v737.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																															v748 = bsl_r(v744, splat(0u32 as u32), bsl_r(v743, splat(v746 as u32), v688));
																															(v751, v752) = (v702, splat(16u32 as u32));
																															'l247: loop {
																																'b252: {
																																	v753 = any(&v751);
																																	if v753 {
																																		v782 = clt_r(v752, mul_r(splat(2u32 as u32), v748));
																																		v783 = and_r(v751, v782);
																																		v784 = any(&v783);
																																		if v784 {
																																			v788 = bsl_r(v783, mul_r(v752, splat(2u32 as u32)), v752);
																																			v789 = bic_r(v783, v597);
																																			(v751, v752) = (v789, v788);
																																			continue 'l247;
																																		} else {
																																			break 'b252;
																																		}
																																	} else {
																																		break 'b252;
																																	}
																																}
																																v755 = bic_r(v702, v597);
																																v756 = add_r(v731, splat(0u32 as u32));
																																{ let i = words2(v756); stj_u32(v755, splat(v727 as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v760 = add_r(v731, splat(4u32 as u32));
																																v762 = add64(splat64(v611 as u64), cat_w(v760, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v760); stj_u32(v755, splat(v726.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v765 = add_r(v731, splat(8u32 as u32));
																																{ let i = words2(v765); stj_u32(v755, v752, |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v769 = add_r(v731, splat(12u32 as u32));
																																{ let i = words2(v769); stj_u32(v755, v689, |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v773 = add_r(v731, splat(16u32 as u32));
																																v775 = add64(splat64(v611 as u64), cat_w(v773, R([vdupq_n_u32(0); 2])));
																																{ let i = words2(v773); stj_u32(v755, add_r(v689, mul_r(splat(4u32 as u32), v752)), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v792, v793) = (v755, splat(0u32 as u32));
																																'l253: loop {
																																	'b258: {
																																		v794 = any(&v792);
																																		if v794 {
																																			v804 = clt_r(v793, v752);
																																			v805 = and_r(v792, v804);
																																			v806 = any(&v805);
																																			if v806 {
																																				v810 = add_r(v689, mul_r(splat(4u32 as u32), v793));
																																				{ let i = words2(v810); stj_u32(v805, splat(0u32 as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v814 = bic_r(v805, v597);
																																				v815 = any(&v814);
																																				if v815 {
																																					v819 = bsl_r(v814, add_r(v793, splat(1u32 as u32)), v793);
																																					(v792, v793) = (v814, v819);
																																					continue 'l253;
																																				} else {
																																					break 'b258;
																																				}
																																			} else {
																																				break 'b258;
																																			}
																																		} else {
																																			break 'b258;
																																		}
																																	}
																																	v799 = bsl_r(v755, add_r(v689, mul_r(splat(4u32 as u32), add_r(v752, v748))), v689);
																																	v801 = bsl_r(v755, add_r(v686, splat(1u32 as u32)), v686);
																																	(v718, v719, v720, v721, v722) = (v728, v801, v741, v748, v799);
																																	break 'b240;
																																}
																															}
																														} else {
																															(v718, v719, v720, v721, v722) = (v685, v686, v687, v688, v689);
																															break 'b240;
																														}
																													}
																												}
																											}
																											v723 = bic_r(v702, v597);
																											v724 = any(&v723);
																											if v724 {
																												v823 = bsl_r(v723, add_r(v684, splat(1u32 as u32)), v684);
																												(v683, v684, v685, v686, v687, v688, v689) = (v723, v823, v718, v719, v720, v721, v722);
																												continue 'l228;
																											} else {
																												(v692, v693, v694, v695, v696) = (v718, v719, v720, v721, v722);
																												break 'b235;
																											}
																										} else {
																											(v692, v693, v694, v695, v696) = (v685, v686, v687, v688, v689);
																											break 'b235;
																										}
																									} else {
																										(v692, v693, v694, v695, v696) = (v685, v686, v687, v688, v689);
																										break 'b235;
																									}
																								}
																								v697 = bic_r(v657, v597);
																								v698 = any(&v697);
																								if v698 {
																									v827 = bsl_r(v697, add_r(v644, splat(1u32 as u32)), v644);
																									(v643, v644, v645, v646, v647, v648, v649, v650, v651) = (v697, v827, v668, v676, v692, v693, v694, v695, v696);
																									continue 'l222;
																								} else {
																									break 'b227;
																								}
																							}
																						} else {
																							break 'b227;
																						}
																					} else {
																						break 'b227;
																					}
																				}
																				if v599 {
																					(((v251.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v425)[last(&v598)] as u32));
																					v269 = v597;
																					break 'b35;
																				} else {
																					v269 = v597;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v269 = v597;
																		break 'b35;
																	}
																}
															} else {
																v269 = v597;
																break 'b35;
															}
														} else {
															v269 = v246;
															break 'b35;
														}
													}
												}
											} else {
												v269 = v246;
												break 'b35;
											}
										}
									} else {
										v269 = v246;
										break 'b35;
									}
								}
							} else {
								v269 = v246;
								break 'b35;
							}
						}
						v270 = bic_r(v247, v269);
						v271 = any(&v270);
						if v271 {
							'b50: {
								if v271 {
									(v836, v837, v838) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l49: loop {
										(v844, v845, v846) = (v270, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v847 = any(&v844);
												if v847 {
													v858 = clt_r(v845, splat(v176 as u32));
													v859 = and_r(v844, v858);
													v860 = any(&v859);
													if v860 {
														'b84: {
															v863 = i3a11207e819c8618(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, v87, v156, v159, v162, v165, v177, v168, v171, v845, v172, v174);
															v864 = cne_r(v863, splat(4294967295u32 as u32));
															v865 = v864;
															v866 = and_r(v859, v865);
															v867 = any(&v866);
															if v867 {
																v870 = if5947bdbb58436e0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, v156, v165, v168, v845, v172);
																v872 = bsl_r(v866, ceq_r(v870, splat(v836 as u32)), v864);
																v875 = v872;
																break 'b84;
															} else {
																v875 = v864;
																break 'b84;
															}
														}
														'b108: {
															v876 = v875;
															v877 = and_r(v859, v876);
															v878 = any(&v877);
															if v878 {
																v880 = (words2(v863)[first(&v877) & 7] as u32);
																v881 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v877, v171, v880);
																v883 = bsl_r(v877, add_r(v846, splat(v881 as u32)), v846);
																v886 = v883;
																break 'b108;
															} else {
																v886 = v846;
																break 'b108;
															}
														}
														v887 = bic_r(v859, v269);
														v888 = any(&v887);
														if v888 {
															v891 = bsl_r(v887, add_r(v845, splat(1u32 as u32)), v845);
															(v844, v845, v846) = (v887, v891, v886);
															continue 'l53;
														} else {
															v849 = v886;
															break 'b68;
														}
													} else {
														v849 = v846;
														break 'b68;
													}
												} else {
													v849 = v846;
													break 'b68;
												}
											}
											'b86: {
												v851 = ceq_r(v849, splat(0u32 as u32));
												v852 = and_r(v270, v851);
												v853 = bic_r(v270, v852);
												v854 = bic_r(v853, v269);
												v855 = any(&v854);
												if v855 {
													v898 = (((v101.wrapping_add((((5u32.wrapping_add(v836) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v899 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v854, v87, v898);
													v900 = (words2(v849)[first(&v854) & 7] as u32);
													v901 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v854, v899, v900);
													v903 = ceq_r(v901, splat(4294967295u32 as u32));
													v904 = and_r(v854, v903);
													v905 = bic_r(v854, v903);
													v907 = bsl_r(v905, v901, bsl_r(v904, splat(268435455u32 as u32), v837));
													(v913, v914, v915, v916) = (v854, splat(0u32 as u32), v907, v838);
													'l85: loop {
														v917 = any(&v913);
														if v917 {
															v920 = clt_r(v914, splat(v176 as u32));
															v921 = and_r(v913, v920);
															v922 = any(&v921);
															if v922 {
																'b132: {
																	v925 = i3a11207e819c8618(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, v87, v156, v159, v162, v165, v177, v168, v171, v914, v172, v174);
																	v926 = ceq_r(v925, splat(4294967295u32 as u32));
																	v927 = v926;
																	v928 = bic_r(v921, v927);
																	v929 = any(&v928);
																	if v929 {
																		v932 = if5947bdbb58436e0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v928, v156, v165, v168, v914, v172);
																		v934 = bsl_r(v928, cne_r(v932, splat(v836 as u32)), v926);
																		v937 = v934;
																		break 'b132;
																	} else {
																		v937 = v926;
																		break 'b132;
																	}
																}
																'b148: {
																	v938 = v937;
																	v939 = bic_r(v921, v938);
																	v940 = any(&v939);
																	if v940 {
																		v942 = (words2(v925)[first(&v939) & 7] as u32);
																		v943 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v939, v171, v942);
																		v945 = bsl_r(v939, splat(if ((v943 == 0u32)) { u32::MAX } else { 0 }), v937);
																		v948 = v945;
																		break 'b148;
																	} else {
																		v948 = v937;
																		break 'b148;
																	}
																}
																'b168: {
																	v949 = v948;
																	v950 = and_r(v921, v949);
																	v951 = bic_r(v921, v950);
																	v952 = bic_r(v951, v269);
																	v953 = any(&v952);
																	if v953 {
																		v958 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v925), splat(3u32 as u32))));
																		{ let i = words2(v958); stj_u32(v952, v915, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v963 = cne_r(v915, splat(268435455u32 as u32));
																		v964 = and_r(v952, v963);
																		v965 = any(&v964);
																		if v965 {
																			v973 = (words2(v925)[first(&v964) & 7] as u32);
																			v974 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, v171, v973);
																			v976 = bsl_r(v964, add_r(v915, splat(v974 as u32)), v915);
																			v977 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, v171, v973);
																			v980 = bsl_w(v964, add64(v916, splat64(((v977 as u64)) as u64)), v916);
																			(v968, v969) = (v976, v980);
																			break 'b168;
																		} else {
																			(v968, v969) = (v915, v916);
																			break 'b168;
																		}
																	} else {
																		(v968, v969) = (v915, v916);
																		break 'b168;
																	}
																}
																v970 = bic_r(v921, v269);
																v971 = any(&v970);
																if v971 {
																	v984 = bsl_r(v970, add_r(v914, splat(1u32 as u32)), v914);
																	(v913, v914, v915, v916) = (v970, v984, v968, v969);
																	continue 'l85;
																} else {
																	(v910, v911) = (v907, v969);
																	break 'b86;
																}
															} else {
																(v910, v911) = (v907, v916);
																break 'b86;
															}
														} else {
															(v910, v911) = (v907, v916);
															break 'b86;
														}
													}
												} else {
													(v910, v911) = (v837, v838);
													break 'b86;
												}
											}
											if v271 {
												v987 = v836.wrapping_add(1u32);
												if v271 {
													if ((v987 < 8u32)) {
														(v836, v837, v838) = (v987, v910, v911);
														continue 'l49;
													} else {
														v840 = v911;
														break 'b50;
													}
												} else {
													v840 = v911;
													break 'b50;
												}
											} else {
												v840 = v911;
												break 'b50;
											}
										}
									}
								} else {
									v840 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v271 {
								(v997, v998, v999, v1000, v1001) = (v270, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l62: loop {
									'b81: {
										v1002 = any(&v997);
										if v1002 {
											v1007 = clt_r(v998, splat(v176 as u32));
											v1008 = and_r(v997, v1007);
											v1009 = any(&v1008);
											if v1009 {
												'b101: {
													v1012 = (words2(v998)[first(&v1008) & 7] as u32);
													v1013 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1008, v156, v165, v168, v1012, v172, v174);
													v1014 = (v1013 == 4294967295u32);
													if v1014 {
														v1022 = splat(if v1014 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v1018 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1008, v156, v165, v168, v1012, v172);
														v1020 = bsl_r(v1008, ceq_r(v1018, R([vdupq_n_u32(0); 2])), splat(if v1014 { u32::MAX } else { 0 }));
														v1022 = v1020;
														break 'b101;
													}
												}
												'b126: {
													v1023 = v1022;
													v1024 = and_r(v1008, v1023);
													v1025 = bic_r(v1008, v1024);
													v1026 = bic_r(v1025, v269);
													v1027 = any(&v1026);
													if v1027 {
														v1030 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1031 = bsl_r(v1026, splat(v1030 as u32), v999);
														v1036 = bsl_r(v1026, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1031, v998), splat(3u32 as u32)))), v1000);
														v1038 = add64(splat64(v168 as u64), cat_w(v1036, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1036); stj_u32(v1026, orr_r(splat(1610612736u32 as u32), v1001), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1042 = bsl_r(v1026, add_r(v1001, splat(1u32 as u32)), v1001);
														(v1045, v1046, v1047) = (v1031, v1036, v1042);
														break 'b126;
													} else {
														(v1045, v1046, v1047) = (v999, v1000, v1001);
														break 'b126;
													}
												}
												v1048 = bic_r(v1008, v269);
												v1049 = any(&v1048);
												if v1049 {
													v1052 = bsl_r(v1048, add_r(v998, splat(1u32 as u32)), v998);
													(v997, v998, v999, v1000, v1001) = (v1048, v1052, v1045, v1046, v1047);
													continue 'l62;
												} else {
													v1004 = v1047;
													break 'b81;
												}
											} else {
												v1004 = v1001;
												break 'b81;
											}
										} else {
											v1004 = v1001;
											break 'b81;
										}
									}
									if v271 {
										'b116: {
											(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1004)[last(&v270)] as u32));
											if v271 {
												(v1059, v1060, v1061, v1062, v1063) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v840);
												'l115: loop {
													(v1069, v1070, v1071) = (v270, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1072 = any(&v1069);
															if v1072 {
																v1083 = clt_r(v1070, splat(v176 as u32));
																v1084 = and_r(v1069, v1083);
																v1085 = any(&v1084);
																if v1085 {
																	'b159: {
																		v1088 = (words2(v1070)[first(&v1084) & 7] as u32);
																		v1089 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1084, v156, v165, v168, v1088, v172, v174);
																		v1090 = (v1089 == v1059);
																		if v1090 {
																			v1093 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1084, v156, v165, v168, v1088, v172);
																			v1095 = bsl_r(v1084, ceq_r(v1093, R([vdupq_n_u32(0); 2])), splat(if v1090 { u32::MAX } else { 0 }));
																			v1098 = v1095;
																			break 'b159;
																		} else {
																			v1098 = splat(if v1090 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1099 = v1098;
																	v1100 = and_r(v1084, v1099);
																	v1102 = bsl_r(v1100, add_r(v1071, splat(1u32 as u32)), v1071);
																	v1103 = bic_r(v1084, v269);
																	v1104 = any(&v1103);
																	if v1104 {
																		v1107 = bsl_r(v1103, add_r(v1070, splat(1u32 as u32)), v1070);
																		(v1069, v1070, v1071) = (v1103, v1107, v1102);
																		continue 'l127;
																	} else {
																		v1074 = v1102;
																		break 'b144;
																	}
																} else {
																	v1074 = v1071;
																	break 'b144;
																}
															} else {
																v1074 = v1071;
																break 'b144;
															}
														}
														'b161: {
															v1076 = ceq_r(v1074, splat(0u32 as u32));
															v1077 = and_r(v270, v1076);
															v1078 = bic_r(v270, v1077);
															v1079 = bic_r(v1078, v269);
															v1080 = any(&v1079);
															if v1080 {
																v1114 = (((v101.wrapping_add((((5u32.wrapping_add(v1059) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1079, v87, v1114);
																v1116 = (words2(v1074)[first(&v1079) & 7] as u32);
																v1117 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1079, v1115, v1116);
																v1119 = ceq_r(v1117, splat(4294967295u32 as u32));
																v1120 = and_r(v1079, v1119);
																v1121 = bic_r(v1079, v1119);
																v1123 = bsl_r(v1121, v1117, bsl_r(v1120, splat(268435455u32 as u32), v1060));
																(v1131, v1132, v1133, v1134, v1135, v1136) = (v1079, splat(0u32 as u32), v1061, v1062, v1123, v1063);
																'l160: loop {
																	v1137 = any(&v1131);
																	if v1137 {
																		v1140 = clt_r(v1132, splat(v176 as u32));
																		v1141 = and_r(v1131, v1140);
																		v1142 = any(&v1141);
																		if v1142 {
																			'b202: {
																				v1145 = (words2(v1132)[first(&v1141) & 7] as u32);
																				v1146 = i27f6e07c35d88436(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1141, v156, v165, v168, v1145, v172, v174);
																				v1147 = (v1146 != v1059);
																				if v1147 {
																					v1154 = splat(if v1147 { u32::MAX } else { 0 });
																					break 'b202;
																				} else {
																					v1151 = i6dd503bbb2aeaea8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1141, v156, v165, v168, v1145, v172);
																					v1152 = bsl_r(v1141, v1151, splat(if v1147 { u32::MAX } else { 0 }));
																					v1154 = v1152;
																					break 'b202;
																				}
																			}
																			'b211: {
																				v1155 = v1154;
																				v1156 = and_r(v1141, v1155);
																				v1157 = bic_r(v1141, v1156);
																				v1158 = bic_r(v1157, v269);
																				v1159 = any(&v1158);
																				if v1159 {
																					v1162 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1163 = bsl_r(v1158, splat(v1162 as u32), v1133);
																					v1168 = bsl_r(v1158, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1163, v1132), splat(3u32 as u32)))), v1134);
																					v1170 = add64(splat64(v168 as u64), cat_w(v1168, R([vdupq_n_u32(0); 2])));
																					{ let i = words2(v1168); stj_u32(v1158, orr_r(splat(1610612736u32 as u32), v1135), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1174 = cne_r(v1135, splat(268435455u32 as u32));
																					v1175 = and_r(v1158, v1174);
																					v1177 = bsl_r(v1175, add_r(v1135, splat(1u32 as u32)), v1135);
																					v1179 = bsl_w(v1175, add64(v1136, splat64(1u64 as u64)), v1136);
																					(v1182, v1183, v1184, v1185) = (v1163, v1168, v1177, v1179);
																					break 'b211;
																				} else {
																					(v1182, v1183, v1184, v1185) = (v1133, v1134, v1135, v1136);
																					break 'b211;
																				}
																			}
																			v1186 = bic_r(v1141, v269);
																			v1187 = any(&v1186);
																			if v1187 {
																				v1190 = bsl_r(v1186, add_r(v1132, splat(1u32 as u32)), v1132);
																				(v1131, v1132, v1133, v1134, v1135, v1136) = (v1186, v1190, v1182, v1183, v1184, v1185);
																				continue 'l160;
																			} else {
																				(v1126, v1127, v1128, v1129) = (v1123, v1182, v1183, v1185);
																				break 'b161;
																			}
																		} else {
																			(v1126, v1127, v1128, v1129) = (v1123, v1133, v1134, v1136);
																			break 'b161;
																		}
																	} else {
																		(v1126, v1127, v1128, v1129) = (v1123, v1133, v1134, v1136);
																		break 'b161;
																	}
																}
															} else {
																(v1126, v1127, v1128, v1129) = (v1060, v1061, v1062, v1063);
																break 'b161;
															}
														}
														if v271 {
															v1193 = v1059.wrapping_add(1u32);
															if v271 {
																if ((v1193 < 8u32)) {
																	(v1059, v1060, v1061, v1062, v1063) = (v1193, v1126, v1127, v1128, v1129);
																	continue 'l115;
																} else {
																	v1065 = v1129;
																	break 'b116;
																}
															} else {
																v1065 = v1129;
																break 'b116;
															}
														} else {
															v1065 = v1129;
															break 'b116;
														}
													}
												}
											} else {
												v1065 = v840;
												break 'b116;
											}
										}
										if v271 {
											v1201 = v251.wrapping_add(344u64);
											v1202 = (((v1201 as u64)) as *const u64).read_unaligned();
											(((v1201 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1202 as u64), v1065))[last(&v270)] as u64));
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

/// `phase_ixmarks`, called.
pub(super) unsafe fn i83844dde8007d1f2(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>) {
	let mut v3: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v70: R<4>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v183: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	v3 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 2]);
	v23 = fla((cx.fp as u64).wrapping_add(3584), 472);
	cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v3, 472);
	v25 = fla((cx.fp as u64).wrapping_add(3804), 472);
	v26 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v27 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v26); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v28 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
	v29 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(v28); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v30 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
	v32 = cge_r(v27, v30);
	v33 = and_r(v3, v32);
	v34 = bic_r(v3, v33);
	v35 = any(&v34);
	if v35 {
		v37 = ia7500de9eb9d10a7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v34, splat64(a0 as u64), v23, v27);
		v38 = fla((cx.fp as u64).wrapping_add(22272), 472);
		cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(3584), &v34, 472);
		v40 = ia7500de9eb9d10a7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v34, splat64(a0 as u64), v38, v27);
		v41 = add_r(v40, splat(4u32 as u32));
		v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v41), 1);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = and_r(v34, v46);
		v48 = orr_r(v33, v47);
		v49 = bic_r(v34, v48);
		v50 = any(&v49);
		if v50 {
			v53 = lda_u64(a1, v49);
			v58 = lda_u32(add64(v53, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v49);
			v59 = lda_u64(a1, v49);
			v60 = add64(a1, splat64(20u64 as u64));
			v61 = lda_u32(v60, v49);
			v66 = lda_u64(add64(v59, cat_w(add_r(v61, mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 2]))), v49);
			v67 = add_r(v37, splat(32u32 as u32));
			v68 = (!3u32);
			v70 = cat_w(and_r(v67, splat(v68 as u32)), R([vdupq_n_u32(0); 2]));
			v73 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v49, v67), 1);
			v77 = lo::<2, 4>(add64(v70, mul64(sx64(v73), splat64((4i64 as i64) as u64))));
			v78 = lo::<2, 4>(v66);
			v79 = fla((cx.fp as u64).wrapping_add(3812), 472);
			v80 = ld_u32(((cx.fp as u64).wrapping_add(3812)) as *const u8, iota(0), 472);
			v84 = add_r(v77, mul_r(splat(4u32 as u32), and_r(v78, sub_r(v80, splat(1u32 as u32)))));
			v87 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v49, v84), 1);
			v89 = lo::<2, 4>(shr64(v66, (32u64 as u32) % 64));
			v90 = (!1u32);
			v91 = and_r(v89, splat(v90 as u32));
			(v94, v95, v96, v97) = (v49, v29, v10, splat(v9 as u32));
			'l5: loop {
				v98 = any(&v94);
				if v98 {
					v100 = cgt_r(v95, v87);
					v104 = and_r(v100, cgt_r(add_r(v95, splat(8u32 as u32)), v29));
					v105 = and_r(v94, v104);
					v106 = any(&v105);
					if v106 {
						'b14: {
							v109 = lda_u64(a1, v105);
							v110 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
							v118 = lda_u32(add64(v109, cat_w(add_r(a3, mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v27, v110), v95), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v105);
							v119 = lda_u64(a1, v105);
							v120 = lda_u32(v60, v105);
							v125 = lda_u64(add64(v119, cat_w(add_r(v120, mul_r(splat(8u32 as u32), v118)), R([vdupq_n_u32(0); 2]))), v105);
							v130 = cne_r(and_r((lo::<2, 4>(shr64(v125, (32u64 as u32) % 64))), splat(v90 as u32)), v91);
							v131 = and_r(v105, v130);
							v132 = bic_r(v105, v96);
							v133 = bic_r(v132, v131);
							v134 = bic_r(v133, v48);
							v135 = any(&v134);
							if v135 {
								'b15: {
									v138 = add64(v23, splat64(232u64 as u64));
									v139 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
									v140 = bsl_r(v134, { let w0 = words2(v118); let w1 = words2(v139); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v141 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
									v142 = bsl_r(v134, { let w0 = words2(v58); let w1 = words2(v141); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v143 = add64(v23, splat64(56u64 as u64));
									v144 = cat_w(v27, R([vdupq_n_u32(0); 2]));
									v146 = add64(v143, mul64(v144, splat64(32u64 as u64)));
									v147 = add64(v23, splat64(16u64 as u64));
									v150 = lda_u32(add64(v147, mul64(v144, splat64(4u64 as u64))), v134);
									v151 = i9c1c020eedf9691f(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v134, v138, v140, v142, v146, v150);
									v152 = v151;
									v153 = and_r(v134, v152);
									v154 = any(&v153);
									if v154 {
										v163 = add_r(v37, splat(48u32 as u32));
										v165 = cat_w(and_r(v163, splat(v68 as u32)), R([vdupq_n_u32(0); 2]));
										v168 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v153, v163), 1);
										v173 = bsl_r(v153, (lo::<2, 4>(add64(v165, mul64(sx64(v168), splat64((4i64 as i64) as u64))))), v97);
										v175 = add_r(v173, mul_r(splat(4u32 as u32), v29));
										v177 = add64(splat64(a0 as u64), cat_w(v175, R([vdupq_n_u32(0); 2])));
										v178 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v153, v175), 1);
										{ let i = words2(v175); stj_u32(v153, orr_r(v178, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v183 = v173;
										break 'b15;
									} else {
										v183 = v97;
										break 'b15;
									}
								}
								v184 = orr_r(v96, v134);
								(v157, v158) = (v184, v183);
								break 'b14;
							} else {
								(v157, v158) = (v96, v97);
								break 'b14;
							}
						}
						v159 = bic_r(v105, v157);
						v160 = bic_r(v159, v48);
						v161 = any(&v160);
						if v161 {
							v187 = bsl_r(v160, sub_r(v95, splat(1u32 as u32)), v95);
							(v94, v95, v96, v97) = (v160, v187, v157, v158);
							continue 'l5;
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

/// `consolidate_place_items`'s chunk of every lane.
pub(super) unsafe fn i83a70a02264886b8(cx: Cx) {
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
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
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
	i3a09fe4bd5009a47(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_rowsout_items_inner`, called.
pub(super) unsafe fn i83a76f6ac0b526c9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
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
								v142 = id3c7e2a408a53466(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words2(v147)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
pub(super) unsafe fn i83c715b1e02a1e32(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v5: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v15: R<2>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 2]);
	(v8, v9, v10, v11, v12) = (v0, a1, splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v25 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v20, 80);
					v30 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v31 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v33 = cge_r(splat(a2 as u32), v31);
					v34 = and_r(v20, v33);
					v35 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v38 = clt_r(splat(a2 as u32), v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `sk_atomic_register`, called.
pub(super) unsafe fn i83d8625f42f4fe25(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	v0 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(80u64);
	v12 = and_r(a1, splat(((!3u32)) as u32));
	v14 = add64(splat64(v10 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
	v16 = mul_r(splat(8u32 as u32), and_r(a1, splat(3u32 as u32)));
	v17 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v12), 1);
	(v19, v20, v21, v22) = (v0, v17, v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v26 = cge_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), a2);
			v27 = and_r(v19, v26);
			v28 = orr_r(v21, v27);
			v29 = bic_r(v19, v28);
			v30 = any(&v29);
			if v30 {
				v34 = and_r(v20, mvn_r(R(core::array::from_fn(|r| vshlq_u32(splat(255u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))));
				v37 = { let a = at(0u64.wrapping_add((v10 as u64)), v12, 1); let xs = words2(v20); let ys = words2(orr_r(v34, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))))); let b = bits(&v29); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v38 = bsl_r(v29, v37, v22);
				v40 = ceq_r(v38, v20);
				v41 = and_r(v29, v40);
				v42 = orr_r(v28, v41);
				v43 = bic_r(v29, v42);
				v44 = bsl_r(v43, v38, v20);
				(v47, v48, v49) = (v42, v44, v38);
				break 'b4;
			} else {
				(v47, v48, v49) = (v28, v20, v22);
				break 'b4;
			}
		}
		v50 = bic_r(v19, v47);
		v51 = any(&v50);
		if v51 {
			(v19, v20, v21, v22) = (v50, v48, v47, v49);
			continue 'l1;
		} else {
			return ;
		}
	}
}

/// `merge_header_items_inner`, called.
pub(super) unsafe fn i83f0980533996408(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = i3ab3e6685ffe35ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v137 = (words2(v136)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_place_inner`, called.
pub(super) unsafe fn i8489e05b1a1f20ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v39: u32;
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
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<4>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: R<4>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: R<2>;
	let mut v187: u32;
	v9 = k;
	v39 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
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
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla((cx.fp as u64).wrapping_add(26624), 4);
				{ let i = words2(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 200);
				v119 = fla((cx.fp as u64).wrapping_add(26368), 4);
				v120 = i67e38734376a172c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(33280);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(28160), 136);
				zrob((cx.fp as u64).wrapping_add(28160), &v104, 136);
				zro(at((cx.fp as u64).wrapping_add(28160), iota(0), 136), &v104, 32);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28160)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(28192), 136);
				zro(at((cx.fp as u64).wrapping_add(28192), iota(0), 136), &v104, 32);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28192)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(28224), 136);
				zro(at((cx.fp as u64).wrapping_add(28224), iota(0), 136), &v104, 64);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(28224)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(28288), 136);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(28288)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(28292), 136);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(28292)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				if v105 {
					(v154, v155) = (0u32, splat(v39 as u32));
					'l13: loop {
						v156 = add64(v135, splat64(32u64 as u64));
						v157 = (v154 as u64);
						v158 = v157.wrapping_mul(4u64);
						v159 = add64(v156, splat64(v158 as u64));
						v163 = bsl_r(v104, splat(400u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32))) as u32), v155);
						v167 = add_r(v163, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v85), splat(v154 as u32))));
						v170 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v167), 1);
						{ let i = words2(iota(0)); stj_u32(v104, v170, |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(32u64).wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
						v172 = add64(v135, splat64(64u64 as u64));
						v173 = v157.wrapping_mul(8u64);
						v174 = add64(v172, splat64(v173 as u64));
						v179 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v57, v179);
						{ let i = words2(iota(0)); stj_u64(v104, splat64(v180 as u64), |j| (((cx.fp as u64).wrapping_add(28160).wrapping_add(64u64).wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
						if v105 {
							v187 = v154.wrapping_add(1u32);
							if v105 {
								if ((v187 < 8u32)) {
									(v154, v155) = (v187, v163);
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v183 = i24b31b529dca8fb5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_segments_items`'s chunk of every lane.
pub(super) unsafe fn i84add59e1b4acca1(cx: Cx) {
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
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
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
	i84fc04b5f7d42329(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_parent`, called.
pub(super) unsafe fn i84cbf8563e3b98a2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	'b3: {
		v2 = k;
		v16 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v19 = lo::<2, 4>(v16);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = add_r(splat(4u32.wrapping_add(3u32.wrapping_mul(v24)) as u32), v19);
		v28 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = lo::<2, 4>(v28);
		v30 = cge_r(v29, splat(240u32 as u32));
		v33 = and_r(v30, cne_r(v29, splat(255u32 as u32)));
		v34 = bic_r(v2, v33);
		v36 = bsl_r(v34, splat(0u32 as u32), sub_r(v29, splat(239u32 as u32)));
		v37 = sub_r(a3, v36);
		v39 = i9cd85b8358879aa5(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, sub_r(v27, v36), 1u32);
		v40 = lo::<2, 4>(v39);
		v42 = ceq_r(v40, splat(255u32 as u32));
		v43 = and_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = i93e39e924efbebc8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v43, a0, a1, a2, 4u32, v37);
			v47 = bsl_r(v43, v46, v40);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v40;
			break 'b3;
		}
	}
	v51 = ceq_r(v50, splat(0u32 as u32));
	v54 = orr_r(v51, cgt_r(v50, v37));
	v55 = bic_r(v2, v54);
	return bsl_r(v55, sub_r(v37, v50), splat(4294967295u32 as u32));
}

/// `merge_segments_items_inner`, called.
pub(super) unsafe fn i84fc04b5f7d42329(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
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
								v142 = i5029679b0ccb13a1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words2(v147)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_forms`, called.
pub(super) unsafe fn i8530b59271862b13(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = i6940116a4d157558(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = ib77c9eae1029ec0f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

