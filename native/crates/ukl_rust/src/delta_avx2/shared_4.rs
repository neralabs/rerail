//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b05b23c0e9b5760(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v260: u32;
	let mut v262: u32;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v832: R<1>;
	let mut v833: u32;
	let mut v834: R<1>;
	let mut v835: R<2>;
	let mut v838: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v288: bool;
	let mut v836: bool;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v290: R<1>;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v299: bool;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v344: u64;
	let mut v345: u32;
	let mut v338: R<1>;
	let mut v853: R<1>;
	let mut v310: u32;
	let mut v305: u32;
	let mut v307: R<1>;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v844: R<1>;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v854: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v1007: R<1>;
	let mut v327: u32;
	let mut v333: u32;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v400: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v899: u32;
	let mut v900: u64;
	let mut v901: u32;
	let mut v902: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v908: R<1>;
	let mut v911: R<1>;
	let mut v912: R<2>;
	let mut v999: R<1>;
	let mut v1000: u32;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v405: bool;
	let mut v401: R<1>;
	let mut v867: u32;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v913: bool;
	let mut v1004: u32;
	let mut v356: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v915: R<1>;
	let mut v916: u32;
	let mut v917: R<1>;
	let mut v918: R<2>;
	let mut v989: u32;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1023: bool;
	let mut v1057: R<1>;
	let mut v1058: u32;
	let mut v1059: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<2>;
	let mut v1065: R<2>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v387: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v412: u32;
	let mut v414: u32;
	let mut v415: bool;
	let mut v877: u32;
	let mut v878: u32;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1027: bool;
	let mut v1063: bool;
	let mut v1066: R<1>;
	let mut v1067: bool;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v392: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v930: u32;
	let mut v932: R<1>;
	let mut v935: R<1>;
	let mut v1045: u32;
	let mut v1030: u32;
	let mut v1031: R<1>;
	let mut v1036: R<1>;
	let mut v1038: R<2>;
	let mut v1042: R<1>;
	let mut v1077: R<1>;
	let mut v1197: u64;
	let mut v1198: u64;
	let mut v429: R<1>;
	let mut v430: u32;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v887: u32;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: bool;
	let mut v1071: R<1>;
	let mut v1072: u32;
	let mut v1073: R<1>;
	let mut v1078: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v438: u32;
	let mut v443: u32;
	let mut v444: R<1>;
	let mut v445: u32;
	let mut v447: u32;
	let mut v452: u32;
	let mut v453: R<1>;
	let mut v454: u32;
	let mut v458: u32;
	let mut v459: bool;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v940: u32;
	let mut v941: u32;
	let mut v943: R<1>;
	let mut v946: R<1>;
	let mut v1074: u32;
	let mut v1115: u32;
	let mut v1116: u64;
	let mut v1117: u32;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<2>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v576: R<1>;
	let mut v577: u64;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v1091: bool;
	let mut v1099: R<1>;
	let mut v1131: bool;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v956: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: bool;
	let mut v966: R<1>;
	let mut v967: R<2>;
	let mut v1096: R<1>;
	let mut v1100: R<1>;
	let mut v1101: bool;
	let mut v1133: R<1>;
	let mut v1134: u32;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<2>;
	let mut v1189: u32;
	let mut v477: u32;
	let mut v561: u32;
	let mut v588: u64;
	let mut v589: bool;
	let mut v971: u32;
	let mut v972: u32;
	let mut v974: R<1>;
	let mut v975: u32;
	let mut v978: R<2>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v1103: u32;
	let mut v1139: u32;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v500: bool;
	let mut v593: R<1>;
	let mut v981: u32;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1149: R<1>;
	let mut v1150: R<2>;
	let mut v1155: bool;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v504: bool;
	let mut v596: u32;
	let mut v597: u64;
	let mut v600: R<1>;
	let mut v601: u32;
	let mut v1151: R<1>;
	let mut v1152: bool;
	let mut v1158: bool;
	let mut v553: u32;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v516: bool;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v602: bool;
	let mut v1181: u32;
	let mut v1161: u32;
	let mut v1162: R<1>;
	let mut v1167: R<1>;
	let mut v1169: R<2>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1176: R<1>;
	let mut v1178: R<2>;
	let mut v522: u32;
	let mut v523: R<1>;
	let mut v527: R<1>;
	let mut v525: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v604: R<1>;
	let mut v607: u32;
	let mut v612: u32;
	let mut v613: bool;
	let mut v531: bool;
	let mut v630: u32;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v633: R<1>;
	let mut v634: u32;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v539: R<1>;
	let mut v643: u32;
	let mut v648: u32;
	let mut v649: R<1>;
	let mut v650: u32;
	let mut v652: u32;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v659: u32;
	let mut v663: u32;
	let mut v664: bool;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v674: R<1>;
	let mut v675: u32;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v681: u32;
	let mut v819: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v706: bool;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v710: bool;
	let mut v811: u32;
	let mut v712: u32;
	let mut v713: u32;
	let mut v714: R<1>;
	let mut v715: u32;
	let mut v716: u32;
	let mut v718: R<1>;
	let mut v723: u32;
	let mut v724: u64;
	let mut v726: u32;
	let mut v727: bool;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v733: u32;
	let mut v734: R<1>;
	let mut v738: R<1>;
	let mut v736: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v749: R<1>;
	let mut v751: R<2>;
	let mut v754: R<1>;
	let mut v758: R<1>;
	let mut v762: R<1>;
	let mut v764: R<2>;
	let mut v781: R<1>;
	let mut v782: u32;
	let mut v783: bool;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v799: u32;
	let mut v800: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v785: R<1>;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v808: u32;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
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
					v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
					v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
					v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
					v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
					v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
					v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
					v172 = (((v104 as u64)) as *const u32).read_unaligned();
					v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v177 = (cx.fp as u64).wrapping_add(22528);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = (cx.fp as u64).wrapping_add(24064);
					i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
					v186 = (cx.fp as u64).wrapping_add(34816);
					core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
					core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
					if v151 {
						if ((0u32 < v176)) {
							(v191, v192) = (0u32, 0u32);
							'l18: loop {
								'b28: {
									v193 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v156, v165, v168, v191, v172, v174);
									if ((v193 != 4294967295u32)) {
										v208 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v156, v165, v168, v191, v172);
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
					v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
					v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					if ((v196 > 0u32)) {
						v228 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v112, 14u32, ((448u32.wrapping_add(32u32.wrapping_mul(v200.wrapping_add(v196))) as u64)));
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
						v236 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v235);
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
														v296 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v253, v87, v295);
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
																	v376 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v320, v87, v375);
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
													v410 = (words1(v409)[first(&v407) & 7] as u32);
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
																					v477 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v156, v165, v174, v430, v472);
																					if ((v477 == 0u32)) {
																						(v492, v493, v494, v495) = (v473, v474, v475, v476);
																						break 'b227;
																					} else {
																						v500 = i1a524cb08654e7ad(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v156, v165, v174, v430, v472, v477);
																						if ((!v500)) {
																							(v492, v493, v494, v495) = (v473, v474, v475, v476);
																							break 'b227;
																						} else {
																							v504 = any(&v471);
																							if v504 {
																								'b262: {
																									v512 = (((v101.wrapping_add((((5u32.wrapping_add(((v477.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v513 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v471, v87, v512);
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
															{ let a = [(v236.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v571); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
														v588 = (l64(cat_w(v462, R([vdupq_n_u32(0); 1])))[first(&v584) & 7] as u64);
														v589 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v584, v112, 15u32, v588);
														if ((!v589)) {
															v593 = orr_r(v583, v584);
															v400 = v593;
															break 'b93;
														} else {
															if v585 {
																v596 = (((v181 as u64)) as *const u32).read_unaligned();
																v597 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v584, v87, v596);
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
																		if any(&v604) { (((v597.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v404)[last(&v604)] as u32)); }
																		v607 = (words1(v409)[first(&v604) & 7] as u32);
																		if any(&v604) { (((v597.wrapping_add(((v607 as u64))) as u64)) as *mut u32).write_unaligned((words1(v461)[last(&v604)] as u32)); }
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
																										v681 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v156, v165, v174, v634, v675);
																										if ((v681 == 0u32)) {
																											(v697, v698, v699, v700, v701) = (v676, v677, v678, v679, v680);
																											break 'b296;
																										} else {
																											v706 = i1a524cb08654e7ad(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v156, v165, v174, v634, v675, v681);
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
																														v715 = (words1(v714)[first(&v674) & 7] as u32);
																														v716 = v715.wrapping_add(4u32);
																														v718 = add_r(splat(v716 as u32), mul_r(splat(20u32 as u32), v677));
																														v723 = (((v101.wrapping_add((((5u32.wrapping_add(v713) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v724 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v674, v87, v723);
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
																														{ let i = words1(v745); stj_u32(v744, splat(v713 as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v749 = add_r(v718, splat(4u32 as u32));
																														v751 = add64(splat64(v597 as u64), cat_w(v749, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v749); stj_u32(v744, splat(v712.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v754 = add_r(v718, splat(8u32 as u32));
																														{ let i = words1(v754); stj_u32(v744, v741, |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v758 = add_r(v718, splat(12u32 as u32));
																														{ let i = words1(v758); stj_u32(v744, v680, |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v762 = add_r(v718, splat(16u32 as u32));
																														v764 = add64(splat64(v597 as u64), cat_w(v762, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v762); stj_u32(v744, add_r(v680, mul_r(splat(4u32 as u32), v741)), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																																		{ let i = words1(v800); stj_u32(v795, splat(0u32 as u32), |j| ((0u64.wrapping_add((v597 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																		(((v242 as u64)) as *mut u32).write_unaligned((words1(v404)[last(&v666)] as u32));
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
														v847 = i3896da80321b7669(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v844, v87, v156, v159, v162, v165, v177, v168, v171, v845, v172, v174);
														v848 = cne_r(v847, splat(4294967295u32 as u32));
														v849 = v848;
														v850 = and_r(v844, v849);
														v851 = any(&v850);
														if v851 {
															v867 = i79dde4a1cc9f8e7c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v850, v156, v165, v168, v845, v172);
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
															v877 = (words1(v847)[first(&v874) & 7] as u32);
															v878 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, v171, v877);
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
											v900 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, v87, v899);
											v901 = (words1(v853)[first(&v859) & 7] as u32);
											v902 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, v900, v901);
											v904 = ceq_r(v902, splat(4294967295u32 as u32));
											v905 = and_r(v859, v904);
											v906 = bic_r(v859, v904);
											v908 = bsl_r(v906, v902, bsl_r(v905, splat(268435455u32 as u32), v834));
											if v860 {
												if ((0u32 < v176)) {
													(v915, v916, v917, v918) = (v859, 0u32, v908, v835);
													'l125: loop {
														'b157: {
															v919 = i3896da80321b7669(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v87, v156, v159, v162, v165, v177, v168, v171, v916, v172, v174);
															v920 = ceq_r(v919, splat(4294967295u32 as u32));
															v921 = v920;
															v922 = bic_r(v915, v921);
															v923 = any(&v922);
															if v923 {
																v930 = i79dde4a1cc9f8e7c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v922, v156, v165, v168, v916, v172);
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
																v940 = (words1(v919)[first(&v937) & 7] as u32);
																v941 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v937, v171, v940);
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
																{ let i = words1(v956); stj_u32(v950, v917, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v961 = cne_r(v917, splat(268435455u32 as u32));
																v962 = and_r(v950, v961);
																v963 = any(&v962);
																if v963 {
																	v971 = (words1(v919)[first(&v962) & 7] as u32);
																	v972 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v962, v171, v971);
																	v974 = bsl_r(v962, add_r(v917, splat(v972 as u32)), v917);
																	v975 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v962, v171, v971);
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
												v1004 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v999, v156, v165, v168, v1000, v172, v174);
												if ((v1004 == 4294967295u32)) {
													(v1016, v1017, v1018) = (v1001, v1002, v1003);
													break 'b128;
												} else {
													v1023 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v999, v156, v165, v168, v1000, v172);
													if ((!v1023)) {
														(v1016, v1017, v1018) = (v1001, v1002, v1003);
														break 'b128;
													} else {
														v1027 = any(&v999);
														if v1027 {
															v1030 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v1031 = bsl_r(v999, splat(v1030 as u32), v1001);
															v1036 = bsl_r(v999, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1031, splat(v1000 as u32)), splat(3u32 as u32)))), v1002);
															v1038 = add64(splat64(v168 as u64), cat_w(v1036, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v1036); stj_u32(v999, orr_r(splat(1610612736u32 as u32), v1003), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1007)[last(&v1008)] as u32));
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
																v1074 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1071, v156, v165, v168, v1072, v172, v174);
																if ((v1074 == v1058)) {
																	v1091 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1071, v156, v165, v168, v1072, v172);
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
													v1116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v87, v1115);
													v1117 = (words1(v1077)[first(&v1083) & 7] as u32);
													v1118 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v1116, v1117);
													v1120 = ceq_r(v1118, splat(4294967295u32 as u32));
													v1121 = and_r(v1083, v1120);
													v1122 = bic_r(v1083, v1120);
													v1124 = bsl_r(v1122, v1118, bsl_r(v1121, splat(268435455u32 as u32), v1059));
													if v1084 {
														if ((0u32 < v176)) {
															(v1133, v1134, v1135, v1136, v1137, v1138) = (v1083, 0u32, v1060, v1061, v1124, v1062);
															'l210: loop {
																'b238: {
																	v1139 = i49e334e6cd83ace0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1133, v156, v165, v168, v1134, v172, v174);
																	if ((v1139 != v1058)) {
																		(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																		break 'b238;
																	} else {
																		v1155 = i69ff155e3ab35a5d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1133, v156, v165, v168, v1134, v172);
																		if v1155 {
																			(v1147, v1148, v1149, v1150) = (v1135, v1136, v1137, v1138);
																			break 'b238;
																		} else {
																			v1158 = any(&v1133);
																			if v1158 {
																				v1161 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1162 = bsl_r(v1133, splat(v1161 as u32), v1135);
																				v1167 = bsl_r(v1133, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1162, splat(v1134 as u32)), splat(3u32 as u32)))), v1136);
																				v1169 = add64(splat64(v168 as u64), cat_w(v1167, R([vdupq_n_u32(0); 1])));
																				{ let i = words1(v1167); stj_u32(v1133, orr_r(splat(1610612736u32 as u32), v1137), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b61c03d86004227(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0b656ccd88d14fca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = (cx.fp as u64).wrapping_add(20992);
			v123 = (cx.fp as u64).wrapping_add(27648);
			ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v67, v70, false);
			v125 = (cx.fp as u64).wrapping_add(65536);
			core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
			core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v130 = (cx.fp as u64).wrapping_add(34304);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v132);
			v134 = (cx.fp as u64).wrapping_add(36352);
			i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v133, v129);
			v136 = (cx.fp as u64).wrapping_add(49152);
			core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
			core::ptr::copy((v134 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v139);
			v141 = (cx.fp as u64).wrapping_add(38656);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v53, v143);
			v145 = (cx.fp as u64).wrapping_add(46080);
			core::ptr::copy((v130 as u64) as *const u8, (v145 as u64) as *mut u8, 64);
			v147 = (((v145 as u64)) as *const u64).read_unaligned();
			v149 = (((v147.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = (cx.fp as u64).wrapping_add(41984);
			i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v144, v122, v149);
			v152 = (cx.fp as u64).wrapping_add(71680);
			core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 104);
			core::ptr::copy((v150 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
			ibaa196dcf5331591(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v130, v140, a30, a31, a27, v78);
			i5f32643adba1031c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0befb06e874ef99b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v12: R<1>;
	let mut v24: u32;
	let mut v40: u64;
	let mut v50: i32;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v121: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v155: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v242: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v248: bool;
	let mut v244: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v261: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v517: bool;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v279: R<2>;
	let mut v283: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: u64;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v307: R<2>;
	let mut v311: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v355: R<1>;
	let mut v356: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v324: R<1>;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v361: bool;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v501: u32;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v384: R<1>;
	let mut v395: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v424: R<2>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v432: R<2>;
	let mut v434: u64;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v445: u32;
	let mut v450: R<1>;
	let mut v456: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v463: R<2>;
	let mut v498: u32;
	let mut v464: bool;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v466: R<2>;
	let mut v487: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v467: R<2>;
	let mut v474: R<1>;
	let mut v478: R<1>;
	let mut v495: u32;
	v12 = k;
	v24 = 0u32;
	v40 = 0u64;
	v50 = 0i32;
	v52 = fla((cx.fp as u64).wrapping_add(512), 80);
	v53 = fla((cx.fp as u64).wrapping_add(3072), 80);
	i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
	v55 = fla((cx.fp as u64).wrapping_add(17408), 80);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
	v59 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
	v61 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
	v63 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
	v65 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
	v67 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v69 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v71 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
	v73 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
	v75 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
	cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v12, 80);
	sta_u32(add64(a0, splat64(308u64 as u64)), v12, a1);
	sta_u32(add64(a0, splat64(312u64 as u64)), v12, v71);
	v82 = add64(a0, splat64(324u64 as u64));
	sta_u32(v82, v12, v67);
	v84 = add64(a0, splat64(328u64 as u64));
	sta_u32(v84, v12, v69);
	v86 = add64(a0, splat64(316u64 as u64));
	sta_u32(v86, v12, splat(2u32 as u32));
	v88 = ceq_r(v69, v67);
	v89 = v88;
	v90 = bic_r(v12, v89);
	v91 = add64(a0, splat64(300u64 as u64));
	v92 = lda_u32(v91, v90);
	v95 = orr_r(v88, ceq_r(v92, splat(0u32 as u32)));
	v96 = and_r(v12, v95);
	v97 = bic_r(v12, v96);
	v98 = any(&v97);
	if v98 {
		'b7: {
			v100 = v75;
			v101 = and_r(v97, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = add64(a0, splat64(280u64 as u64));
					v106 = lda_u64(v105, v101);
					v111 = clt_r(and_r((lo::<1, 2>(shr64(v106, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
					v112 = and_r(v101, v111);
					v113 = bic_r(v101, v111);
					v114 = any(&v112);
					if v114 {
						v121 = lda_u64(v105, v112);
						v129 = lda_u64(add64(v59, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v121, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v112);
						v132 = v129;
						break 'b8;
					} else {
						v132 = splat64(v40 as u64);
						break 'b8;
					}
				}
				v133 = bsl_w(v113, splat64(0u64 as u64), v132);
				v135 = eq64(v133, splat64(0u64 as u64));
				v136 = and_r(v101, v135);
				v137 = orr_r(v96, v136);
				v138 = bic_r(v101, v137);
				v139 = any(&v138);
				if v139 {
					v142 = lda_u32(add64(v59, splat64(632u64 as u64)), v138);
					sta_u32(v86, v138, splat(3u32 as u32));
					v144 = add64(a0, splat64(344u64 as u64));
					v146 = v133;
					sta_u64(v144, v138, mul64(shr64(add64(add64(v146, mul64(splat64(4u64 as u64), add64(cat_w(v142, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
					v155 = ib4e2293d389bfbd9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v138, a0, 0u32);
					v168 = lda_u32(add64(v59, add64(v133, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v155, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v142)), R([vdupq_n_u32(0); 1])))), v138);
					sta_u32(v82, v138, v168);
					sta_u32(v84, v138, splat(0u32 as u32));
					v171 = orr_r(v137, v138);
					v117 = v171;
					break 'b7;
				} else {
					v117 = v137;
					break 'b7;
				}
			} else {
				v117 = v96;
				break 'b7;
			}
		}
		v118 = bic_r(v97, v117);
		v119 = any(&v118);
		if v119 {
			'b15: {
				v174 = if3b8def34b728fdf(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v118, a0, a1);
				v176 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
				v177 = and_r(v118, v176);
				v178 = any(&v177);
				if v178 {
					v181 = lda_u32(v82, v177);
					sta_u32(v84, v177, v181);
					v183 = orr_r(v117, v177);
					v186 = v183;
					break 'b15;
				} else {
					v186 = v117;
					break 'b15;
				}
			}
			v187 = bic_r(v118, v186);
			v188 = any(&v187);
			if v188 {
				(v192, v193, v194) = (v187, splat(0u32 as u32), splat(v24 as u32));
				'l18: loop {
					'b23: {
						v195 = any(&v192);
						if v195 {
							'b24: {
								v197 = lda_u32(v91, v192);
								v198 = clt_r(v193, v197);
								v200 = and_r(v198, clt_r(v193, v73));
								v201 = v200;
								v202 = and_r(v192, v201);
								v203 = any(&v202);
								if v203 {
									v208 = lda_u8(add64(v61, cat_w(v193, R([vdupq_n_u32(0); 1]))), v202);
									v209 = v208;
									v211 = lda_u64(add64(a0, splat64(280u64 as u64)), v202);
									v217 = bsl_r(v202, and_r((lo::<1, 2>(shrv64(v211, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v193), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v194);
									v219 = bsl_r(v202, ceq_r(v209, v217), v200);
									(v222, v223) = (v219, v217);
									break 'b24;
								} else {
									(v222, v223) = (v200, v194);
									break 'b24;
								}
							}
							v224 = v222;
							v225 = and_r(v192, v224);
							v226 = any(&v225);
							if v226 {
								v229 = bsl_r(v225, add_r(v193, splat(1u32 as u32)), v193);
								v230 = bic_r(v225, v186);
								(v192, v193, v194) = (v230, v229, v223);
								continue 'l18;
							} else {
								(v233, v234, v235, v236, v237, v238, v239, v240, v241) = (v187, 0u32, splat(v24 as u32), v186, splat(v24 as u32), splat(v24 as u32), splat(v50 as u32), splat(v24 as u32), splat(v24 as u32));
								break 'b23;
							}
						} else {
							(v233, v234, v235, v236, v237, v238, v239, v240, v241) = (v187, 0u32, splat(v24 as u32), v186, splat(v24 as u32), splat(v24 as u32), splat(v50 as u32), splat(v24 as u32), splat(v24 as u32));
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v242 = any(&v233);
							if v242 {
								'b32: {
									v248 = (v234 < 2u32);
									if v248 {
										v251 = lda_u32(v91, v233);
										v253 = bsl_r(v233, clt_r(v193, v251), splat(if v248 { u32::MAX } else { 0 }));
										v256 = v253;
										break 'b32;
									} else {
										v256 = splat(if v248 { u32::MAX } else { 0 });
										break 'b32;
									}
								}
								v257 = v256;
								v258 = and_r(v233, v257);
								v259 = any(&v258);
								if v259 {
									'b42: {
										v261 = (v234 == 1u32);
										if v261 {
											v264 = lda_u32(v91, v258);
											v266 = bsl_r(v258, ceq_r(v264, splat(1u32 as u32)), splat(if v261 { u32::MAX } else { 0 }));
											v269 = v266;
											break 'b42;
										} else {
											v269 = splat(if v261 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									'b52: {
										v271 = and_r(v269, ne64(v63, splat64(0u64 as u64)));
										v274 = and_r(v271, cne_r(v65, splat(2u32 as u32)));
										v275 = and_r(v258, v274);
										v276 = any(&v275);
										if v276 {
											v279 = lda_u64(add64(a0, splat64(280u64 as u64)), v275);
											v283 = bsl_r(v275, and_r((lo::<1, 2>(shr64(v279, (0u64 as u32) % 64))), splat(15u32 as u32)), v235);
											v284 = i568421e80d430aa1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v275, v63, v283);
											v286 = ne64(v284, splat64(0u64 as u64));
											v287 = and_r(v275, v286);
											v288 = any(&v287);
											if v288 {
												'b57: {
													v296 = fla((cx.fp as u64).wrapping_add(6400), 8);
													v297 = ib4e2293d389bfbd9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v287, a0, 0u32);
													v298 = fla((cx.fp as u64).wrapping_add(6656), 8);
													v299 = (l64(v284)[first(&v287) & 7] as u64);
													v301 = eq64(v284, splat64(v299 as u64));
													v302 = bic_r(v287, v301);
													v303 = any(&v302);
													if v303 {
														i4332ecc36af9dcad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v287, v284, v297);
														v307 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v287, 8);
														break 'b57;
													} else {
														i4621112af82bf7e7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v287, v299, v297);
														v311 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v287, 8);
														break 'b57;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v287, 8);
												sta_u32(v86, v287, splat(5u32 as u32));
												v316 = add64(a0, splat64(336u64 as u64));
												v318 = add64(v284, splat64(136u64 as u64));
												v320 = sub64(v318, v63);
												sta_u32(v316, v287, (lo::<1, 2>(({ let w0 = l64(v320); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
												v324 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												sta_u32(v82, v287, v324);
												v326 = fla((cx.fp as u64).wrapping_add(6404), 8);
												v327 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
												sta_u32(v84, v287, v327);
												v329 = orr_r(v236, v287);
												(v291, v292) = (v329, v283);
												break 'b52;
											} else {
												(v291, v292) = (v236, v283);
												break 'b52;
											}
										} else {
											(v291, v292) = (v236, v235);
											break 'b52;
										}
									}
									'b59: {
										v293 = bic_r(v258, v291);
										v294 = any(&v293);
										if v294 {
											v331 = fla((cx.fp as u64).wrapping_add(8704), 80);
											cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v293, 80);
											v333 = fla((cx.fp as u64).wrapping_add(8768), 80);
											v334 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v335 = v334;
											v336 = and_r(v293, v335);
											v337 = bic_r(v293, v335);
											v338 = bsl_r(v336, splat(0u32 as u32), v237);
											v339 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
											v341 = lda_u32(add64(v339, splat64(36u64 as u64)), v337);
											v342 = bsl_r(v337, v341, v338);
											v343 = bsl_r(v293, v342, v238);
											(v355, v356, v357, v358, v359, v360) = (v293, 0u32, v239, v240, v241, v291);
											'l58: loop {
												v361 = any(&v355);
												if v361 {
													v364 = clt_r(splat(v356 as u32), v343);
													v365 = and_r(v355, v364);
													v366 = any(&v365);
													if v366 {
														'b68: {
															v369 = if20871e5a93d6e5a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v365, v52, v356);
															v371 = lda_u32(add64(v369, splat64(0u64 as u64)), v365);
															v373 = lda_u32(add64(v369, splat64(4u64 as u64)), v365);
															v374 = (v234 == 0u32);
															if v374 {
																v377 = ceq_r(v373, splat(2u32 as u32));
																v378 = v377;
																v379 = and_r(v365, v378);
																v380 = lda_u32(v91, v379);
																v384 = bsl_r(v365, and_r(and_r(v377, cge_r(v371, v380)), splat(1)), v357);
																v395 = v384;
																break 'b68;
															} else {
																v386 = ceq_r(v373, splat(0u32 as u32));
																v387 = v386;
																v388 = and_r(v365, v387);
																v389 = lda_u32(v91, v388);
																v393 = bsl_r(v365, and_r(and_r(v386, ceq_r(v371, v389)), splat(1)), v357);
																v395 = v393;
																break 'b68;
															}
														}
														v396 = cne_r(v395, R([vdupq_n_u32(0); 1]));
														(v398, v399, v400, v401, v402) = (v365, 0u32, v396, v358, v359);
														'l69: loop {
															'b74: {
																v403 = any(&v398);
																if v403 {
																	v416 = lda_u32(v91, v398);
																	v419 = and_r(clt_r(splat(v399 as u32), v416), v400);
																	v420 = and_r(v398, v419);
																	v421 = any(&v420);
																	if v421 {
																		v424 = add64(v369, splat64(8u64 as u64));
																		v428 = lda_u16(add64(v424, splat64(((2u32.wrapping_mul(v399) as u64)) as u64)), v420);
																		v430 = bsl_r(v420, v428, v401);
																		v432 = lda_u64(add64(a0, splat64(280u64 as u64)), v420);
																		v434 = (4u32.wrapping_mul(v399) as u64);
																		v438 = bsl_r(v420, and_r((lo::<1, 2>(shr64(v432, (v434 as u32) % 64))), splat(15u32 as u32)), v402);
																		v440 = bsl_r(v420, ceq_r(v430, v438), v400);
																		v441 = bic_r(v420, v360);
																		v442 = any(&v441);
																		if v442 {
																			v445 = v399.wrapping_add(1u32);
																			(v398, v399, v400, v401, v402) = (v441, v445, v440, v430, v438);
																			continue 'l69;
																		} else {
																			(v405, v406, v407) = (v440, v430, v438);
																			break 'b74;
																		}
																	} else {
																		(v405, v406, v407) = (v400, v401, v402);
																		break 'b74;
																	}
																} else {
																	(v405, v406, v407) = (v400, v401, v402);
																	break 'b74;
																}
															}
															'b81: {
																v408 = bic_r(v365, v360);
																v410 = ceq_r(v405, R([vdupq_n_u32(0); 1]));
																v411 = and_r(v408, v410);
																v412 = bic_r(v408, v411);
																v413 = bic_r(v412, v360);
																v414 = any(&v413);
																if v414 {
																	if v374 {
																		sta_u32(v86, v413, splat(4u32 as u32));
																		if961334ad76fafe1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v413, a0, v369);
																		v456 = orr_r(v360, v413);
																		v450 = v456;
																		break 'b81;
																	} else {
																		if v414 {
																			(v461, v462, v463) = (v413, 0u32, splat64(2611923443488327891u64 as u64));
																			'l86: loop {
																				'b91: {
																					v464 = any(&v461);
																					if v464 {
																						v480 = lda_u32(v91, v461);
																						v482 = clt_r(splat(v462 as u32), v480);
																						v483 = and_r(v461, v482);
																						v484 = any(&v483);
																						if v484 {
																							v487 = ib4e2293d389bfbd9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v483, a0, v462);
																							v489 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v483, v59, 0u32, v463, v487);
																							v490 = bsl_w(v483, v489, v463);
																							v491 = bic_r(v483, v360);
																							v492 = any(&v491);
																							if v492 {
																								v495 = v462.wrapping_add(1u32);
																								(v461, v462, v463) = (v491, v495, v490);
																								continue 'l86;
																							} else {
																								v466 = v490;
																								break 'b91;
																							}
																						} else {
																							v466 = v463;
																							break 'b91;
																						}
																					} else {
																						v466 = v463;
																						break 'b91;
																					}
																				}
																				v467 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v413, v59, 0u32, v356, v466);
																				sta_u32(v86, v413, splat(1u32 as u32));
																				sta_u32(add64(a0, splat64(320u64 as u64)), v413, splat(v356 as u32));
																				sta_u32(v82, v413, (lo::<1, 2>(shr64(v467, (32u64 as u32) % 64))));
																				v474 = lda_u32(v82, v413);
																				sta_u32(v84, v413, add_r(v474, (lo::<1, 2>(v467))));
																				v478 = orr_r(v360, v413);
																				v450 = v478;
																				break 'b81;
																			}
																		} else {
																			v450 = v360;
																			break 'b81;
																		}
																	}
																} else {
																	v450 = v360;
																	break 'b81;
																}
															}
															v451 = bic_r(v365, v450);
															v452 = any(&v451);
															if v452 {
																v498 = v356.wrapping_add(1u32);
																(v355, v356, v357, v358, v359, v360) = (v451, v498, v395, v406, v407, v450);
																continue 'l58;
															} else {
																(v346, v347, v348, v349, v350, v351) = (v450, v342, v343, v395, v406, v407);
																break 'b59;
															}
														}
													} else {
														(v346, v347, v348, v349, v350, v351) = (v360, v342, v343, v357, v358, v359);
														break 'b59;
													}
												} else {
													(v346, v347, v348, v349, v350, v351) = (v360, v342, v343, v357, v358, v359);
													break 'b59;
												}
											}
										} else {
											(v346, v347, v348, v349, v350, v351) = (v291, v237, v238, v239, v240, v241);
											break 'b59;
										}
									}
									v352 = bic_r(v258, v346);
									v353 = any(&v352);
									if v353 {
										v501 = v234.wrapping_add(1u32);
										(v233, v234, v235, v236, v237, v238, v239, v240, v241) = (v352, v501, v292, v346, v347, v348, v349, v350, v351);
										continue 'l23;
									} else {
										v244 = v346;
										break 'b31;
									}
								} else {
									v244 = v236;
									break 'b31;
								}
							} else {
								v244 = v236;
								break 'b31;
							}
						}
						v245 = bic_r(v187, v244);
						v246 = any(&v245);
						if v246 {
							v505 = ceq_r(v193, splat(0u32 as u32));
							v506 = and_r(v245, v505);
							v507 = orr_r(v244, v506);
							v508 = bic_r(v245, v507);
							v509 = any(&v508);
							if v509 {
								(v514, v515, v516) = (v508, v67, v69);
								'l41: loop {
									'b49: {
										v517 = any(&v514);
										if v517 {
											v525 = clt_r(v515, v516);
											v526 = and_r(v514, v525);
											v527 = any(&v526);
											if v527 {
												v531 = R(core::array::from_fn(|r| vshlq_u32(add_r(v515, v516).0[r], vdupq_n_s32(-1))));
												v532 = i134c0f1f98f2fd98(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v526, a0, v52, v531, v193);
												v534 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v532.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v535 = and_r(v526, v534);
												v536 = bic_r(v526, v534);
												v538 = bsl_r(v535, add_r(v531, splat(1u32 as u32)), v515);
												v539 = bsl_r(v536, v531, v516);
												v540 = bic_r(v526, v507);
												(v514, v515, v516) = (v540, v538, v539);
												continue 'l41;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									sta_u32(v86, v508, splat(0u32 as u32));
									sta_u32(add64(a0, splat64(332u64 as u64)), v508, v193);
									sta_u32(v82, v508, v515);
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
}

/// `sk_atomic_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c65ac2b37d720bb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	v0 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(80u64);
	v12 = and_r(a1, splat(((!3u32)) as u32));
	v14 = add64(splat64(v10 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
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
				v37 = { let a = at(0u64.wrapping_add((v10 as u64)), v12, 1); let xs = words1(v20); let ys = words1(orr_r(v34, R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))))); let b = bits(&v29); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c6b8640c2db0ba3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	'b3: {
		v1 = k;
		v6 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v24 = and_r(a2, splat(255u32 as u32));
		v26 = and_r(R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v29 = add64(a0, splat64(192u64 as u64));
		v30 = lda_u64(v29, v1);
		v31 = lda_u64(v29, v1);
		v33 = lda_u32(add64(v31, splat64(324u64 as u64)), v1);
		v40 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v41 = i8c228d1d95493c53(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v28, v40, v24);
		v42 = add64(a0, splat64(184u64 as u64));
		v43 = lda_u64(v42, v1);
		v44 = lda_u64(v27, v1);
		v48 = lda_u32(add64(v44, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v49 = i92c052fe3f2ba9fb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v43, v48);
		v50 = lda_u64(v27, v1);
		v52 = cat_w(add_r(v41, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v54 = lda_u32(add64(v50, v52), v1);
		v58 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v59 = and_r(v1, v58);
		v60 = bic_r(v1, v58);
		v61 = any(&v59);
		if v61 {
			v63 = lda_u64(v42, v59);
			v65 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v59, v63, add64(a0, splat64(200u64 as u64)), v49);
			v68 = v65;
			break 'b3;
		} else {
			v68 = splat(v6 as u32);
			break 'b3;
		}
	}
	'b6: {
		v69 = bsl_r(v60, splat(4294967295u32 as u32), v68);
		v71 = cne_r(v69, splat(4294967295u32 as u32));
		v72 = and_r(v1, v71);
		v73 = any(&v72);
		if v73 {
			v75 = add64(a0, splat64(200u64 as u64));
			v76 = fla((cx.fp as u64).wrapping_add(16896), 48);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 48), l64(v75), &v72, 48);
			v78 = ld_u64(((cx.fp as u64).wrapping_add(16896)) as *const u8, iota(0), 48);
			v79 = fla((cx.fp as u64).wrapping_add(16920), 48);
			v80 = ld_u32(((cx.fp as u64).wrapping_add(16920)) as *const u8, iota(0), 48);
			v85 = lda_u32(add64(v78, mul64(cat_w(add_r(v80, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v72);
			v86 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, a0, v85);
			v87 = lda_u64(v29, v72);
			v88 = lda_u64(v29, v72);
			v89 = add_r(splat(4u32 as u32), v24);
			v91 = lda_u32(add64(v88, splat64(324u64 as u64)), v72);
			v98 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v91, a1), v89))), R([vdupq_n_u32(0); 1]))), v72);
			v99 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v72, v86, v98, v26);
			(v102, v103) = (v72, v99);
			break 'b6;
		} else {
			(v102, v103) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v104 = bic_r(v1, v102);
		v105 = any(&v104);
		if v105 {
			'b12: {
				v107 = lda_u64(v29, v104);
				v108 = lda_u64(v29, v104);
				v110 = lda_u32(add64(v108, splat64(324u64 as u64)), v104);
				v117 = lda_u32(add64(v107, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v104);
				v118 = v117;
				v119 = lda_u64(v27, v104);
				v121 = lda_u32(add64(v119, v52), v104);
				v124 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v125 = v124;
				v126 = and_r(v104, v125);
				v127 = any(&v126);
				if v127 {
					v132 = lda_u64(v27, v126);
					v134 = lda_u32(add64(v132, v52), v126);
					v138 = bsl_r(v126, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v124);
					v141 = v138;
					break 'b12;
				} else {
					v141 = v124;
					break 'b12;
				}
			}
			'b15: {
				v142 = v141;
				v143 = and_r(v104, v142);
				v145 = bsl_r(v143, sub_r(R([vdupq_n_u32(0); 1]), v118), v118);
				v146 = lda_u64(v29, v104);
				v147 = lda_u64(v29, v104);
				v148 = add_r(splat(4u32 as u32), v24);
				v150 = lda_u32(add64(v147, splat64(324u64 as u64)), v104);
				v157 = lda_u32(add64(v146, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v150, a1), v148))), R([vdupq_n_u32(0); 1]))), v104);
				v158 = lda_u64(v42, v104);
				v159 = add64(a0, splat64(200u64 as u64));
				v160 = if44e611a4e55f3ae(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v104, v158, v159, v49);
				v162 = cne_r(and_r(v157, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v165 = and_r(v162, cne_r(v160, splat(4294967295u32 as u32)));
				v166 = and_r(v104, v165);
				v167 = any(&v166);
				if v167 {
					v169 = ic5ec11cb27128fcd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v166, a0, v159, v160, v157, v26);
					v170 = bsl_w(v166, v169, v103);
					v171 = orr_r(v102, v166);
					(v174, v175) = (v171, v170);
					break 'b15;
				} else {
					(v174, v175) = (v102, v103);
					break 'b15;
				}
			}
			v176 = bic_r(v104, v174);
			v177 = any(&v176);
			if v177 {
				v179 = lda_u64(v27, v176);
				v181 = lda_u32(add64(v179, v52), v176);
				v184 = i69110ade5118a2ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, a1, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v145);
				v185 = lda_u64(v42, v176);
				v186 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v176, a0, v185, v49, v184, v157, v26);
				v187 = bsl_w(v176, v186, v175);
				v130 = v187;
				break 'b11;
			} else {
				v130 = v175;
				break 'b11;
			}
		} else {
			v130 = v103;
			break 'b11;
		}
	}
	return v130;
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0c95c57da7b834db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: R<2>;
	let mut v170: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v209: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v219: u64;
	v11 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v11, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v11, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v11, v108);
		v110 = bic_r(v11, v109);
		v111 = any(&v110);
		if v111 {
			'b13: {
				v123 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v123);
				v126 = (((v77.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v126);
				v129 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v129);
				v132 = (((v77.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v63, v132);
				v135 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v80 as u64)) as *const u32).read_unaligned();
				v137 = i49762a983e4dd470(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v110, v130, v133, v124, v91, v136, v135);
				v138 = v124.wrapping_add(324u64);
				v139 = (((v138 as u64)) as *const u32).read_unaligned();
				v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), v91), splat(3u32 as u32))));
				v145 = add64(splat64(v124 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
				v146 = cne_r(v137, splat(4294967295u32 as u32));
				v148 = and_r(v146, cne_r(v137, splat(4294967294u32 as u32)));
				v150 = and_r(v148, cne_r(v137, splat(4294967293u32 as u32)));
				v153 = and_r(v150, cne_r(v137, splat(4294967292u32 as u32)));
				v154 = bic_r(v110, v153);
				{ let i = words1(v143); stj_u32(v110, bsl_r(v154, splat(0u32 as u32), splat(1610612737u32 as u32)), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v158 = ceq_r(v137, splat(4294967294u32 as u32));
				v159 = and_r(v110, v158);
				v160 = bic_r(v110, v158);
				v161 = any(&v159);
				if v161 {
					v164 = fla((cx.fp as u64).wrapping_add(21504), 48);
					v166 = (((v77.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v166);
					v168 = fla((cx.fp as u64).wrapping_add(23040), 48);
					i16afd95ad9d3b1fa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v77, v127, v167, 5u32, v135, 2u32);
					v170 = (cx.fp as u64).wrapping_add(28672);
					cpy(at((cx.fp as u64).wrapping_add(23040), iota(0), 48), [(v170 as u64); 8], &v159, 48);
					cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(23040), &v159, 48);
					v173 = v127.wrapping_add(448u64);
					v174 = (((v138 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v91), splat(1u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v159, v178), 1);
					v184 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v181), splat(2u32 as u32)));
					v186 = add64(splat64(v173 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
					v187 = i431fa2bf267d4006(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v159, v63, v130, v133, v164, v124, v91);
					{ let a = at(0u64.wrapping_add((v173 as u64)), v184, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v187)))); let ys = [0; 8]; let b = bits(&v159); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v193 = any(&v160);
			if v193 {
				'b18: {
					v196 = ceq_r(v137, splat(4294967293u32 as u32));
					v197 = and_r(v160, v196);
					v198 = bic_r(v160, v196);
					v199 = any(&v197);
					if v199 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v197); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v204 = v88.wrapping_add(360u64);
						(((v204 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v209 = any(&v198);
				if v209 {
					v212 = ceq_r(v137, splat(4294967292u32 as u32));
					v213 = and_r(v198, v212);
					v214 = any(&v213);
					if v214 {
						{ let a = [(v127.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v213); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v219 = v88.wrapping_add(360u64);
						(((v219 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
	}
}

