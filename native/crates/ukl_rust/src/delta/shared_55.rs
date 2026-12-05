//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn ifd4836d9b69fca36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v196: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v193: u32;
	let mut v228: bool;
	let mut v208: bool;
	let mut v214: u32;
	let mut v211: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v216: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v260: u32;
	let mut v262: u32;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v832: R<2>;
	let mut v833: u32;
	let mut v834: R<2>;
	let mut v835: R<4>;
	let mut v838: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v288: bool;
	let mut v836: bool;
	let mut v839: R<2>;
	let mut v840: bool;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v290: R<2>;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v299: bool;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v344: u64;
	let mut v345: u32;
	let mut v338: R<2>;
	let mut v853: R<2>;
	let mut v310: u32;
	let mut v305: u32;
	let mut v307: R<2>;
	let mut v320: R<2>;
	let mut v321: u32;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v844: R<2>;
	let mut v845: u32;
	let mut v846: R<2>;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v1007: R<2>;
	let mut v327: u32;
	let mut v333: u32;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v400: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v899: u32;
	let mut v900: u64;
	let mut v901: u32;
	let mut v902: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v908: R<2>;
	let mut v911: R<2>;
	let mut v912: R<4>;
	let mut v999: R<2>;
	let mut v1000: u32;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1008: R<2>;
	let mut v1009: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v405: bool;
	let mut v401: R<2>;
	let mut v867: u32;
	let mut v869: R<2>;
	let mut v872: R<2>;
	let mut v913: bool;
	let mut v1004: u32;
	let mut v356: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: bool;
	let mut v915: R<2>;
	let mut v916: u32;
	let mut v917: R<2>;
	let mut v918: R<4>;
	let mut v989: u32;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1023: bool;
	let mut v1057: R<2>;
	let mut v1058: u32;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<4>;
	let mut v1065: R<4>;
	let mut v373: u32;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v387: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: u32;
	let mut v412: u32;
	let mut v414: u32;
	let mut v415: bool;
	let mut v877: u32;
	let mut v878: u32;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v1019: R<2>;
	let mut v1020: bool;
	let mut v1027: bool;
	let mut v1063: bool;
	let mut v1066: R<2>;
	let mut v1067: bool;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v930: u32;
	let mut v932: R<2>;
	let mut v935: R<2>;
	let mut v1045: u32;
	let mut v1030: u32;
	let mut v1031: R<2>;
	let mut v1036: R<2>;
	let mut v1038: R<4>;
	let mut v1042: R<2>;
	let mut v1077: R<2>;
	let mut v1197: u64;
	let mut v1198: u64;
	let mut v429: R<2>;
	let mut v430: u32;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v887: u32;
	let mut v936: R<2>;
	let mut v937: R<2>;
	let mut v938: bool;
	let mut v1071: R<2>;
	let mut v1072: u32;
	let mut v1073: R<2>;
	let mut v1078: R<2>;
	let mut v1080: R<2>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: bool;
	let mut v438: u32;
	let mut v443: u32;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v447: u32;
	let mut v452: u32;
	let mut v453: R<2>;
	let mut v454: u32;
	let mut v458: u32;
	let mut v459: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v940: u32;
	let mut v941: u32;
	let mut v943: R<2>;
	let mut v946: R<2>;
	let mut v1074: u32;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1117: u32;
	let mut v1118: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v1124: R<2>;
	let mut v1127: R<2>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<4>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v576: R<2>;
	let mut v577: u64;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v947: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v1091: bool;
	let mut v1099: R<2>;
	let mut v1131: bool;
	let mut v471: R<2>;
	let mut v472: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v956: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v966: R<2>;
	let mut v967: R<4>;
	let mut v1096: R<2>;
	let mut v1100: R<2>;
	let mut v1101: bool;
	let mut v1133: R<2>;
	let mut v1134: u32;
	let mut v1135: R<2>;
	let mut v1136: R<2>;
	let mut v1137: R<2>;
	let mut v1138: R<4>;
	let mut v1189: u32;
	let mut v477: u32;
	let mut v561: u32;
	let mut v588: u64;
	let mut v589: bool;
	let mut v971: u32;
	let mut v972: u32;
	let mut v974: R<2>;
	let mut v975: u32;
	let mut v978: R<4>;
	let mut v968: R<2>;
	let mut v969: bool;
	let mut v1103: u32;
	let mut v1139: u32;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v500: bool;
	let mut v593: R<2>;
	let mut v981: u32;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1150: R<4>;
	let mut v1155: bool;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v504: bool;
	let mut v596: u32;
	let mut v597: u64;
	let mut v600: R<2>;
	let mut v601: u32;
	let mut v1151: R<2>;
	let mut v1152: bool;
	let mut v1158: bool;
	let mut v553: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v516: bool;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v602: bool;
	let mut v1181: u32;
	let mut v1161: u32;
	let mut v1162: R<2>;
	let mut v1167: R<2>;
	let mut v1169: R<4>;
	let mut v1173: R<2>;
	let mut v1174: R<2>;
	let mut v1176: R<2>;
	let mut v1178: R<4>;
	let mut v522: u32;
	let mut v523: R<2>;
	let mut v527: R<2>;
	let mut v525: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v604: R<2>;
	let mut v607: u32;
	let mut v612: u32;
	let mut v613: bool;
	let mut v531: bool;
	let mut v630: u32;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: bool;
	let mut v633: R<2>;
	let mut v634: u32;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v533: R<2>;
	let mut v535: R<2>;
	let mut v539: R<2>;
	let mut v643: u32;
	let mut v648: u32;
	let mut v649: R<2>;
	let mut v650: u32;
	let mut v652: u32;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v674: R<2>;
	let mut v675: u32;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v681: u32;
	let mut v819: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v706: bool;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v710: bool;
	let mut v811: u32;
	let mut v712: u32;
	let mut v713: u32;
	let mut v714: R<2>;
	let mut v715: u32;
	let mut v716: u32;
	let mut v718: R<2>;
	let mut v723: u32;
	let mut v724: u64;
	let mut v726: u32;
	let mut v727: bool;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v733: u32;
	let mut v734: R<2>;
	let mut v738: R<2>;
	let mut v736: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v749: R<2>;
	let mut v751: R<4>;
	let mut v754: R<2>;
	let mut v758: R<2>;
	let mut v762: R<2>;
	let mut v764: R<4>;
	let mut v781: R<2>;
	let mut v782: u32;
	let mut v783: bool;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v799: u32;
	let mut v800: R<2>;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v785: R<2>;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v808: u32;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				'b17: {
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
					if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
					v186 = (cx.fp as u64).wrapping_add(34816);
					core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
					core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
					if v151 {
						if ((0u32 < v176)) {
							(v191, v192) = (0u32, 0u32);
							'l18: loop {
								'b28: {
									v193 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v156, v165, v168, v191, v172, v174);
									if ((v193 != 4294967295u32)) {
										v208 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v156, v165, v168, v191, v172);
										if v208 {
											v211 = v192.wrapping_add(1u32);
											v214 = v211;
											break 'b28;
										} else {
											v214 = v192;
											break 'b28;
										}
									} else {
										v214 = v192;
										break 'b28;
									}
								}
								if v151 {
									v216 = v191.wrapping_add(1u32);
									if v151 {
										if ((v216 < v176)) {
											(v191, v192) = (v216, v214);
											continue 'l18;
										} else {
											v196 = v214;
											break 'b17;
										}
									} else {
										v196 = v214;
										break 'b17;
									}
								} else {
									v196 = v214;
									break 'b17;
								}
							}
						} else {
							v196 = 0u32;
							break 'b17;
						}
					} else {
						v196 = 0u32;
						break 'b17;
					}
				}
				'b25: {
					v197 = (((v178 as u64)) as *const u32).read_unaligned();
					v198 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
					v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v196 > 0u32)) {
						v228 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v112, 14u32, ((448u32.wrapping_add(32u32.wrapping_mul(v200.wrapping_add(v196))) as u64)));
						if ((!v228)) {
							return ;
						} else {
							break 'b25;
						}
					} else {
						break 'b25;
					}
				}
				if v151 {
					'b39: {
						v235 = (((v178 as u64)) as *const u32).read_unaligned();
						v236 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v235);
						v238 = (((v236.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
						if ((v238 != 0u32)) {
							v242 = v236.wrapping_add(360u64);
							v243 = (((v242 as u64)) as *const u32).read_unaligned();
							if ((v243 == 0u32)) {
								'b47: {
									if v151 {
										(v253, v254, v255, v256, v257, v258) = (v150, 0u32, splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l46: loop {
											'b56: {
												v260 = v174.wrapping_mul(8u32).wrapping_add(v254);
												v262 = (((base_on(&v253, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v268 = (((base_on(&v253, (v165.wrapping_add(((v262.wrapping_add(128u32.wrapping_mul(v260)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v269 = (v268 != 0u32);
												v270 = bsl_r(v253, splat(if v269 { u32::MAX } else { 0 }), v255);
												v271 = v269;
												if ((!v271)) {
													(v281, v282, v283) = (v256, v257, v258);
													break 'b56;
												} else {
													v288 = any(&v253);
													if v288 {
														v290 = bsl_r(v253, splat(if true { u32::MAX } else { 0 }), v256);
														v295 = (((v101.wrapping_add((((5u32.wrapping_add(v254) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v296 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v253, v87, v295);
														v298 = (((v296.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v299 = (v298 == 810440018u32);
														v300 = bsl_r(v253, splat(if v299 { u32::MAX } else { 0 }), v257);
														v301 = v299;
														if v301 {
															v305 = (((v296.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v307 = bsl_r(v253, add_r(v258, splat(v305 as u32)), v258);
															(v281, v282, v283) = (v290, v300, v307);
															break 'b56;
														} else {
															(v281, v282, v283) = (v290, v300, v258);
															break 'b56;
														}
													} else {
														(v281, v282, v283) = (v256, v257, v258);
														break 'b56;
													}
												}
											}
											v284 = bic_r(v253, v149);
											v285 = any(&v284);
											if v285 {
												v310 = v254.wrapping_add(1u32);
												if v285 {
													if ((v310 < 8u32)) {
														(v253, v254, v255, v256, v257, v258) = (v284, v310, v270, v281, v282, v283);
														continue 'l46;
													} else {
														(v274, v275) = (v283, v281);
														break 'b47;
													}
												} else {
													(v274, v275) = (v283, v281);
													break 'b47;
												}
											} else {
												(v274, v275) = (v283, v281);
												break 'b47;
											}
										}
									} else {
										(v274, v275) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b47;
									}
								}
								v276 = bic_r(v150, v149);
								v277 = any(&v276);
								if v277 {
									'b71: {
										if v277 {
											v344 = v165.wrapping_add(320u64);
											v345 = (((v344 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v345)) {
												(v320, v321, v322, v323, v324, v325, v326) = (v276, 0u32, splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v274, splat(v54 as u32));
												'l79: loop {
													'b104: {
														v327 = 8u32.wrapping_mul(v321);
														v333 = (((base_on(&v320, (v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v327.wrapping_add(4u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v334 = bsl_r(v320, splat(v333 as u32), v322);
														v335 = v333;
														if ((v335 != 4294967295u32)) {
															if ((v335.checked_div(8u32).unwrap_or(0) == v174)) {
																v356 = (((base_on(&v320, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																v362 = (((base_on(&v320, (v165.wrapping_add(((v356.wrapping_add(128u32.wrapping_mul(v335)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v363 = (v362 != 0u32);
																v364 = bsl_r(v320, splat(if v363 { u32::MAX } else { 0 }), v323);
																v365 = v363;
																if v365 {
																	v373 = (((base_on(&v320, (v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v327.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v374 = bsl_r(v320, splat(v373 as u32), v324);
																	v375 = v373;
																	v376 = i99b0eef847ec2bd4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v320, v87, v375);
																	v378 = bsl_r(v320, add_r(v325, splat(v376 as u32)), v325);
																	(v381, v382, v383) = (v364, v374, v378);
																	break 'b104;
																} else {
																	(v381, v382, v383) = (v364, v324, v325);
																	break 'b104;
																}
															} else {
																(v381, v382, v383) = (v323, v324, v325);
																break 'b104;
															}
														} else {
															(v381, v382, v383) = (v323, v324, v325);
															break 'b104;
														}
													}
													v384 = bic_r(v320, v149);
													v385 = any(&v384);
													if v385 {
														v387 = v321.wrapping_add(1u32);
														if v385 {
															v390 = (((v344 as u64)) as *const u32).read_unaligned();
															v391 = bsl_r(v384, splat(v390 as u32), v326);
															v392 = v390;
															if ((v387 < v392)) {
																(v320, v321, v322, v323, v324, v325, v326) = (v384, v387, v334, v381, v382, v383, v391);
																continue 'l79;
															} else {
																v338 = v383;
																break 'b71;
															}
														} else {
															v338 = v383;
															break 'b71;
														}
													} else {
														v338 = v383;
														break 'b71;
													}
												}
											} else {
												v338 = v274;
												break 'b71;
											}
										} else {
											v338 = v274;
											break 'b71;
										}
									}
									'b93: {
										v339 = bic_r(v276, v149);
										v340 = v275;
										v341 = and_r(v339, v340);
										v342 = any(&v341);
										if v342 {
											(v403, v404) = (v341, splat(16u32 as u32));
											'l92: loop {
												'b122: {
													v405 = any(&v403);
													if v405 {
														v419 = clt_r(v404, mul_r(splat(2u32 as u32), v338));
														v420 = and_r(v403, v419);
														v421 = any(&v420);
														if v421 {
															v425 = bsl_r(v420, mul_r(v404, splat(2u32 as u32)), v404);
															v426 = bic_r(v420, v149);
															(v403, v404) = (v426, v425);
															continue 'l92;
														} else {
															break 'b122;
														}
													} else {
														break 'b122;
													}
												}
												'b154: {
													v407 = bic_r(v341, v149);
													v409 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v404));
													v410 = (words2(v409)[first(&v407) & 7] as u32);
													v412 = v410.wrapping_add(4u32).wrapping_add(160u32);
													v414 = (((base_on(&v407, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v415 = any(&v407);
													if v415 {
														if ((0u32 < v414)) {
															(v429, v430, v431, v432, v433, v434, v435, v436) = (v407, 0u32, splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v412 as u32));
															'l163: loop {
																'b189: {
																	v438 = (((base_on(&v429, (v156.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
																	v443 = (((base_on(&v429, (v156.wrapping_add(((v438.wrapping_add(4u32.wrapping_mul(v430)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v444 = bsl_r(v429, splat(v443 as u32), v431);
																	v445 = v443;
																	v447 = (((base_on(&v429, (v156.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
																	v452 = (((base_on(&v429, (v156.wrapping_add(((v447.wrapping_add(4u32.wrapping_mul(v445)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v453 = bsl_r(v429, splat(v452 as u32), v432);
																	v454 = v452;
																	v458 = (((base_on(&v429, (v156.wrapping_add(((v454.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v459 = any(&v429);
																	if v459 {
																		if ((1u32 < v458)) {
																			(v471, v472, v473, v474, v475, v476) = (v429, 1u32, v433, v434, v435, v436);
																			'l200: loop {
																				'b227: {
																					v477 = ie4386a9b7156c35c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v156, v165, v174, v430, v472);
																					if ((v477 == 0u32)) {
																						(v492, v493, v494, v495) = (v473, v474, v475, v476);
																						break 'b227;
																					} else {
																						v500 = i2eb60fbad263f2ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v156, v165, v174, v430, v472, v477);
																						if ((!v500)) {
																							(v492, v493, v494, v495) = (v473, v474, v475, v476);
																							break 'b227;
																						} else {
																							v504 = any(&v471);
																							if v504 {
																								'b262: {
																									v512 = (((v101.wrapping_add((((5u32.wrapping_add(((v477.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v513 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v87, v512);
																									v515 = (((v513.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v516 = (v515 == 810440018u32);
																									v517 = bsl_r(v471, splat(if v516 { u32::MAX } else { 0 }), v473);
																									v518 = v516;
																									if v518 {
																										v522 = (((v513.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v523 = bsl_r(v471, splat(v522 as u32), v474);
																										v527 = v523;
																										break 'b262;
																									} else {
																										v525 = bsl_r(v471, splat(0u32 as u32), v474);
																										v527 = v525;
																										break 'b262;
																									}
																								}
																								(v529, v530) = (v471, splat(16u32 as u32));
																								'l268: loop {
																									'b280: {
																										v531 = any(&v529);
																										if v531 {
																											v543 = clt_r(v530, mul_r(splat(2u32 as u32), v527));
																											v544 = and_r(v529, v543);
																											v545 = any(&v544);
																											if v545 {
																												v549 = bsl_r(v544, mul_r(v530, splat(2u32 as u32)), v530);
																												v550 = bic_r(v544, v149);
																												(v529, v530) = (v550, v549);
																												continue 'l268;
																											} else {
																												break 'b280;
																											}
																										} else {
																											break 'b280;
																										}
																									}
																									v533 = bic_r(v471, v149);
																									v535 = bsl_r(v533, add_r(v475, splat(1u32 as u32)), v475);
																									v539 = bsl_r(v533, add_r(v476, mul_r(splat(4u32 as u32), add_r(v530, v527))), v476);
																									(v492, v493, v494, v495) = (v517, v527, v535, v539);
																									break 'b227;
																								}
																							} else {
																								(v492, v493, v494, v495) = (v473, v474, v475, v476);
																								break 'b227;
																							}
																						}
																					}
																				}
																				v496 = bic_r(v471, v149);
																				v497 = any(&v496);
																				if v497 {
																					v553 = v472.wrapping_add(1u32);
																					if v497 {
																						if ((v553 < v458)) {
																							(v471, v472, v473, v474, v475, v476) = (v496, v553, v492, v493, v494, v495);
																							continue 'l200;
																						} else {
																							(v480, v481, v482, v483) = (v492, v493, v494, v495);
																							break 'b189;
																						}
																					} else {
																						(v480, v481, v482, v483) = (v492, v493, v494, v495);
																						break 'b189;
																					}
																				} else {
																					(v480, v481, v482, v483) = (v492, v493, v494, v495);
																					break 'b189;
																				}
																			}
																		} else {
																			(v480, v481, v482, v483) = (v433, v434, v435, v436);
																			break 'b189;
																		}
																	} else {
																		(v480, v481, v482, v483) = (v433, v434, v435, v436);
																		break 'b189;
																	}
																}
																v484 = bic_r(v429, v149);
																v485 = any(&v484);
																if v485 {
																	v561 = v430.wrapping_add(1u32);
																	if v485 {
																		if ((v561 < v414)) {
																			(v429, v430, v431, v432, v433, v434, v435, v436) = (v484, v561, v444, v453, v480, v481, v482, v483);
																			continue 'l163;
																		} else {
																			(v461, v462) = (v482, v483);
																			break 'b154;
																		}
																	} else {
																		(v461, v462) = (v482, v483);
																		break 'b154;
																	}
																} else {
																	(v461, v462) = (v482, v483);
																	break 'b154;
																}
															}
														} else {
															(v461, v462) = (splat(0u32 as u32), splat(v412 as u32));
															break 'b154;
														}
													} else {
														(v461, v462) = (splat(0u32 as u32), splat(v412 as u32));
														break 'b154;
													}
												}
												v463 = bic_r(v407, v149);
												v464 = any(&v463);
												if v464 {
													'b190: {
														v570 = cgt_r(v461, splat(8u32 as u32));
														v571 = and_r(v463, v570);
														v572 = any(&v571);
														if v572 {
															{ let a = [(v236.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v571); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
															v577 = v112.wrapping_add(360u64);
															(((v577 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
															v580 = orr_r(v149, v571);
															v583 = v580;
															break 'b190;
														} else {
															v583 = v149;
															break 'b190;
														}
													}
													v584 = bic_r(v463, v583);
													v585 = any(&v584);
													if v585 {
														v588 = (l64(cat_w(v462, R([vdupq_n_u32(0); 2])))[first(&v584) & 7] as u64);
														v589 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v584, v112, 15u32, v588);
														if ((!v589)) {
															v593 = orr_r(v583, v584);
															v400 = v593;
															break 'b93;
														} else {
															if v585 {
																v596 = (((v181 as u64)) as *const u32).read_unaligned();
																v597 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v584, v87, v596);
																(v600, v601) = (v584, 0u32);
																'l245: loop {
																	'b265: {
																		v602 = any(&v600);
																		if v602 {
																			v616 = clt_r(splat(v601 as u32), v404);
																			v617 = and_r(v600, v616);
																			v618 = any(&v617);
																			if v618 {
																				(((v597.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v601)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																				v626 = bic_r(v617, v583);
																				v627 = any(&v626);
																				if v627 {
																					v630 = v601.wrapping_add(1u32);
																					(v600, v601) = (v626, v630);
																					continue 'l245;
																				} else {
																					break 'b265;
																				}
																			} else {
																				break 'b265;
																			}
																		} else {
																			break 'b265;
																		}
																	}
																	'b277: {
																		v604 = bic_r(v584, v583);
																		if any(&v604) { (((v597.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v404)[last(&v604)] as u32)); }
																		v607 = (words2(v409)[first(&v604) & 7] as u32);
																		if any(&v604) { (((v597.wrapping_add(((v607 as u64))) as u64)) as *mut u32).write_unaligned((words2(v461)[last(&v604)] as u32)); }
																		v612 = v607.wrapping_add(4u32).wrapping_add(160u32);
																		v613 = any(&v604);
																		if v613 {
																			if ((0u32 < v414)) {
																				(v633, v634, v635, v636, v637, v638, v639, v640, v641) = (v604, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v612 as u32));
																				'l281: loop {
																					'b288: {
																						v643 = (((base_on(&v633, (v156.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
																						v648 = (((base_on(&v633, (v156.wrapping_add(((v643.wrapping_add(4u32.wrapping_mul(v634)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v649 = bsl_r(v633, splat(v648 as u32), v635);
																						v650 = v648;
																						v652 = (((base_on(&v633, (v156.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
																						v657 = (((base_on(&v633, (v156.wrapping_add(((v652.wrapping_add(4u32.wrapping_mul(v650)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v658 = bsl_r(v633, splat(v657 as u32), v636);
																						v659 = v657;
																						v663 = (((base_on(&v633, (v156.wrapping_add(((v659.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v664 = any(&v633);
																						if v664 {
																							if ((1u32 < v663)) {
																								(v674, v675, v676, v677, v678, v679, v680) = (v633, 1u32, v637, v638, v639, v640, v641);
																								'l289: loop {
																									'b296: {
																										v681 = ie4386a9b7156c35c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v156, v165, v174, v634, v675);
																										if ((v681 == 0u32)) {
																											(v697, v698, v699, v700, v701) = (v676, v677, v678, v679, v680);
																											break 'b296;
																										} else {
																											v706 = i2eb60fbad263f2ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v156, v165, v174, v634, v675, v681);
																											if ((!v706)) {
																												(v697, v698, v699, v700, v701) = (v676, v677, v678, v679, v680);
																												break 'b296;
																											} else {
																												v710 = any(&v674);
																												if v710 {
																													'b311: {
																														v712 = v681.wrapping_sub(1u32);
																														v713 = (v712 & 255u32);
																														v714 = bsl_r(v674, v409, v676);
																														v715 = (words2(v714)[first(&v674) & 7] as u32);
																														v716 = v715.wrapping_add(4u32);
																														v718 = add_r(splat(v716 as u32), mul_r(splat(20u32 as u32), v677));
																														v723 = (((v101.wrapping_add((((5u32.wrapping_add(v713) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v724 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v87, v723);
																														v726 = (((v724.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v727 = (v726 == 810440018u32);
																														v728 = bsl_r(v674, splat(if v727 { u32::MAX } else { 0 }), v678);
																														v729 = v727;
																														if v729 {
																															v733 = (((v724.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																															v734 = bsl_r(v674, splat(v733 as u32), v679);
																															v738 = v734;
																															break 'b311;
																														} else {
																															v736 = bsl_r(v674, splat(0u32 as u32), v679);
																															v738 = v736;
																															break 'b311;
																														}
																													}
																													(v740, v741) = (v674, splat(16u32 as u32));
																													'l312: loop {
																														'b317: {
																															v742 = any(&v740);
																															if v742 {
																																v771 = clt_r(v741, mul_r(splat(2u32 as u32), v738));
																																v772 = and_r(v740, v771);
																																v773 = any(&v772);
																																if v773 {
																																	v777 = bsl_r(v772, mul_r(v741, splat(2u32 as u32)), v741);
																																	v778 = bic_r(v772, v583);
																																	(v740, v741) = (v778, v777);
																																	continue 'l312;
																																} else {
																																	break 'b317;
																																}
																															} else {
																																break 'b317;
																															}
																														}
																														v744 = bic_r(v674, v583);
																														v745 = add_r(v718, splat(0u32 as u32));
																														{ let i = words2(v745); stj_u32(v744, splat(v713 as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v749 = add_r(v718, splat(4u32 as u32));
																														v751 = add64(splat64(v597 as u64), cat_w(v749, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v749); stj_u32(v744, splat(v712.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v754 = add_r(v718, splat(8u32 as u32));
																														{ let i = words2(v754); stj_u32(v744, v741, |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v758 = add_r(v718, splat(12u32 as u32));
																														{ let i = words2(v758); stj_u32(v744, v680, |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v762 = add_r(v718, splat(16u32 as u32));
																														v764 = add64(splat64(v597 as u64), cat_w(v762, R([vdupq_n_u32(0); 2])));
																														{ let i = words2(v762); stj_u32(v744, add_r(v680, mul_r(splat(4u32 as u32), v741)), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v781, v782) = (v744, 0u32);
																														'l318: loop {
																															'b323: {
																																v783 = any(&v781);
																																if v783 {
																																	v794 = clt_r(splat(v782 as u32), v741);
																																	v795 = and_r(v781, v794);
																																	v796 = any(&v795);
																																	if v796 {
																																		v799 = 4u32.wrapping_mul(v782);
																																		v800 = add_r(v680, splat(v799 as u32));
																																		{ let i = words2(v800); stj_u32(v795, splat(0u32 as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v804 = bic_r(v795, v583);
																																		v805 = any(&v804);
																																		if v805 {
																																			v808 = v782.wrapping_add(1u32);
																																			(v781, v782) = (v804, v808);
																																			continue 'l318;
																																		} else {
																																			break 'b323;
																																		}
																																	} else {
																																		break 'b323;
																																	}
																																} else {
																																	break 'b323;
																																}
																															}
																															v785 = bic_r(v744, v583);
																															v789 = bsl_r(v785, add_r(v680, mul_r(splat(4u32 as u32), add_r(v741, v738))), v680);
																															v791 = bsl_r(v785, add_r(v677, splat(1u32 as u32)), v677);
																															(v697, v698, v699, v700, v701) = (v714, v791, v728, v738, v789);
																															break 'b296;
																														}
																													}
																												} else {
																													(v697, v698, v699, v700, v701) = (v676, v677, v678, v679, v680);
																													break 'b296;
																												}
																											}
																										}
																									}
																									v702 = bic_r(v674, v583);
																									v703 = any(&v702);
																									if v703 {
																										v811 = v675.wrapping_add(1u32);
																										if v703 {
																											if ((v811 < v663)) {
																												(v674, v675, v676, v677, v678, v679, v680) = (v702, v811, v697, v698, v699, v700, v701);
																												continue 'l289;
																											} else {
																												(v684, v685, v686, v687, v688) = (v697, v698, v699, v700, v701);
																												break 'b288;
																											}
																										} else {
																											(v684, v685, v686, v687, v688) = (v697, v698, v699, v700, v701);
																											break 'b288;
																										}
																									} else {
																										(v684, v685, v686, v687, v688) = (v697, v698, v699, v700, v701);
																										break 'b288;
																									}
																								}
																							} else {
																								(v684, v685, v686, v687, v688) = (v637, v638, v639, v640, v641);
																								break 'b288;
																							}
																						} else {
																							(v684, v685, v686, v687, v688) = (v637, v638, v639, v640, v641);
																							break 'b288;
																						}
																					}
																					v689 = bic_r(v633, v583);
																					v690 = any(&v689);
																					if v690 {
																						v819 = v634.wrapping_add(1u32);
																						if v690 {
																							if ((v819 < v414)) {
																								(v633, v634, v635, v636, v637, v638, v639, v640, v641) = (v689, v819, v649, v658, v684, v685, v686, v687, v688);
																								continue 'l281;
																							} else {
																								break 'b277;
																							}
																						} else {
																							break 'b277;
																						}
																					} else {
																						break 'b277;
																					}
																				}
																			} else {
																				break 'b277;
																			}
																		} else {
																			break 'b277;
																		}
																	}
																	v666 = bic_r(v604, v583);
																	v667 = any(&v666);
																	if v667 {
																		(((v242 as u64)) as *mut u32).write_unaligned((words2(v404)[last(&v666)] as u32));
																		v400 = v583;
																		break 'b93;
																	} else {
																		v400 = v583;
																		break 'b93;
																	}
																}
															} else {
																v400 = v583;
																break 'b93;
															}
														}
													} else {
														v400 = v583;
														break 'b93;
													}
												} else {
													v400 = v149;
													break 'b93;
												}
											}
										} else {
											v400 = v149;
											break 'b93;
										}
									}
									v401 = bic_r(v339, v400);
									(v249, v250) = (v401, v400);
									break 'b39;
								} else {
									(v249, v250) = (v276, v149);
									break 'b39;
								}
							} else {
								(v249, v250) = (v150, v149);
								break 'b39;
							}
						} else {
							(v249, v250) = (v150, v149);
							break 'b39;
						}
					}
					v251 = any(&v249);
					if v251 {
						'b55: {
							if v251 {
								(v832, v833, v834, v835) = (v249, 0u32, splat(v54 as u32), splat64(0u64 as u64));
								'l54: loop {
									'b74: {
										v836 = any(&v832);
										if v836 {
											if ((0u32 < v176)) {
												(v844, v845, v846) = (v832, 0u32, splat(0u32 as u32));
												'l82: loop {
													'b107: {
														v847 = i0960be31a43ad401(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v844, v87, v156, v159, v162, v165, v177, v168, v171, v845, v172, v174);
														v848 = cne_r(v847, splat(4294967295u32 as u32));
														v849 = v848;
														v850 = and_r(v844, v849);
														v851 = any(&v850);
														if v851 {
															v867 = ie7aa40187026ea8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v850, v156, v165, v168, v845, v172);
															v869 = bsl_r(v850, splat(if ((v867 == v833)) { u32::MAX } else { 0 }), v848);
															v872 = v869;
															break 'b107;
														} else {
															v872 = v848;
															break 'b107;
														}
													}
													'b137: {
														v873 = v872;
														v874 = and_r(v844, v873);
														v875 = any(&v874);
														if v875 {
															v877 = (words2(v847)[first(&v874) & 7] as u32);
															v878 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, v171, v877);
															v880 = bsl_r(v874, add_r(v846, splat(v878 as u32)), v846);
															v883 = v880;
															break 'b137;
														} else {
															v883 = v846;
															break 'b137;
														}
													}
													v884 = bic_r(v844, v250);
													v885 = any(&v884);
													if v885 {
														v887 = v845.wrapping_add(1u32);
														if v885 {
															if ((v887 < v176)) {
																(v844, v845, v846) = (v884, v887, v883);
																continue 'l82;
															} else {
																v853 = v883;
																break 'b74;
															}
														} else {
															v853 = v883;
															break 'b74;
														}
													} else {
														v853 = v883;
														break 'b74;
													}
												}
											} else {
												v853 = splat(0u32 as u32);
												break 'b74;
											}
										} else {
											v853 = splat(0u32 as u32);
											break 'b74;
										}
									}
									'b98: {
										v854 = bic_r(v832, v250);
										v856 = ceq_r(v853, splat(0u32 as u32));
										v857 = and_r(v854, v856);
										v858 = bic_r(v854, v857);
										v859 = bic_r(v858, v250);
										v860 = any(&v859);
										if v860 {
											v899 = (((v101.wrapping_add((((5u32.wrapping_add(v833) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v900 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, v87, v899);
											v901 = (words2(v853)[first(&v859) & 7] as u32);
											v902 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, v900, v901);
											v904 = ceq_r(v902, splat(4294967295u32 as u32));
											v905 = and_r(v859, v904);
											v906 = bic_r(v859, v904);
											v908 = bsl_r(v906, v902, bsl_r(v905, splat(268435455u32 as u32), v834));
											if v860 {
												if ((0u32 < v176)) {
													(v915, v916, v917, v918) = (v859, 0u32, v908, v835);
													'l125: loop {
														'b157: {
															v919 = i0960be31a43ad401(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v87, v156, v159, v162, v165, v177, v168, v171, v916, v172, v174);
															v920 = ceq_r(v919, splat(4294967295u32 as u32));
															v921 = v920;
															v922 = bic_r(v915, v921);
															v923 = any(&v922);
															if v923 {
																v930 = ie7aa40187026ea8c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v922, v156, v165, v168, v916, v172);
																v932 = bsl_r(v922, splat(if ((v930 != v833)) { u32::MAX } else { 0 }), v920);
																v935 = v932;
																break 'b157;
															} else {
																v935 = v920;
																break 'b157;
															}
														}
														'b181: {
															v936 = v935;
															v937 = bic_r(v915, v936);
															v938 = any(&v937);
															if v938 {
																v940 = (words2(v919)[first(&v937) & 7] as u32);
																v941 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v937, v171, v940);
																v943 = bsl_r(v937, splat(if ((v941 == 0u32)) { u32::MAX } else { 0 }), v935);
																v946 = v943;
																break 'b181;
															} else {
																v946 = v935;
																break 'b181;
															}
														}
														'b207: {
															v947 = v946;
															v948 = and_r(v915, v947);
															v949 = bic_r(v915, v948);
															v950 = bic_r(v949, v250);
															v951 = any(&v950);
															if v951 {
																v956 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v919), splat(3u32 as u32))));
																{ let i = words2(v956); stj_u32(v950, v917, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v961 = cne_r(v917, splat(268435455u32 as u32));
																v962 = and_r(v950, v961);
																v963 = any(&v962);
																if v963 {
																	v971 = (words2(v919)[first(&v962) & 7] as u32);
																	v972 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v962, v171, v971);
																	v974 = bsl_r(v962, add_r(v917, splat(v972 as u32)), v917);
																	v975 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v962, v171, v971);
																	v978 = bsl_w(v962, add64(v918, splat64(((v975 as u64)) as u64)), v918);
																	(v966, v967) = (v974, v978);
																	break 'b207;
																} else {
																	(v966, v967) = (v917, v918);
																	break 'b207;
																}
															} else {
																(v966, v967) = (v917, v918);
																break 'b207;
															}
														}
														v968 = bic_r(v915, v250);
														v969 = any(&v968);
														if v969 {
															v981 = v916.wrapping_add(1u32);
															if v969 {
																if ((v981 < v176)) {
																	(v915, v916, v917, v918) = (v968, v981, v966, v967);
																	continue 'l125;
																} else {
																	(v911, v912) = (v908, v967);
																	break 'b98;
																}
															} else {
																(v911, v912) = (v908, v967);
																break 'b98;
															}
														} else {
															(v911, v912) = (v908, v967);
															break 'b98;
														}
													}
												} else {
													(v911, v912) = (v908, v835);
													break 'b98;
												}
											} else {
												(v911, v912) = (v908, v835);
												break 'b98;
											}
										} else {
											(v911, v912) = (v834, v835);
											break 'b98;
										}
									}
									v913 = any(&v854);
									if v913 {
										v989 = v833.wrapping_add(1u32);
										if v913 {
											if ((v989 < 8u32)) {
												(v832, v833, v834, v835) = (v854, v989, v911, v912);
												continue 'l54;
											} else {
												v838 = v912;
												break 'b55;
											}
										} else {
											v838 = v912;
											break 'b55;
										}
									} else {
										v838 = v912;
										break 'b55;
									}
								}
							} else {
								v838 = splat64(0u64 as u64);
								break 'b55;
							}
						}
						v839 = bic_r(v249, v250);
						v840 = any(&v839);
						if v840 {
							'b87: {
								if v840 {
									if ((0u32 < v176)) {
										(v999, v1000, v1001, v1002, v1003) = (v839, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
										'l99: loop {
											'b128: {
												v1004 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v999, v156, v165, v168, v1000, v172, v174);
												if ((v1004 == 4294967295u32)) {
													(v1016, v1017, v1018) = (v1001, v1002, v1003);
													break 'b128;
												} else {
													v1023 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v999, v156, v165, v168, v1000, v172);
													if ((!v1023)) {
														(v1016, v1017, v1018) = (v1001, v1002, v1003);
														break 'b128;
													} else {
														v1027 = any(&v999);
														if v1027 {
															v1030 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v1031 = bsl_r(v999, splat(v1030 as u32), v1001);
															v1036 = bsl_r(v999, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1031, splat(v1000 as u32)), splat(3u32 as u32)))), v1002);
															v1038 = add64(splat64(v168 as u64), cat_w(v1036, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v1036); stj_u32(v999, orr_r(splat(1610612736u32 as u32), v1003), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1042 = bsl_r(v999, add_r(v1003, splat(1u32 as u32)), v1003);
															(v1016, v1017, v1018) = (v1031, v1036, v1042);
															break 'b128;
														} else {
															(v1016, v1017, v1018) = (v1001, v1002, v1003);
															break 'b128;
														}
													}
												}
											}
											v1019 = bic_r(v999, v250);
											v1020 = any(&v1019);
											if v1020 {
												v1045 = v1000.wrapping_add(1u32);
												if v1020 {
													if ((v1045 < v176)) {
														(v999, v1000, v1001, v1002, v1003) = (v1019, v1045, v1016, v1017, v1018);
														continue 'l99;
													} else {
														v1007 = v1018;
														break 'b87;
													}
												} else {
													v1007 = v1018;
													break 'b87;
												}
											} else {
												v1007 = v1018;
												break 'b87;
											}
										}
									} else {
										v1007 = splat(v200 as u32);
										break 'b87;
									}
								} else {
									v1007 = splat(v200 as u32);
									break 'b87;
								}
							}
							v1008 = bic_r(v839, v250);
							v1009 = any(&v1008);
							if v1009 {
								'b132: {
									(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v1007)[last(&v1008)] as u32));
									if v1009 {
										(v1057, v1058, v1059, v1060, v1061, v1062) = (v1008, 0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v838);
										'l131: loop {
											'b162: {
												v1063 = any(&v1057);
												if v1063 {
													if ((0u32 < v176)) {
														(v1071, v1072, v1073) = (v1057, 0u32, splat(0u32 as u32));
														'l172: loop {
															'b195: {
																v1074 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1071, v156, v165, v168, v1072, v172, v174);
																if ((v1074 == v1058)) {
																	v1091 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1071, v156, v165, v168, v1072, v172);
																	if ((!v1091)) {
																		v1096 = bsl_r(v1071, add_r(v1073, splat(1u32 as u32)), v1073);
																		v1099 = v1096;
																		break 'b195;
																	} else {
																		v1099 = v1073;
																		break 'b195;
																	}
																} else {
																	v1099 = v1073;
																	break 'b195;
																}
															}
															v1100 = bic_r(v1071, v250);
															v1101 = any(&v1100);
															if v1101 {
																v1103 = v1072.wrapping_add(1u32);
																if v1101 {
																	if ((v1103 < v176)) {
																		(v1071, v1072, v1073) = (v1100, v1103, v1099);
																		continue 'l172;
																	} else {
																		v1077 = v1099;
																		break 'b162;
																	}
																} else {
																	v1077 = v1099;
																	break 'b162;
																}
															} else {
																v1077 = v1099;
																break 'b162;
															}
														}
													} else {
														v1077 = splat(0u32 as u32);
														break 'b162;
													}
												} else {
													v1077 = splat(0u32 as u32);
													break 'b162;
												}
											}
											'b186: {
												v1078 = bic_r(v1057, v250);
												v1080 = ceq_r(v1077, splat(0u32 as u32));
												v1081 = and_r(v1078, v1080);
												v1082 = bic_r(v1078, v1081);
												v1083 = bic_r(v1082, v250);
												v1084 = any(&v1083);
												if v1084 {
													v1115 = (((v101.wrapping_add((((5u32.wrapping_add(v1058) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v1116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v87, v1115);
													v1117 = (words2(v1077)[first(&v1083) & 7] as u32);
													v1118 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v1116, v1117);
													v1120 = ceq_r(v1118, splat(4294967295u32 as u32));
													v1121 = and_r(v1083, v1120);
													v1122 = bic_r(v1083, v1120);
													v1124 = bsl_r(v1122, v1118, bsl_r(v1121, splat(268435455u32 as u32), v1059));
													if v1084 {
														if ((0u32 < v176)) {
															(v1133, v1134, v1135, v1136, v1137, v1138) = (v1083, 0u32, v1060, v1061, v1124, v1062);
															'l210: loop {
																'b238: {
																	v1139 = ib004d0995e6bc186(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1133, v156, v165, v168, v1134, v172, v174);
																	if ((v1139 != v1058)) {
																		(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																		break 'b238;
																	} else {
																		v1155 = iae43c16c195c2de3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1133, v156, v165, v168, v1134, v172);
																		if v1155 {
																			(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																			break 'b238;
																		} else {
																			v1158 = any(&v1133);
																			if v1158 {
																				v1161 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1162 = bsl_r(v1133, splat(v1161 as u32), v1135);
																				v1167 = bsl_r(v1133, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1162, splat(v1134 as u32)), splat(3u32 as u32)))), v1136);
																				v1169 = add64(splat64(v168 as u64), cat_w(v1167, R([vdupq_n_u32(0); 2])));
																				{ let i = words2(v1167); stj_u32(v1133, orr_r(splat(1610612736u32 as u32), v1137), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1173 = cne_r(v1137, splat(268435455u32 as u32));
																				v1174 = and_r(v1133, v1173);
																				v1176 = bsl_r(v1174, add_r(v1137, splat(1u32 as u32)), v1137);
																				v1178 = bsl_w(v1174, add64(v1138, splat64(1u64 as u64)), v1138);
																				(v1147, v1148, v1149, v1150) = (v1162, v1167, v1176, v1178);
																				break 'b238;
																			} else {
																				(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																				break 'b238;
																			}
																		}
																	}
																}
																v1151 = bic_r(v1133, v250);
																v1152 = any(&v1151);
																if v1152 {
																	v1181 = v1134.wrapping_add(1u32);
																	if v1152 {
																		if ((v1181 < v176)) {
																			(v1133, v1134, v1135, v1136, v1137, v1138) = (v1151, v1181, v1147, v1148, v1149, v1150);
																			continue 'l210;
																		} else {
																			(v1127, v1128, v1129, v1130) = (v1124, v1147, v1148, v1150);
																			break 'b186;
																		}
																	} else {
																		(v1127, v1128, v1129, v1130) = (v1124, v1147, v1148, v1150);
																		break 'b186;
																	}
																} else {
																	(v1127, v1128, v1129, v1130) = (v1124, v1147, v1148, v1150);
																	break 'b186;
																}
															}
														} else {
															(v1127, v1128, v1129, v1130) = (v1124, v1060, v1061, v1062);
															break 'b186;
														}
													} else {
														(v1127, v1128, v1129, v1130) = (v1124, v1060, v1061, v1062);
														break 'b186;
													}
												} else {
													(v1127, v1128, v1129, v1130) = (v1059, v1060, v1061, v1062);
													break 'b186;
												}
											}
											v1131 = any(&v1078);
											if v1131 {
												v1189 = v1058.wrapping_add(1u32);
												if v1131 {
													if ((v1189 < 8u32)) {
														(v1057, v1058, v1059, v1060, v1061, v1062) = (v1078, v1189, v1127, v1128, v1129, v1130);
														continue 'l131;
													} else {
														v1065 = v1130;
														break 'b132;
													}
												} else {
													v1065 = v1130;
													break 'b132;
												}
											} else {
												v1065 = v1130;
												break 'b132;
											}
										}
									} else {
										v1065 = v838;
										break 'b132;
									}
								}
								v1066 = bic_r(v1008, v250);
								v1067 = any(&v1066);
								if v1067 {
									v1197 = v236.wrapping_add(344u64);
									v1198 = (((v1197 as u64)) as *const u64).read_unaligned();
									(((v1197 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1198 as u64), v1065))[last(&v1066)] as u64));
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn ifd938e66064df2fa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: i64;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i6d81a54d447e5a6a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = (((v16 as i64)) as u32);
			v19 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = (cx.fp as u64).wrapping_add(14592);
			i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = (cx.fp as u64).wrapping_add(26624);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
			v24 = ic6243a023465a9f7(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, a5);
			i22399b802ce3fb06(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
						continue 'l3;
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
}

/// `claim`, called.
pub(super) unsafe fn ifdd4f685f4fa5cfb(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v8);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v19, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v19, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v19, v35, v18);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v40, v38);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `drop_part`, called.
pub(super) unsafe fn ifdea81e0e2be2b2b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: u64, a4: R<2>, a5: i32) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v20: i64;
	let mut v21: bool;
	let mut v23: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: bool;
	let mut v61: bool;
	let mut v47: u32;
	let mut v79: R<2>;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v130: R<4>;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v107: u64;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v173: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v200: R<2>;
	let mut v201: u32;
	let mut v202: bool;
	let mut v198: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v204: R<2>;
	let mut v206: u64;
	let mut v207: R<2>;
	let mut v230: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v21 = (0u32 < a1);
		if v21 {
			v23 = 0u32;
			'l3: loop {
				v24 = fla((cx.fp as u64).wrapping_add(18944), 8);
				v25 = (v23 as u64);
				v27 = a0.wrapping_add(v25.wrapping_mul(80u64));
				v28 = fla((cx.fp as u64).wrapping_add(19200), 8);
				id20b95b1e6f18436(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v27, a2);
				v30 = fla((cx.fp as u64).wrapping_add(23552), 8);
				cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
				cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
				v33 = fla((cx.fp as u64).wrapping_add(1536), 260);
				v34 = v25.wrapping_mul(4u64);
				v35 = add64(v33, splat64(v34 as u64));
				v36 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let i = words2(iota(0)); stj_u32(v3, v36, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v38 = fla((cx.fp as u64).wrapping_add(9984), 260);
				v39 = add64(v38, splat64(v34 as u64));
				v40 = fla((cx.fp as u64).wrapping_add(18948), 8);
				v41 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let i = words2(iota(0)); stj_u32(v3, v41, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v34 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v43 = any(&v3);
				if v43 {
					v47 = v23.wrapping_add(1u32);
					if v43 {
						if ((v47 < a1)) {
							v23 = v47;
							continue 'l3;
						} else {
							(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
							break 'b4;
						}
					} else {
						(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
						break 'b4;
					}
				} else {
					(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
					break 'b4;
				}
			}
		} else {
			(v55, v56, v57, v58, v59, v60) = (v3, v12, splat(0u32 as u32), splat(v11 as u32), splat64(v20 as u64), splat64(v20 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v61 = any(&v55);
			if v61 {
				if v21 {
					(v63, v64, v65) = (v55, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v66 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v67 = (v64 as u64);
							v68 = v67.wrapping_mul(4u64);
							v69 = add64(v66, splat64(v68 as u64));
							v70 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
							v71 = fla((cx.fp as u64).wrapping_add(9984), 260);
							v73 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
							v74 = clt_r(v70, v73);
							v75 = v74;
							v76 = and_r(v63, v75);
							v77 = any(&v76);
							if v77 {
								'b32: {
									v93 = ceq_r(v65, splat(4294967295u32 as u32));
									v94 = v93;
									v95 = bic_r(v76, v94);
									v96 = any(&v95);
									if v96 {
										v107 = a0.wrapping_add(v67.wrapping_mul(80u64));
										v108 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v68 as u64))) as *const u8, iota(0), 260);
										v109 = cat_w(v65, R([vdupq_n_u32(0); 2]));
										v111 = add64(splat64(a0 as u64), mul64(v109, splat64(80u64 as u64)));
										v114 = lda_u32(add64(v66, mul64(v109, splat64(4u64 as u64))), v95);
										v115 = i9af3ff89ec739d9d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v95, splat64(v107 as u64), v108, v111, v114);
										v116 = bsl_r(v95, v115, v93);
										v119 = v116;
										break 'b32;
									} else {
										v119 = v93;
										break 'b32;
									}
								}
								v120 = bsl_r(v76, v119, v74);
								v99 = v120;
								break 'b26;
							} else {
								v99 = v74;
								break 'b26;
							}
						}
						v100 = v99;
						v101 = and_r(v63, v100);
						v102 = bsl_r(v101, splat(v64 as u32), v65);
						v103 = bic_r(v63, v56);
						v104 = any(&v103);
						if v104 {
							v122 = v64.wrapping_add(1u32);
							if v104 {
								if ((v122 < a1)) {
									(v63, v64, v65) = (v103, v122, v102);
									continue 'l16;
								} else {
									v79 = v102;
									break 'b13;
								}
							} else {
								v79 = v102;
								break 'b13;
							}
						} else {
							v79 = v102;
							break 'b13;
						}
					}
				} else {
					v79 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v80 = bic_r(v55, v56);
			v82 = ceq_r(v79, splat(4294967295u32 as u32));
			v83 = and_r(v80, v82);
			v84 = bsl_r(v83, v57, v58);
			v85 = orr_r(v56, v83);
			v86 = bic_r(v80, v85);
			v87 = any(&v86);
			if v87 {
				'b29: {
					v130 = fla((cx.fp as u64).wrapping_add(1536), 260);
					v131 = cat_w(v79, R([vdupq_n_u32(0); 2]));
					v133 = add64(v130, mul64(v131, splat64(4u64 as u64)));
					v134 = lda_u32(v133, v86);
					sta_u32(v133, v86, add_r(v134, splat(1u32 as u32)));
					v138 = add64(splat64(a0 as u64), mul64(v131, splat64(80u64 as u64)));
					v140 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v86, v79), 80), R([vdupq_n_u32(0); 2]));
					v141 = v140;
					v142 = and_r(v86, v141);
					v143 = any(&v142);
					if v143 {
						'b35: {
							v152 = fla((cx.fp as u64).wrapping_add(19968), 80);
							cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v79, 80), &v142, 80);
							v154 = fla((cx.fp as u64).wrapping_add(20028), 80);
							v155 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v157 = ceq_r(v155, splat(4294967295u32 as u32));
							v158 = and_r(v142, v157);
							v159 = bic_r(v142, v157);
							v160 = bsl_w(v158, splat64((0i64 as i64) as u64), v59);
							v161 = any(&v159);
							if v161 {
								v173 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v174 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v159, v152, v134, v173);
								v175 = bsl_w(v159, v174, v160);
								v178 = v175;
								break 'b35;
							} else {
								v178 = v160;
								break 'b35;
							}
						}
						v179 = bsl_w(v142, v178, v60);
						v181 = bsl_r(v142, ne64(v179, a2), v140);
						(v164, v165, v166) = (v181, v178, v179);
						break 'b29;
					} else {
						(v164, v165, v166) = (v140, v59, v60);
						break 'b29;
					}
				}
				v167 = v164;
				v168 = and_r(v86, v167);
				v169 = bic_r(v86, v168);
				v170 = bic_r(v169, v85);
				v171 = any(&v170);
				if v171 {
					v183 = ie86b62fcf3613887(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v170, a0, v79, a2, v134);
					v184 = v183;
					v185 = and_r(v170, v184);
					v186 = orr_r(v168, v185);
					v187 = bic_r(v170, v186);
					v188 = bic_r(v187, v85);
					v189 = any(&v188);
					if v189 {
						'b47: {
							if ((a3 != 0u64)) {
								(v200, v201) = (v188, 0u32);
								'l46: loop {
									'b52: {
										v202 = any(&v200);
										if v202 {
											v216 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v200, v79), 80);
											v218 = clt_r(splat(v201 as u32), v216);
											v219 = and_r(v200, v218);
											v220 = any(&v219);
											if v220 {
												v223 = add_r(a4, v57);
												v224 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, v138, v134, splat(v201 as u32));
												i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v219, a3, v223, v201, v224);
												v226 = bic_r(v219, v85);
												v227 = any(&v226);
												if v227 {
													v230 = v201.wrapping_add(1u32);
													(v200, v201) = (v226, v230);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v204 = add_r(a4, v57);
									v206 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v207 = mul_r(splat(4u32 as u32), v204);
									{ let i = words2(v207); stj_u32(v188, splat(a5 as u32), |j| ((0u64.wrapping_add((v206 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i1766998323a8b9e9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v188, a3, v204, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v198 = bsl_r(v188, add_r(v57, splat(1u32 as u32)), v57);
						(v146, v147, v148) = (v198, v165, v166);
						break 'b23;
					} else {
						(v146, v147, v148) = (v57, v165, v166);
						break 'b23;
					}
				} else {
					(v146, v147, v148) = (v57, v165, v166);
					break 'b23;
				}
			} else {
				(v146, v147, v148) = (v57, v59, v60);
				break 'b23;
			}
		}
		v149 = bic_r(v55, v85);
		v150 = any(&v149);
		if v150 {
			(v55, v56, v57, v58, v59, v60) = (v149, v85, v146, v84, v147, v148);
			continue 'l4;
		} else {
			return v84;
		}
	}
}

/// `clif_f16_end_stated`, called.
#[inline]
pub(super) unsafe fn ife151b3907863f79(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: R<4>;
	v0 = k;
	v6 = ie7f4a2338500567f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v7 = i015fb575fe7847bb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, 2u32, a3);
	return add_r(v6, (lo::<2, 4>(v7)));
}

/// `phase_enc`, called.
pub(super) unsafe fn ife3444b111da2122(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v21: i64;
	let mut v28: u64;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<4>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: i64;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v151: u64;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v172: bool;
	let mut v158: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v174: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v206: bool;
	let mut v341: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v250: R<4>;
	let mut v251: u64;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v308: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v318: R<4>;
	let mut v320: R<4>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v349: R<4>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v361: R<2>;
	let mut v363: R<4>;
	let mut v364: R<4>;
	let mut v365: u64;
	let mut v366: u64;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v377: R<2>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v384: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v391: R<2>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v398: R<2>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v403: R<4>;
	let mut v405: R<2>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: u64;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v331: u32;
	let mut v334: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v429: u32;
	v6 = k;
	v10 = 0u32;
	v21 = 0i64;
	v28 = 0u64;
	v37 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v39 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v41 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v42 = a0.wrapping_add(240u64);
	v43 = (((v42 as u64)) as *const u64).read_unaligned();
	v44 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v37 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v45 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(splat(v37 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v46 = id438824751a49d32(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v42, v39, v44);
	v48 = ceq_r(v46, splat(0u32 as u32));
	v49 = and_r(v6, v48);
	v50 = bic_r(v6, v49);
	v51 = any(&v50);
	if v51 {
		'b5: {
			v53 = fla((cx.fp as u64).wrapping_add(12288), 32);
			if ((v41 == 2u32)) {
				v58 = R(core::array::from_fn(|r| vshlq_u32(mul_r(v45, splat(128u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v61 = v58;
				break 'b5;
			} else {
				v61 = splat(0u32 as u32);
				break 'b5;
			}
		}
		'b8: {
			v62 = fla((cx.fp as u64).wrapping_add(13312), 32);
			ie987a7bac582feaa(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, v42, v44, 0u32, v61);
			v64 = fla((cx.fp as u64).wrapping_add(41984), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v50, 32);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v50, 32);
			v68 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v70 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v72 = sub_r(mul_r(v45, splat(128u32 as u32)), v68);
			v73 = add_r(v72, splat(128u32 as u32));
			v75 = clt_r(v70, v73);
			v76 = bic_r(v50, v75);
			v77 = bsl_r(v76, v73, v70);
			v78 = ceq_r(v46, splat(6u32 as u32));
			v79 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, splat(0u32 as u32));
			v80 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, splat(0u32 as u32), v78);
			v81 = sub_r(v70, splat(1u32 as u32));
			v82 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, v81);
			v83 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v50, splat64(a0 as u64), v53, v81, v78);
			v84 = cgt_r(v72, splat(0u32 as u32));
			v85 = v84;
			v86 = and_r(v50, v85);
			v87 = bic_r(v50, v85);
			v88 = any(&v86);
			if v88 {
				v91 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v86, splat64(a0 as u64), v53, sub_r(v72, splat(1u32 as u32)));
				v94 = v91;
				break 'b8;
			} else {
				v94 = splat64(v21 as u64);
				break 'b8;
			}
		}
		'b11: {
			v95 = bsl_w(v87, splat64((0i64 as i64) as u64), v94);
			if v88 {
				v98 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v86, splat64(a0 as u64), v53, sub_r(v72, splat(1u32 as u32)), v78);
				v101 = v98;
				break 'b11;
			} else {
				v101 = splat64(v21 as u64);
				break 'b11;
			}
		}
		v102 = bsl_w(v87, splat64((0i64 as i64) as u64), v101);
		(v104, v105) = (v50, 0u32);
		'l12: loop {
			'b17: {
				v106 = any(&v104);
				if v106 {
					v109 = clt_r(splat(v105 as u32), v46);
					v110 = and_r(v104, v109);
					v111 = any(&v110);
					if v111 {
						v114 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v115 = (v105 as u64);
						v116 = v115.wrapping_mul(8u64);
						v117 = add64(v114, splat64(v116 as u64));
						v118 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v105, v79, v80);
						{ let i = words2(iota(0)); stj_u64(v110, v118, |j| (((cx.fp as u64).wrapping_add(15104).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v120 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v121 = add64(v120, splat64(v116 as u64));
						v122 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v116 as u64))) as *const u8, iota(0), 48);
						v123 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v105, v82, v83);
						v124 = ia594d4904cebeef4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v122, v123, v70);
						{ let i = words2(iota(0)); stj_u64(v110, v124, |j| (((cx.fp as u64).wrapping_add(16640).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v126 = fla((cx.fp as u64).wrapping_add(18176), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v129 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v130 = add64(v129, splat64(v116 as u64));
						v131 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words2(iota(0)); stj_u64(v110, splat64(v131 as u64), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v133 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v134 = add64(v133, splat64(v116 as u64));
						v135 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v110, v105, v95, v102);
						{ let i = words2(iota(0)); stj_u64(v110, v135, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v137 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v138 = add64(v137, splat64(v116 as u64));
						{ let i = words2(iota(0)); stj_u64(v110, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v141 = fla((cx.fp as u64).wrapping_add(25856), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v144 = fla((cx.fp as u64).wrapping_add(24320), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v147 = fla((cx.fp as u64).wrapping_add(27392), 48);
						{ let i = words2(iota(0)); stj_u64(v110, splat64(v131 as u64), |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v150 = fla((cx.fp as u64).wrapping_add(28928), 24);
						v151 = v115.wrapping_mul(4u64);
						{ let i = words2(iota(0)); stj_u32(v110, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v154 = bic_r(v110, v49);
						v155 = any(&v154);
						if v155 {
							v158 = v105.wrapping_add(1u32);
							(v104, v105) = (v154, v158);
							continue 'l12;
						} else {
							(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
							break 'b17;
						}
					} else {
						(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
						break 'b17;
					}
				} else {
					(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v50, v72, splat(if false { u32::MAX } else { 0 }), v84, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
					break 'b17;
				}
			}
			'l17: loop {
				'b24: {
					v172 = any(&v161);
					if v172 {
						v177 = clt_r(v162, v77);
						v178 = and_r(v161, v177);
						v179 = any(&v178);
						if v179 {
							v182 = i083d77c1c1463ae7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v178, a0, v53, v162);
							v183 = i08b62e79e326b39f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v178, a0, v53, v162, v78);
							v184 = v182;
							v187 = sub64(v184, v183);
							v188 = eor_r(v182, v183);
							v194 = bsl_r(v178, orr_r(v163, and_r(v78, lt64s(and_r(v188, eor_r(v182, v187)), splat64((0i64 as i64) as u64)))), v163);
							(v197, v198, v199, v200, v201, v202, v203, v204, v205) = (v178, 0u32, v165, v166, v167, v168, v169, v170, v171);
							'l25: loop {
								'b33: {
									v206 = any(&v197);
									if v206 {
										v220 = clt_r(splat(v198 as u32), v46);
										v221 = and_r(v197, v220);
										v222 = any(&v221);
										if v222 {
											v225 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v198, v182, v183);
											v226 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v227 = (v198 as u64);
											v228 = v227.wrapping_mul(8u64);
											v229 = add64(v226, splat64(v228 as u64));
											v230 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v232 = lt64s(v225, v230);
											v233 = and_r(v221, v232);
											v234 = bic_r(v221, v232);
											v235 = bsl_w(v233, v225, v199);
											v236 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v237 = bsl_w(v234, v236, v235);
											{ let i = words2(iota(0)); stj_u64(v221, v237, |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v239 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v240 = add64(v239, splat64(v228 as u64));
											v241 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v243 = lt64s(v241, v225);
											v244 = and_r(v221, v243);
											v245 = bic_r(v221, v243);
											v246 = bsl_w(v244, v225, v200);
											v247 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v248 = bsl_w(v245, v247, v246);
											{ let i = words2(iota(0)); stj_u64(v221, v248, |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v250 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v251 = v227.wrapping_mul(4u64);
											v252 = add64(v250, splat64(v251 as u64));
											v253 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v254 = v253;
											v255 = bic_r(v221, v254);
											v256 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v257 = add64(v256, splat64(v228 as u64));
											v258 = ld_u64(((cx.fp as u64).wrapping_add(21248).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v261 = orr_r(v253, ne64(v225, v258));
											v262 = and_r(v221, v261);
											v263 = bic_r(v221, v261);
											v265 = bsl_r(v263, splat(0u32 as u32), bsl_r(v262, splat(1u32 as u32), v201));
											v266 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v251 as u64))) as *const u8, iota(0), 24);
											{ let i = words2(iota(0)); stj_u32(v221, add_r(v266, v265), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v251 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v225, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v270 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v271 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v273 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v274 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v276 = ld_u64(((cx.fp as u64).wrapping_add(16640).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											v277 = fla((cx.fp as u64).wrapping_add(33792), 16);
											i4899ec5747c1e171(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v225, v273, v162, v276);
											v279 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v221, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v221, 16);
											v282 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v283 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v284 = add64(v283, splat64(v228 as u64));
											v285 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v285, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v287 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v288 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v289 = add64(v288, splat64(v228 as u64));
											v290 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v290, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v292 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v293 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v294 = add64(v293, splat64(v228 as u64));
											v295 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v295, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v297 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v298 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v299 = add64(v298, splat64(v228 as u64));
											v300 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v228 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v221, v300, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v302 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i77e9c29e3eb22874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v282, v270);
											v304 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v221, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v221, 16);
											v308 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v310 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v311 = bsl_w(v221, v308, v202);
											v312 = bsl_w(v221, v310, v203);
											v313 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i8e93ee3f396af2a4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v221, v292, v270);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v221, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v221, 16);
											v318 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v320 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v321 = bsl_w(v221, v318, v204);
											v322 = bsl_w(v221, v320, v205);
											{ let i = words2(iota(0)); stj_u64(v221, v311, |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v312, |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v321, |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v221, v322, |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v228 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v327 = bic_r(v221, v49);
											v328 = any(&v327);
											if v328 {
												v331 = v198.wrapping_add(1u32);
												(v197, v198, v199, v200, v201, v202, v203, v204, v205) = (v327, v331, v237, v248, v265, v311, v312, v321, v322);
												continue 'l25;
											} else {
												(v208, v209, v210, v211, v212, v213, v214) = (v237, v248, v265, v311, v312, v321, v322);
												break 'b33;
											}
										} else {
											(v208, v209, v210, v211, v212, v213, v214) = (v199, v200, v201, v202, v203, v204, v205);
											break 'b33;
										}
									} else {
										(v208, v209, v210, v211, v212, v213, v214) = (v199, v200, v201, v202, v203, v204, v205);
										break 'b33;
									}
								}
								v215 = bic_r(v178, v49);
								v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v164);
								v217 = any(&v215);
								if v217 {
									v334 = add_r(v162, splat(1u32 as u32));
									(v161, v162, v163, v164, v165, v166, v167, v168, v169, v170, v171) = (v215, v334, v194, v216, v208, v209, v210, v211, v212, v213, v214);
									continue 'l17;
								} else {
									v174 = v194;
									break 'b24;
								}
							}
						} else {
							v174 = v163;
							break 'b24;
						}
					} else {
						v174 = v163;
						break 'b24;
					}
				}
				(v337, v338, v339, v340) = (v50, 0u32, splat(v10 as u32), splat(v10 as u32));
				'l26: loop {
					v341 = any(&v337);
					if v341 {
						v344 = clt_r(splat(v338 as u32), v46);
						v345 = and_r(v337, v344);
						v346 = any(&v345);
						if v346 {
							'b42: {
								v349 = fla((cx.fp as u64).wrapping_add(36864), 104);
								cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), [(v42 as u64); 8], &v345, 104);
								v351 = fla((cx.fp as u64).wrapping_add(36900), 104);
								v352 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
								v353 = fla((cx.fp as u64).wrapping_add(36952), 104);
								v354 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
								v361 = bsl_r(v345, add_r(v352, mul_r(add_r(mul_r(add_r(mul_r(v44, v354), v45), splat(6u32 as u32)), splat(v338 as u32)), splat(64u32 as u32))), v339);
								v363 = add64(splat64(v43 as u64), cat_w(v361, R([vdupq_n_u32(0); 2])));
								v364 = fla((cx.fp as u64).wrapping_add(18176), 48);
								v365 = (v338 as u64);
								v366 = v365.wrapping_mul(8u64);
								v368 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v361); stj_u64(v345, v368, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v370 = add_r(v361, splat(8u32 as u32));
								v372 = add64(splat64(v43 as u64), cat_w(v370, R([vdupq_n_u32(0); 2])));
								v373 = fla((cx.fp as u64).wrapping_add(19712), 48);
								v375 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v370); stj_u64(v345, v375, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(v361, splat(16u32 as u32));
								v379 = add64(splat64(v43 as u64), cat_w(v377, R([vdupq_n_u32(0); 2])));
								v380 = fla((cx.fp as u64).wrapping_add(22784), 48);
								v382 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v377); stj_u64(v345, v382, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v384 = add_r(v361, splat(24u32 as u32));
								v386 = add64(splat64(v43 as u64), cat_w(v384, R([vdupq_n_u32(0); 2])));
								v387 = fla((cx.fp as u64).wrapping_add(25856), 48);
								v389 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v384); stj_u64(v345, v389, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v391 = add_r(v361, splat(32u32 as u32));
								v393 = add64(splat64(v43 as u64), cat_w(v391, R([vdupq_n_u32(0); 2])));
								v394 = fla((cx.fp as u64).wrapping_add(24320), 48);
								v396 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v391); stj_u64(v345, v396, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v398 = add_r(v361, splat(40u32 as u32));
								v400 = add64(splat64(v43 as u64), cat_w(v398, R([vdupq_n_u32(0); 2])));
								v401 = fla((cx.fp as u64).wrapping_add(27392), 48);
								v403 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v366 as u64))) as *const u8, iota(0), 48);
								{ let i = words2(v398); stj_u64(v345, v403, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v405 = add_r(v361, splat(56u32 as u32));
								v407 = add64(splat64(v43 as u64), cat_w(v405, R([vdupq_n_u32(0); 2])));
								v408 = fla((cx.fp as u64).wrapping_add(28928), 24);
								v409 = v365.wrapping_mul(4u64);
								v411 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v409 as u64))) as *const u8, iota(0), 24);
								v412 = (v338 == 0u32);
								if v412 {
									v415 = bsl_r(v345, v174, splat(if v412 { u32::MAX } else { 0 }));
									v418 = v415;
									break 'b42;
								} else {
									v418 = splat(if v412 { u32::MAX } else { 0 });
									break 'b42;
								}
							}
							v419 = v418;
							v420 = and_r(v345, v419);
							v421 = bic_r(v345, v419);
							v423 = bsl_r(v421, splat(0u32 as u32), bsl_r(v420, splat(65536u32 as u32), v340));
							{ let i = words2(v405); stj_u32(v345, orr_r(v411, v423), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v426 = bic_r(v345, v49);
							v427 = any(&v426);
							if v427 {
								v429 = v338.wrapping_add(1u32);
								(v337, v338, v339, v340) = (v426, v429, v361, v423);
								continue 'l26;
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
		}
	} else {
		return ;
	}
}

/// `state_live`, called.
pub(super) unsafe fn ife693ae17cd2f843(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = if985a4598842b976(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = id5d25765f4c5a288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, a1, v5, v11, splat(a2 as u32));
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_f16_first_child`, called.
pub(super) unsafe fn ife9a8c937e76ad40(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = i2f87bb8829a640be(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `cache_open_open_inner`, called.
pub(super) unsafe fn ifec2bbb9c39fd95d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v15: R<2>;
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
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: bool;
	let mut v135: u64;
	let mut v136: bool;
	let mut v139: bool;
	let mut v142: u64;
	let mut v146: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v15, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v15, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v15, v103);
		v105 = bic_r(v15, v104);
		v106 = any(&v105);
		if v106 {
			v118 = cne_r(v86, splat(0u32 as u32));
			v119 = and_r(v105, v118);
			v120 = orr_r(v104, v119);
			v121 = bic_r(v105, v120);
			v122 = any(&v121);
			if v122 {
				'b15: {
					v126 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v121, v58, v126);
					v128 = (((v75 as u64)) as *const u64).read_unaligned();
					v129 = v127.wrapping_add(336u64);
					v130 = (((v129 as u64)) as *const u64).read_unaligned();
					v131 = (v130 == 0u64);
					if v131 {
						v135 = (((v127.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v136 = (v135 == v128);
						v139 = v136;
						break 'b15;
					} else {
						v139 = v131;
						break 'b15;
					}
				}
				'b18: {
					(((v127.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
					v142 = v127.wrapping_add(344u64);
					if v139 {
						v146 = 1u32;
						break 'b18;
					} else {
						v146 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					(((v142 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
					if ((!v139)) {
						(((v127.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v127.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				(((v129 as u64)) as *mut u64).write_unaligned(1u64);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_form`, called.
pub(super) unsafe fn ifec66faf3ca05934(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	'b5: {
		v2 = k;
		v12 = ceq_r(a0, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a0, splat(1u32 as u32));
			v19 = and_r(v14, v18);
			v20 = sar64(a1, ((18i64 as i64) as u32) % 64);
			v21 = bsl_w(v19, v20, a1);
			v22 = orr_r(v13, v19);
			v23 = bic_r(v14, v22);
			v24 = any(&v23);
			if v24 {
				v30 = ceq_r(a0, splat(2u32 as u32));
				v31 = and_r(v23, v30);
				v32 = and_r(a1, splat64((262143i64 as i64) as u64));
				v33 = bsl_w(v31, v32, v21);
				v34 = orr_r(v22, v31);
				v35 = bic_r(v23, v34);
				v36 = any(&v35);
				if v36 {
					v40 = ceq_r(a0, splat(3u32 as u32));
					v41 = and_r(v35, v40);
					v42 = a1;
					v46 = bsl_w(v41, sub64(v42, a2), v33);
					v47 = orr_r(v34, v41);
					v48 = bic_r(v35, v47);
					v50 = ceq_r(a0, splat(4u32 as u32));
					v51 = and_r(v48, v50);
					v52 = v20;
					v57 = bsl_w(v51, sub64(v52, sar64(a2, ((18i64 as i64) as u32) % 64)), v46);
					v58 = orr_r(v47, v51);
					v59 = bic_r(v48, v58);
					v62 = bsl_w(v59, sub64(v32, and_r(a2, splat64((262143i64 as i64) as u64))), v57);
					v27 = v62;
					break 'b5;
				} else {
					v27 = v33;
					break 'b5;
				}
			} else {
				v27 = v21;
				break 'b5;
			}
		} else {
			v27 = a1;
			break 'b5;
		}
	}
	return v27;
}

