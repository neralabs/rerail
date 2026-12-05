//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i04fb6339ca7eaef9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
															v863 = i5db900d97bb15a32(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v845, v172, v174);
															v864 = cne_r(v863, splat(4294967295u32 as u32));
															v865 = v864;
															v866 = and_r(v859, v865);
															v867 = any(&v866);
															if v867 {
																v870 = ieccd937e1791684e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v845, v172);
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
																	v925 = i5db900d97bb15a32(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v914, v172, v174);
																	v926 = ceq_r(v925, splat(4294967295u32 as u32));
																	v927 = v926;
																	v928 = bic_r(v921, v927);
																	v929 = any(&v928);
																	if v929 {
																		v932 = ieccd937e1791684e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v928, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v914, v172);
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

/// `key_cols`, called.
pub(super) unsafe fn i051497f9665e3d26(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `wave_retract_clear_items`'s chunk of every lane.
pub(super) unsafe fn i055603db6358595f(cx: Cx) {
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
	ia5bda1fc9121ab24(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_index_for`, called.
pub(super) unsafe fn i05663a14b073f05b(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `layer_part_rows`, called.
pub(super) unsafe fn i056e2b903e73605c(cx: Cx, k: R<2>, a0: u64, a1: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla((cx.fp as u64).wrapping_add(2816), 8);
		zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla((cx.fp as u64).wrapping_add(2820), 8);
		{ let i = words2(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = ic2bd5be335be9a57(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla((cx.fp as u64).wrapping_add(3584), 8);
						cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words2(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<2, 4>(v53))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
					v59 = i4e3e239e65b9109c(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words2(iota(0)); stj_u32(v50, add_r(v58, (lo::<2, 4>(v59))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla((cx.fp as u64).wrapping_add(3584), 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v1, 8);
	return ;
}

/// `delta_batch_in_inner`, called.
pub(super) unsafe fn i0586aa4f98b03d5d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v6: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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
	} else {
		return ;
	}
}

/// `replace_rows_replace_inner`, called.
pub(super) unsafe fn i05be04a201492895(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
			i43c658c87e71648d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `phase_place`, called.
pub(super) unsafe fn i05ca471709463b6d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v13: u32;
	let mut v30: i32;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v191: bool;
	let mut v229: u32;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: u32;
	let mut v222: R<2>;
	let mut v226: R<2>;
	v3 = k;
	v13 = 0u32;
	v30 = 0i32;
	v31 = lda_u64(a1, v3);
	v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v34 = 4u32.wrapping_mul(a3);
	v38 = lda_u32(add64(v31, cat_w(add_r(v33, splat(v34 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v39 = lda_u64(a1, v3);
	v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v45 = lda_u32(add64(v39, cat_w(add_r(v41, splat(v34 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (0u32, splat(v30 as u32), splat(v13 as u32), splat(v13 as u32), v38, v45, splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v60 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v47) as u32), a4);
			v62 = clt_r(add_r(splat(v47 as u32), a4), splat(64u32 as u32));
			v63 = v62;
			v64 = and_r(v3, v63);
			v66 = lda_u32(add64(a0, splat64(204u64 as u64)), v64);
			v69 = and_r(v62, clt_r(v60, v66));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v69);
			v72 = lda_u64(a1, v70);
			v74 = lda_u32(add64(a1, splat64(24u64 as u64)), v70);
			v75 = mul_r(splat(4u32 as u32), v60);
			v79 = lda_u32(add64(v72, cat_w(add_r(v74, v75), R([vdupq_n_u32(0); 2]))), v70);
			v81 = bsl_r(v71, splat((0i64 as i32) as u32), bsl_r(v70, v79, v48));
			v82 = fla((cx.fp as u64).wrapping_add(11264), 8);
			v84 = cne_r(v81, splat((0i64 as i32) as u32));
			v85 = and_r(v3, v84);
			v86 = bic_r(v3, v84);
			v88 = bsl_r(v86, splat(0u32 as u32), bsl_r(v85, splat(1u32 as u32), v49));
			v89 = fla((cx.fp as u64).wrapping_add(11520), 8);
			i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v88, a4, a5, a6);
			v91 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(11520), &v3, 8);
			v94 = fla((cx.fp as u64).wrapping_add(11776), 8);
			v95 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v96 = v95;
			v97 = and_r(v3, v96);
			v98 = bic_r(v3, v96);
			v100 = bsl_r(v98, splat(0u32 as u32), bsl_r(v97, splat(1u32 as u32), v50));
			v101 = fla((cx.fp as u64).wrapping_add(12032), 8);
			i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v100, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(12032), &v3, 8);
			v105 = any(&v85);
			if v105 {
				'b7: {
					v107 = ld_u32(((cx.fp as u64).wrapping_add(11264)) as *const u8, iota(0), 8);
					v108 = add_r(v51, v107);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(11776)) as *const u8, iota(0), 8);
					v110 = add_r(v52, v109);
					v111 = lda_u64(a1, v85);
					v112 = lda_u64(a1, v85);
					v114 = lda_u32(add64(a1, splat64(16u64 as u64)), v85);
					v116 = lda_u32(add64(a1, splat64(20u64 as u64)), v85);
					v118 = lda_u32(add64(v112, splat64(16u64 as u64)), v85);
					v120 = cne_r(v118, splat(0u32 as u32));
					v121 = and_r(v85, v120);
					v122 = bic_r(v85, v120);
					v124 = bsl_r(v122, v114, bsl_r(v121, v116, v53));
					v125 = bsl_r(v85, v124, v54);
					v129 = lda_u32(add64(v111, cat_w(add_r(v125, v75), R([vdupq_n_u32(0); 2]))), v85);
					v130 = lda_u64(a1, v85);
					v132 = lda_u32(add64(a1, splat64(36u64 as u64)), v85);
					v133 = mul_r(splat(4u32 as u32), v108);
					sta_u32(add64(v130, cat_w(add_r(v132, v133), R([vdupq_n_u32(0); 2]))), v85, v129);
					v138 = lda_u64(a1, v85);
					v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v85);
					v143 = add64(v138, cat_w(add_r(v140, v133), R([vdupq_n_u32(0); 2])));
					v144 = and_r(v85, v96);
					v145 = bic_r(v85, v96);
					v147 = bsl_r(v145, splat(4294967295u32 as u32), bsl_r(v144, splat(1u32 as u32), v55));
					sta_u32(v143, v85, v147);
					v149 = lda_u64(a1, v85);
					v151 = lda_u32(add64(a1, splat64(48u64 as u64)), v85);
					sta_u32(add64(v149, cat_w(add_r(v151, v133), R([vdupq_n_u32(0); 2]))), v85, v110);
					v156 = add64(a0, splat64(184u64 as u64));
					v157 = lda_u64(v156, v144);
					v159 = lda_u32(add64(v157, splat64(12u64 as u64)), v144);
					v162 = and_r(v95, cne_r(v159, splat(0u32 as u32)));
					v163 = and_r(v85, v162);
					v164 = bic_r(v85, v162);
					v165 = any(&v163);
					if v165 {
						v181 = lda_u64(a1, v163);
						v183 = lda_u32(add64(a1, splat64(60u64 as u64)), v163);
						sta_u32(add64(v181, cat_w(add_r(v183, mul_r(splat(4u32 as u32), v110)), R([vdupq_n_u32(0); 2]))), v163, v129);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v191 = any(&v164);
				if v191 {
					v193 = and_r(v164, v96);
					v194 = any(&v193);
					if v194 {
						v197 = lda_u64(v156, v193);
						v199 = lda_u32(add64(v197, splat64(0u64 as u64)), v193);
						v200 = bsl_r(v193, v199, v56);
						(v203, v204, v205) = (v193, splat(0u32 as u32), v57);
						'l18: loop {
							v206 = any(&v203);
							if v206 {
								v209 = clt_r(v204, v200);
								v210 = and_r(v203, v209);
								v211 = any(&v210);
								if v211 {
									v215 = lda_u64(add64(a2, splat64(336u64 as u64)), v210);
									v217 = bsl_r(v210, (lo::<2, 4>(v215)), v205);
									v218 = i9b97c2ea1b6f8527(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v210, a0, v129, v204);
									v219 = add_r(v217, splat(40u32 as u32));
									v220 = v218;
									v221 = (words2(v204)[first(&v210) & 7] as u32);
									v222 = i2061d8bd1c1fc671(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v210, a2, v219, v110, v221, v220);
									if v211 {
										v226 = bsl_r(v210, add_r(v204, splat(1u32 as u32)), v204);
										(v203, v204, v205) = (v210, v226, v217);
										continue 'l18;
									} else {
										(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v217);
										break 'b6;
									}
								} else {
									(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
									break 'b6;
								}
							} else {
								(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
								break 'b6;
							}
						}
					} else {
						(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
						break 'b6;
					}
				} else {
					(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
					break 'b6;
				}
			} else {
				(v168, v169, v170, v171, v172) = (v53, v54, v55, v56, v57);
				break 'b6;
			}
		}
		v173 = fla((cx.fp as u64).wrapping_add(11268), 8);
		v174 = ld_u32(((cx.fp as u64).wrapping_add(11268)) as *const u8, iota(0), 8);
		v175 = add_r(v51, v174);
		v176 = fla((cx.fp as u64).wrapping_add(11780), 8);
		v177 = ld_u32(((cx.fp as u64).wrapping_add(11780)) as *const u8, iota(0), 8);
		v178 = add_r(v52, v177);
		v179 = any(&v3);
		if v179 {
			v229 = v47.wrapping_add(a5);
			if v179 {
				if ((v229 < 64u32)) {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v229, v81, v88, v100, v175, v178, v168, v169, v170, v171, v172);
					continue 'l1;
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

/// `consolidate_pscan_items`'s chunk of every lane.
pub(super) unsafe fn i0609a758cb0804ef(cx: Cx) {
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
	i1ae9271134fb81d4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encruns_inner`, called.
pub(super) unsafe fn i060d188f1d5e648a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
			if364974bb3d9cfff(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i0ea4ceabd84092e6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i76174a157cd2a64c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `own_len`, called.
pub(super) unsafe fn i06192742d3c87aba(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v1: R<2>;
	let mut v9: bool;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v17: u32;
	let mut v25: u32;
	let mut v23: u32;
	'b3: {
		v1 = k;
		v9 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v9 {
			v17 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v25 = v17;
			break 'b3;
		} else {
			v23 = (((v12.wrapping_add(((v14.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `enc_row`, called.
pub(super) unsafe fn i0624f476297c53ed(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `wv_ours`, called.
pub(super) unsafe fn i065208ac41c5e400(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v1 = k;
		v13 = a2.wrapping_add(324u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v18), 1);
		v22 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v21, a4);
		v23 = (a5 == 6u32);
		if v23 {
			v29 = splat(if v23 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v26 = i2598ec7b571f82f5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v22);
			v27 = cne_r(v26, splat(a5 as u32));
			v29 = v27;
			break 'b3;
		}
	}
	'b6: {
		v30 = v29;
		v31 = bic_r(v1, v30);
		v32 = any(&v31);
		if v32 {
			v34 = (((v13 as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v34 as u32), a3), splat(0u32 as u32))));
			v41 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v31, v38), 1);
			v42 = i3df1593e670bf6fd(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, a1, v41);
			v44 = bsl_r(v31, ceq_r(v42, R([vdupq_n_u32(0); 2])), v29);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v29;
			break 'b6;
		}
	}
	v48 = v47;
	v49 = and_r(v1, v48);
	v50 = bic_r(v1, v49);
	return bsl_r(v50, v22, splat(4294967295u32 as u32));
}

/// `merge_encplan_items_n`, called.
pub(super) unsafe fn i06789364daea1c7c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
	if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28416), 104);
	if364974bb3d9cfff(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25188), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25188)) as *const u8, iota(0), 104);
	v52 = cne_r(v50, splat(0u32 as u32));
	v53 = bic_r(v48, v52);
	return bsl_r(v48, bsl_r(v53, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `wv_step`, called.
pub(super) unsafe fn i068f508edfe86a40(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `merge_sketch`'s chunk of every lane.
pub(super) unsafe fn i073a81cfd10effb5(cx: Cx) {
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
	i95543d3340d1d3ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

