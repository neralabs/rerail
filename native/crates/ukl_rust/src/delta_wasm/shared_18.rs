//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `same_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3574f2eb5c293571(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v33: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v23: R<2>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<2, 4>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = i8077f12b4280da98(cx, fp.wrapping_add(9216), v28, a0, a3, v36);
					v38 = i8077f12b4280da98(cx, fp.wrapping_add(9216), v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i357d27b0d6d4be20(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v41: R<2>;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v135: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v140: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u64;
	let mut v297: u32;
	let mut v302: u64;
	let mut v303: u32;
	let mut v304: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v315: u32;
	let mut v316: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v335: u32;
	let mut v336: u64;
	let mut v339: u32;
	let mut v340: u64;
	let mut v343: u32;
	let mut v344: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v351: u32;
	let mut v352: u64;
	let mut v355: u32;
	let mut v356: u64;
	let mut v359: u32;
	let mut v360: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v375: u32;
	let mut v376: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v387: u32;
	let mut v388: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: u64;
	let mut v411: u32;
	let mut v412: u64;
	let mut v415: u32;
	let mut v416: u64;
	let mut v419: u32;
	let mut v420: u64;
	let mut v423: u32;
	let mut v424: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v433: u32;
	let mut v434: u64;
	let mut v436: u64;
	let mut v440: u32;
	let mut v445: u64;
	let mut v446: u32;
	let mut v447: u64;
	let mut v450: u32;
	let mut v451: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v462: u32;
	let mut v463: u64;
	let mut v466: u32;
	let mut v467: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v474: u32;
	let mut v475: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v486: u32;
	let mut v487: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u32;
	let mut v507: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v514: u32;
	let mut v515: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v522: u32;
	let mut v523: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v534: u32;
	let mut v535: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v546: u32;
	let mut v547: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v554: u32;
	let mut v555: u64;
	let mut v558: u32;
	let mut v559: u64;
	let mut v562: u32;
	let mut v563: u64;
	let mut v566: u32;
	let mut v567: u64;
	let mut v570: u32;
	let mut v571: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v576: u32;
	let mut v577: u64;
	let mut v579: u64;
	let mut v583: u32;
	let mut v588: u64;
	let mut v589: u32;
	let mut v590: u64;
	let mut v593: u32;
	let mut v594: u64;
	let mut v597: u32;
	let mut v598: u64;
	let mut v601: u32;
	let mut v602: u64;
	let mut v605: u32;
	let mut v606: u64;
	let mut v609: u32;
	let mut v610: u64;
	let mut v613: u32;
	let mut v614: u64;
	let mut v617: u32;
	let mut v618: u64;
	let mut v621: u32;
	let mut v622: u64;
	let mut v625: u32;
	let mut v626: u64;
	let mut v629: u32;
	let mut v630: u64;
	let mut v633: u32;
	let mut v634: u64;
	let mut v637: u32;
	let mut v638: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v645: u32;
	let mut v646: u64;
	let mut v649: u32;
	let mut v650: u64;
	let mut v653: u32;
	let mut v654: u64;
	let mut v657: u32;
	let mut v658: u64;
	let mut v661: u32;
	let mut v662: u64;
	let mut v665: u32;
	let mut v666: u64;
	let mut v669: u32;
	let mut v670: u64;
	let mut v673: u32;
	let mut v674: u64;
	let mut v677: u32;
	let mut v678: u64;
	let mut v681: u32;
	let mut v682: u64;
	let mut v685: u32;
	let mut v686: u64;
	let mut v689: u32;
	let mut v690: u64;
	let mut v693: u32;
	let mut v694: u64;
	let mut v697: u32;
	let mut v698: u64;
	let mut v701: u32;
	let mut v702: u64;
	let mut v705: u32;
	let mut v706: u64;
	let mut v709: u32;
	let mut v710: u64;
	let mut v713: u32;
	let mut v714: u64;
	let mut v717: u32;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u64;
	let mut v722: u64;
	let mut v726: u32;
	let mut v731: u64;
	let mut v732: u32;
	let mut v733: u64;
	let mut v736: u32;
	let mut v737: u64;
	let mut v740: u32;
	let mut v741: u64;
	let mut v744: u32;
	let mut v745: u64;
	let mut v748: u32;
	let mut v749: u64;
	let mut v752: u32;
	let mut v753: u64;
	let mut v756: u32;
	let mut v757: u64;
	let mut v760: u32;
	let mut v761: u64;
	let mut v764: u32;
	let mut v765: u64;
	let mut v768: u32;
	let mut v769: u64;
	let mut v772: u32;
	let mut v773: u64;
	let mut v776: u32;
	let mut v777: u64;
	let mut v780: u32;
	let mut v781: u64;
	let mut v784: u32;
	let mut v785: u64;
	let mut v788: u32;
	let mut v789: u64;
	let mut v792: u32;
	let mut v793: u64;
	let mut v796: u32;
	let mut v797: u64;
	let mut v800: u32;
	let mut v801: u64;
	let mut v804: u32;
	let mut v805: u64;
	let mut v808: u32;
	let mut v809: u64;
	let mut v812: u32;
	let mut v813: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v820: u32;
	let mut v821: u64;
	let mut v824: u32;
	let mut v825: u64;
	let mut v828: u32;
	let mut v829: u64;
	let mut v832: u32;
	let mut v833: u64;
	let mut v836: u32;
	let mut v837: u64;
	let mut v840: u32;
	let mut v841: u64;
	let mut v844: u32;
	let mut v845: u64;
	let mut v848: u32;
	let mut v849: u64;
	let mut v852: u32;
	let mut v853: u64;
	let mut v856: u32;
	let mut v857: u64;
	let mut v860: u32;
	let mut v861: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v865: u64;
	let mut v869: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v876: u64;
	let mut v879: u32;
	let mut v880: u64;
	let mut v883: u32;
	let mut v884: u64;
	let mut v887: u32;
	let mut v888: u64;
	let mut v891: u32;
	let mut v892: u64;
	let mut v895: u32;
	let mut v896: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v903: u32;
	let mut v904: u64;
	let mut v907: u32;
	let mut v908: u64;
	let mut v911: u32;
	let mut v912: u64;
	let mut v915: u32;
	let mut v916: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v923: u32;
	let mut v924: u64;
	let mut v927: u32;
	let mut v928: u64;
	let mut v931: u32;
	let mut v932: u64;
	let mut v935: u32;
	let mut v936: u64;
	let mut v939: u32;
	let mut v940: u64;
	let mut v943: u32;
	let mut v944: u64;
	let mut v947: u32;
	let mut v948: u64;
	let mut v951: u32;
	let mut v952: u64;
	let mut v955: u32;
	let mut v956: u64;
	let mut v959: u32;
	let mut v960: u64;
	let mut v963: u32;
	let mut v964: u64;
	let mut v967: u32;
	let mut v968: u64;
	let mut v971: u32;
	let mut v972: u64;
	let mut v975: u32;
	let mut v976: u64;
	let mut v979: u32;
	let mut v980: u64;
	let mut v983: u32;
	let mut v984: u64;
	let mut v987: u32;
	let mut v988: u64;
	let mut v991: u32;
	let mut v992: u64;
	let mut v995: u32;
	let mut v996: u64;
	let mut v999: u32;
	let mut v1000: u64;
	let mut v1003: u32;
	let mut v1004: u64;
	let mut v1005: u32;
	let mut v1006: u64;
	let mut v1008: u64;
	let mut v1012: u32;
	let mut v1017: u64;
	let mut v1018: u32;
	let mut v1019: u64;
	let mut v1022: u32;
	let mut v1023: u64;
	let mut v1026: u32;
	let mut v1027: u64;
	let mut v1030: u32;
	let mut v1031: u64;
	let mut v1034: u32;
	let mut v1035: u64;
	let mut v1038: u32;
	let mut v1039: u64;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1046: u32;
	let mut v1047: u64;
	let mut v1050: u32;
	let mut v1051: u64;
	let mut v1054: u32;
	let mut v1055: u64;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1070: u32;
	let mut v1071: u64;
	let mut v1074: u32;
	let mut v1075: u64;
	let mut v1078: u32;
	let mut v1079: u64;
	let mut v1082: u32;
	let mut v1083: u64;
	let mut v1086: u32;
	let mut v1087: u64;
	let mut v1090: u32;
	let mut v1091: u64;
	let mut v1094: u32;
	let mut v1095: u64;
	let mut v1098: u32;
	let mut v1099: u64;
	let mut v1102: u32;
	let mut v1103: u64;
	let mut v1106: u32;
	let mut v1107: u64;
	let mut v1110: u32;
	let mut v1111: u64;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1122: u32;
	let mut v1123: u64;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1130: u32;
	let mut v1131: u64;
	let mut v1134: u32;
	let mut v1135: u64;
	let mut v1138: u32;
	let mut v1139: u64;
	let mut v1142: u32;
	let mut v1143: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1148: u32;
	let mut v1149: u64;
	let mut v1151: u64;
	let mut v1155: u32;
	let mut v1160: u64;
	let mut v1161: u32;
	let mut v1162: u64;
	let mut v1165: u32;
	let mut v1166: u64;
	let mut v1169: u32;
	let mut v1170: u64;
	let mut v1173: u32;
	let mut v1174: u64;
	let mut v1177: u32;
	let mut v1178: u64;
	let mut v1181: u32;
	let mut v1182: u64;
	let mut v1185: u32;
	let mut v1186: u64;
	let mut v1189: u32;
	let mut v1190: u64;
	let mut v1193: u32;
	let mut v1194: u64;
	let mut v1197: u32;
	let mut v1198: u64;
	let mut v1201: u32;
	let mut v1202: u64;
	let mut v1205: u32;
	let mut v1206: u64;
	let mut v1209: u32;
	let mut v1210: u64;
	let mut v1213: u32;
	let mut v1214: u64;
	let mut v1217: u32;
	let mut v1218: u64;
	let mut v1221: u32;
	let mut v1222: u64;
	let mut v1225: u32;
	let mut v1226: u64;
	let mut v1229: u32;
	let mut v1230: u64;
	let mut v1233: u32;
	let mut v1234: u64;
	let mut v1237: u32;
	let mut v1238: u64;
	let mut v1241: u32;
	let mut v1242: u64;
	let mut v1245: u32;
	let mut v1246: u64;
	let mut v1249: u32;
	let mut v1250: u64;
	let mut v1253: u32;
	let mut v1254: u64;
	let mut v1257: u32;
	let mut v1258: u64;
	let mut v1261: u32;
	let mut v1262: u64;
	let mut v1265: u32;
	let mut v1266: u64;
	let mut v1269: u32;
	let mut v1270: u64;
	let mut v1273: u32;
	let mut v1274: u64;
	let mut v1277: u32;
	let mut v1278: u64;
	let mut v1281: u32;
	let mut v1282: u64;
	let mut v1285: u32;
	let mut v1286: u64;
	let mut v1289: u32;
	let mut v1290: u64;
	let mut v1291: u32;
	let mut v1292: u64;
	let mut v1294: u64;
	let mut v1298: u32;
	let mut v1303: u64;
	let mut v1304: u32;
	let mut v1305: u64;
	let mut v1308: u32;
	let mut v1309: u64;
	let mut v1312: u32;
	let mut v1313: u64;
	let mut v1316: u32;
	let mut v1317: u64;
	let mut v1320: u32;
	let mut v1321: u64;
	let mut v1324: u32;
	let mut v1325: u64;
	let mut v1328: u32;
	let mut v1329: u64;
	let mut v1332: u32;
	let mut v1333: u64;
	let mut v1336: u32;
	let mut v1337: u64;
	let mut v1340: u32;
	let mut v1341: u64;
	let mut v1344: u32;
	let mut v1345: u64;
	let mut v1348: u32;
	let mut v1349: u64;
	let mut v1352: u32;
	let mut v1353: u64;
	let mut v1356: u32;
	let mut v1357: u64;
	let mut v1360: u32;
	let mut v1361: u64;
	let mut v1364: u32;
	let mut v1365: u64;
	let mut v1368: u32;
	let mut v1369: u64;
	let mut v1372: u32;
	let mut v1373: u64;
	let mut v1376: u32;
	let mut v1377: u64;
	let mut v1380: u32;
	let mut v1381: u64;
	let mut v1384: u32;
	let mut v1385: u64;
	let mut v1388: u32;
	let mut v1389: u64;
	let mut v1392: u32;
	let mut v1393: u64;
	let mut v1396: u32;
	let mut v1397: u64;
	let mut v1400: u32;
	let mut v1401: u64;
	let mut v1404: u32;
	let mut v1405: u64;
	let mut v1408: u32;
	let mut v1409: u64;
	let mut v1412: u32;
	let mut v1413: u64;
	let mut v1416: u32;
	let mut v1417: u64;
	let mut v1420: u32;
	let mut v1421: u64;
	let mut v1424: u32;
	let mut v1425: u64;
	let mut v1428: u32;
	let mut v1429: u64;
	let mut v1432: u32;
	let mut v1433: u64;
	let mut v1434: u32;
	let mut v1435: u64;
	let mut v1437: u64;
	v41 = k;
	v93 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3 as u64)) as *const u32).read_unaligned();
	v97 = (fp as u64).wrapping_add(7936);
	v98 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v41, v97.wrapping_sub(v98));
	v101 = fla((fp as u64).wrapping_add(7936), 176);
	v102 = (l64(v101)[first(&v41) & 7] as u64);
	core::ptr::copy((v102 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	v105 = (((v97.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v106 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v41, a27);
	if ((v106 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v110 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v41, v106);
			v114 = a1.wrapping_add((((v106.wrapping_mul(v93) as u64)).wrapping_mul(4u64)));
			v117 = a2.wrapping_add(((v106.wrapping_mul(v95) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = a4.wrapping_add(v123);
			v125 = a5.wrapping_add(v123);
			v127 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v128 = (v127 != 0u32);
			if v128 {
				v135 = v128;
				break 'b5;
			} else {
				v132 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v133 = (v132 != 0u32);
				v135 = v133;
				break 'b5;
			}
		}
		if v135 {
			return ;
		} else {
			v140 = add_r(splat(a27.wrapping_sub(v110).wrapping_mul(8u32) as u32), a28);
			v145 = (((v124.wrapping_add((((0u32.wrapping_add(v96) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v147 = cge_r(v140, splat(v145 as u32));
			v148 = and_r(v41, v147);
			v149 = bic_r(v41, v148);
			v150 = any(&v149);
			if v150 {
				'b12: {
					v152 = v117.wrapping_add(16u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v159 = v114.wrapping_add(16u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v160);
						(((v161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v164 = (((v159 as u64)) as *const u32).read_unaligned();
						v165 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v164);
						(((v165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v168 = (((v159 as u64)) as *const u32).read_unaligned();
						v169 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v168);
						(((v169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v172 = (((v159 as u64)) as *const u32).read_unaligned();
						v173 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v172);
						(((v173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v176 = (((v159 as u64)) as *const u32).read_unaligned();
						v177 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v176);
						(((v177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v180 = (((v159 as u64)) as *const u32).read_unaligned();
						v181 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v180);
						(((v181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v184 = (((v159 as u64)) as *const u32).read_unaligned();
						v185 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v184);
						(((v185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v188 = (((v159 as u64)) as *const u32).read_unaligned();
						v189 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v188);
						(((v189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v192 = (((v159 as u64)) as *const u32).read_unaligned();
						v193 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v192);
						(((v193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v196 = (((v159 as u64)) as *const u32).read_unaligned();
						v197 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v196);
						(((v197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v200 = (((v159 as u64)) as *const u32).read_unaligned();
						v201 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v200);
						(((v201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v204 = (((v159 as u64)) as *const u32).read_unaligned();
						v205 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v204);
						(((v205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v208 = (((v159 as u64)) as *const u32).read_unaligned();
						v209 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v208);
						(((v209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v212 = (((v159 as u64)) as *const u32).read_unaligned();
						v213 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v212);
						(((v213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v216 = (((v159 as u64)) as *const u32).read_unaligned();
						v217 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v216);
						(((v217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v220 = (((v159 as u64)) as *const u32).read_unaligned();
						v221 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v220);
						(((v221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v224 = (((v159 as u64)) as *const u32).read_unaligned();
						v225 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v224);
						(((v225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v228 = (((v159 as u64)) as *const u32).read_unaligned();
						v229 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v228);
						(((v229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v232 = (((v159 as u64)) as *const u32).read_unaligned();
						v233 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v232);
						(((v233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v236 = (((v159 as u64)) as *const u32).read_unaligned();
						v237 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v236);
						(((v237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v240 = (((v159 as u64)) as *const u32).read_unaligned();
						v241 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v240);
						(((v241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v244 = (((v159 as u64)) as *const u32).read_unaligned();
						v245 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v244);
						(((v245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v248 = (((v159 as u64)) as *const u32).read_unaligned();
						v249 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v248);
						(((v249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v252 = (((v159 as u64)) as *const u32).read_unaligned();
						v253 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v252);
						(((v253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v256 = (((v159 as u64)) as *const u32).read_unaligned();
						v257 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v256);
						(((v257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v260 = (((v159 as u64)) as *const u32).read_unaligned();
						v261 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v260);
						(((v261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v264 = (((v159 as u64)) as *const u32).read_unaligned();
						v265 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v264);
						(((v265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v268 = (((v159 as u64)) as *const u32).read_unaligned();
						v269 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v268);
						(((v269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v272 = (((v159 as u64)) as *const u32).read_unaligned();
						v273 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v272);
						(((v273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v276 = (((v159 as u64)) as *const u32).read_unaligned();
						v277 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v276);
						(((v277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v280 = (((v159 as u64)) as *const u32).read_unaligned();
						v281 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v280);
						(((v281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v284 = (((v159 as u64)) as *const u32).read_unaligned();
						v285 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v284);
						(((v285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v288 = (((v159 as u64)) as *const u32).read_unaligned();
						v289 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v288);
						v290 = (((v159 as u64)) as *const u32).read_unaligned();
						v291 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v290);
						v293 = (((v291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v289, v293);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v297 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						v302 = v114.wrapping_add(20u64);
						v303 = (((v302 as u64)) as *const u32).read_unaligned();
						v304 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v303);
						(((v304.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v307 = (((v302 as u64)) as *const u32).read_unaligned();
						v308 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v307);
						(((v308.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v311 = (((v302 as u64)) as *const u32).read_unaligned();
						v312 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v311);
						(((v312.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v315 = (((v302 as u64)) as *const u32).read_unaligned();
						v316 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v315);
						(((v316.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v319 = (((v302 as u64)) as *const u32).read_unaligned();
						v320 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v319);
						(((v320.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v323 = (((v302 as u64)) as *const u32).read_unaligned();
						v324 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v323);
						(((v324.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v327 = (((v302 as u64)) as *const u32).read_unaligned();
						v328 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v327);
						(((v328.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v331 = (((v302 as u64)) as *const u32).read_unaligned();
						v332 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v331);
						(((v332.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v335 = (((v302 as u64)) as *const u32).read_unaligned();
						v336 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v335);
						(((v336.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v339 = (((v302 as u64)) as *const u32).read_unaligned();
						v340 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v339);
						(((v340.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v343 = (((v302 as u64)) as *const u32).read_unaligned();
						v344 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v343);
						(((v344.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v347 = (((v302 as u64)) as *const u32).read_unaligned();
						v348 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v347);
						(((v348.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v351 = (((v302 as u64)) as *const u32).read_unaligned();
						v352 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v351);
						(((v352.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v355 = (((v302 as u64)) as *const u32).read_unaligned();
						v356 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v355);
						(((v356.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v359 = (((v302 as u64)) as *const u32).read_unaligned();
						v360 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v359);
						(((v360.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v363 = (((v302 as u64)) as *const u32).read_unaligned();
						v364 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v363);
						(((v364.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v367 = (((v302 as u64)) as *const u32).read_unaligned();
						v368 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v367);
						(((v368.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v371 = (((v302 as u64)) as *const u32).read_unaligned();
						v372 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v371);
						(((v372.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v375 = (((v302 as u64)) as *const u32).read_unaligned();
						v376 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v375);
						(((v376.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v379 = (((v302 as u64)) as *const u32).read_unaligned();
						v380 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v379);
						(((v380.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v383 = (((v302 as u64)) as *const u32).read_unaligned();
						v384 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v383);
						(((v384.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v387 = (((v302 as u64)) as *const u32).read_unaligned();
						v388 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v387);
						(((v388.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v391 = (((v302 as u64)) as *const u32).read_unaligned();
						v392 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v391);
						(((v392.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v395 = (((v302 as u64)) as *const u32).read_unaligned();
						v396 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v395);
						(((v396.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v399 = (((v302 as u64)) as *const u32).read_unaligned();
						v400 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v399);
						(((v400.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v403 = (((v302 as u64)) as *const u32).read_unaligned();
						v404 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v403);
						(((v404.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v407 = (((v302 as u64)) as *const u32).read_unaligned();
						v408 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v407);
						(((v408.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v411 = (((v302 as u64)) as *const u32).read_unaligned();
						v412 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v411);
						(((v412.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v415 = (((v302 as u64)) as *const u32).read_unaligned();
						v416 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v415);
						(((v416.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v419 = (((v302 as u64)) as *const u32).read_unaligned();
						v420 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v419);
						(((v420.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v423 = (((v302 as u64)) as *const u32).read_unaligned();
						v424 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v423);
						(((v424.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v427 = (((v302 as u64)) as *const u32).read_unaligned();
						v428 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v427);
						(((v428.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v431 = (((v302 as u64)) as *const u32).read_unaligned();
						v432 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v431);
						v433 = (((v302 as u64)) as *const u32).read_unaligned();
						v434 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v433);
						v436 = (((v434.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v432, v436);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v440 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v440.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						v445 = v114.wrapping_add(24u64);
						v446 = (((v445 as u64)) as *const u32).read_unaligned();
						v447 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v446);
						(((v447.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
						v450 = (((v445 as u64)) as *const u32).read_unaligned();
						v451 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v450);
						(((v451.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v454 = (((v445 as u64)) as *const u32).read_unaligned();
						v455 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v454);
						(((v455.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v458 = (((v445 as u64)) as *const u32).read_unaligned();
						v459 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v458);
						(((v459.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v462 = (((v445 as u64)) as *const u32).read_unaligned();
						v463 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v462);
						(((v463.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v466 = (((v445 as u64)) as *const u32).read_unaligned();
						v467 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v466);
						(((v467.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v470 = (((v445 as u64)) as *const u32).read_unaligned();
						v471 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v470);
						(((v471.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v474 = (((v445 as u64)) as *const u32).read_unaligned();
						v475 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v474);
						(((v475.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v478 = (((v445 as u64)) as *const u32).read_unaligned();
						v479 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v478);
						(((v479.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v482 = (((v445 as u64)) as *const u32).read_unaligned();
						v483 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v482);
						(((v483.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v486 = (((v445 as u64)) as *const u32).read_unaligned();
						v487 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v486);
						(((v487.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v490 = (((v445 as u64)) as *const u32).read_unaligned();
						v491 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v490);
						(((v491.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v494 = (((v445 as u64)) as *const u32).read_unaligned();
						v495 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v494);
						(((v495.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
						v498 = (((v445 as u64)) as *const u32).read_unaligned();
						v499 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v498);
						(((v499.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
						v502 = (((v445 as u64)) as *const u32).read_unaligned();
						v503 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v502);
						(((v503.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v506 = (((v445 as u64)) as *const u32).read_unaligned();
						v507 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v506);
						(((v507.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v510 = (((v445 as u64)) as *const u32).read_unaligned();
						v511 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v510);
						(((v511.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v514 = (((v445 as u64)) as *const u32).read_unaligned();
						v515 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v514);
						(((v515.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v518 = (((v445 as u64)) as *const u32).read_unaligned();
						v519 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v518);
						(((v519.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v522 = (((v445 as u64)) as *const u32).read_unaligned();
						v523 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v522);
						(((v523.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v526 = (((v445 as u64)) as *const u32).read_unaligned();
						v527 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v526);
						(((v527.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v530 = (((v445 as u64)) as *const u32).read_unaligned();
						v531 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v530);
						(((v531.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v534 = (((v445 as u64)) as *const u32).read_unaligned();
						v535 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v534);
						(((v535.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v538 = (((v445 as u64)) as *const u32).read_unaligned();
						v539 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v538);
						(((v539.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v542 = (((v445 as u64)) as *const u32).read_unaligned();
						v543 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v542);
						(((v543.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v546 = (((v445 as u64)) as *const u32).read_unaligned();
						v547 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v546);
						(((v547.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v550 = (((v445 as u64)) as *const u32).read_unaligned();
						v551 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v550);
						(((v551.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v554 = (((v445 as u64)) as *const u32).read_unaligned();
						v555 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v554);
						(((v555.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v558 = (((v445 as u64)) as *const u32).read_unaligned();
						v559 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v558);
						(((v559.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v562 = (((v445 as u64)) as *const u32).read_unaligned();
						v563 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v562);
						(((v563.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v566 = (((v445 as u64)) as *const u32).read_unaligned();
						v567 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v566);
						(((v567.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v570 = (((v445 as u64)) as *const u32).read_unaligned();
						v571 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v570);
						(((v571.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v574 = (((v445 as u64)) as *const u32).read_unaligned();
						v575 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v574);
						v576 = (((v445 as u64)) as *const u32).read_unaligned();
						v577 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v576);
						v579 = (((v577.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v575, v579);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v583 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v583.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						v588 = v114.wrapping_add(28u64);
						v589 = (((v588 as u64)) as *const u32).read_unaligned();
						v590 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v589);
						(((v590.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v593 = (((v588 as u64)) as *const u32).read_unaligned();
						v594 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v593);
						(((v594.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v597 = (((v588 as u64)) as *const u32).read_unaligned();
						v598 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v597);
						(((v598.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v601 = (((v588 as u64)) as *const u32).read_unaligned();
						v602 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v601);
						(((v602.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v605 = (((v588 as u64)) as *const u32).read_unaligned();
						v606 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v605);
						(((v606.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v609 = (((v588 as u64)) as *const u32).read_unaligned();
						v610 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v609);
						(((v610.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v613 = (((v588 as u64)) as *const u32).read_unaligned();
						v614 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v613);
						(((v614.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v617 = (((v588 as u64)) as *const u32).read_unaligned();
						v618 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v617);
						(((v618.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v621 = (((v588 as u64)) as *const u32).read_unaligned();
						v622 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v621);
						(((v622.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v625 = (((v588 as u64)) as *const u32).read_unaligned();
						v626 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v625);
						(((v626.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v629 = (((v588 as u64)) as *const u32).read_unaligned();
						v630 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v629);
						(((v630.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v633 = (((v588 as u64)) as *const u32).read_unaligned();
						v634 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v633);
						(((v634.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v637 = (((v588 as u64)) as *const u32).read_unaligned();
						v638 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v637);
						(((v638.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v641 = (((v588 as u64)) as *const u32).read_unaligned();
						v642 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v641);
						(((v642.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v645 = (((v588 as u64)) as *const u32).read_unaligned();
						v646 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v645);
						(((v646.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v649 = (((v588 as u64)) as *const u32).read_unaligned();
						v650 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v649);
						(((v650.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v653 = (((v588 as u64)) as *const u32).read_unaligned();
						v654 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v653);
						(((v654.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v657 = (((v588 as u64)) as *const u32).read_unaligned();
						v658 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v657);
						(((v658.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v661 = (((v588 as u64)) as *const u32).read_unaligned();
						v662 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v661);
						(((v662.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v665 = (((v588 as u64)) as *const u32).read_unaligned();
						v666 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v665);
						(((v666.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v669 = (((v588 as u64)) as *const u32).read_unaligned();
						v670 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v669);
						(((v670.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v673 = (((v588 as u64)) as *const u32).read_unaligned();
						v674 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v673);
						(((v674.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v677 = (((v588 as u64)) as *const u32).read_unaligned();
						v678 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v677);
						(((v678.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v681 = (((v588 as u64)) as *const u32).read_unaligned();
						v682 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v681);
						(((v682.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v685 = (((v588 as u64)) as *const u32).read_unaligned();
						v686 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v685);
						(((v686.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v689 = (((v588 as u64)) as *const u32).read_unaligned();
						v690 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v689);
						(((v690.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v693 = (((v588 as u64)) as *const u32).read_unaligned();
						v694 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v693);
						(((v694.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v697 = (((v588 as u64)) as *const u32).read_unaligned();
						v698 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v697);
						(((v698.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v701 = (((v588 as u64)) as *const u32).read_unaligned();
						v702 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v701);
						(((v702.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v705 = (((v588 as u64)) as *const u32).read_unaligned();
						v706 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v705);
						(((v706.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v709 = (((v588 as u64)) as *const u32).read_unaligned();
						v710 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v709);
						(((v710.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v713 = (((v588 as u64)) as *const u32).read_unaligned();
						v714 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v713);
						(((v714.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v717 = (((v588 as u64)) as *const u32).read_unaligned();
						v718 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v717);
						v719 = (((v588 as u64)) as *const u32).read_unaligned();
						v720 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v719);
						v722 = (((v720.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v718, v722);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v726 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v726.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						v731 = v114.wrapping_add(32u64);
						v732 = (((v731 as u64)) as *const u32).read_unaligned();
						v733 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v732);
						(((v733.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v736 = (((v731 as u64)) as *const u32).read_unaligned();
						v737 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v736);
						(((v737.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v740 = (((v731 as u64)) as *const u32).read_unaligned();
						v741 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v740);
						(((v741.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v744 = (((v731 as u64)) as *const u32).read_unaligned();
						v745 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v744);
						(((v745.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v748 = (((v731 as u64)) as *const u32).read_unaligned();
						v749 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v748);
						(((v749.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v752 = (((v731 as u64)) as *const u32).read_unaligned();
						v753 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v752);
						(((v753.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v756 = (((v731 as u64)) as *const u32).read_unaligned();
						v757 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v756);
						(((v757.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v760 = (((v731 as u64)) as *const u32).read_unaligned();
						v761 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v760);
						(((v761.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v764 = (((v731 as u64)) as *const u32).read_unaligned();
						v765 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v764);
						(((v765.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v768 = (((v731 as u64)) as *const u32).read_unaligned();
						v769 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v768);
						(((v769.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v772 = (((v731 as u64)) as *const u32).read_unaligned();
						v773 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v772);
						(((v773.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v776 = (((v731 as u64)) as *const u32).read_unaligned();
						v777 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v776);
						(((v777.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v780 = (((v731 as u64)) as *const u32).read_unaligned();
						v781 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v780);
						(((v781.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v784 = (((v731 as u64)) as *const u32).read_unaligned();
						v785 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v784);
						(((v785.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v788 = (((v731 as u64)) as *const u32).read_unaligned();
						v789 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v788);
						(((v789.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v792 = (((v731 as u64)) as *const u32).read_unaligned();
						v793 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v792);
						(((v793.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v796 = (((v731 as u64)) as *const u32).read_unaligned();
						v797 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v796);
						(((v797.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v800 = (((v731 as u64)) as *const u32).read_unaligned();
						v801 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v800);
						(((v801.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v804 = (((v731 as u64)) as *const u32).read_unaligned();
						v805 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v804);
						(((v805.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v808 = (((v731 as u64)) as *const u32).read_unaligned();
						v809 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v808);
						(((v809.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v812 = (((v731 as u64)) as *const u32).read_unaligned();
						v813 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v812);
						(((v813.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v816 = (((v731 as u64)) as *const u32).read_unaligned();
						v817 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v816);
						(((v817.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v820 = (((v731 as u64)) as *const u32).read_unaligned();
						v821 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v820);
						(((v821.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v824 = (((v731 as u64)) as *const u32).read_unaligned();
						v825 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v824);
						(((v825.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v828 = (((v731 as u64)) as *const u32).read_unaligned();
						v829 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v828);
						(((v829.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v832 = (((v731 as u64)) as *const u32).read_unaligned();
						v833 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v832);
						(((v833.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v836 = (((v731 as u64)) as *const u32).read_unaligned();
						v837 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v836);
						(((v837.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v840 = (((v731 as u64)) as *const u32).read_unaligned();
						v841 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v840);
						(((v841.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v844 = (((v731 as u64)) as *const u32).read_unaligned();
						v845 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v844);
						(((v845.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v848 = (((v731 as u64)) as *const u32).read_unaligned();
						v849 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v848);
						(((v849.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v852 = (((v731 as u64)) as *const u32).read_unaligned();
						v853 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v852);
						(((v853.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v856 = (((v731 as u64)) as *const u32).read_unaligned();
						v857 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v856);
						(((v857.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v860 = (((v731 as u64)) as *const u32).read_unaligned();
						v861 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v860);
						v862 = (((v731 as u64)) as *const u32).read_unaligned();
						v863 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v862);
						v865 = (((v863.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v861, v865);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v869 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v869.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						v874 = v114.wrapping_add(36u64);
						v875 = (((v874 as u64)) as *const u32).read_unaligned();
						v876 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v875);
						(((v876.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
						v879 = (((v874 as u64)) as *const u32).read_unaligned();
						v880 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v879);
						(((v880.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v883 = (((v874 as u64)) as *const u32).read_unaligned();
						v884 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v883);
						(((v884.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v887 = (((v874 as u64)) as *const u32).read_unaligned();
						v888 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v887);
						(((v888.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v891 = (((v874 as u64)) as *const u32).read_unaligned();
						v892 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v891);
						(((v892.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v895 = (((v874 as u64)) as *const u32).read_unaligned();
						v896 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v895);
						(((v896.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v899 = (((v874 as u64)) as *const u32).read_unaligned();
						v900 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v899);
						(((v900.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v903 = (((v874 as u64)) as *const u32).read_unaligned();
						v904 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v903);
						(((v904.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v907 = (((v874 as u64)) as *const u32).read_unaligned();
						v908 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v907);
						(((v908.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
						v911 = (((v874 as u64)) as *const u32).read_unaligned();
						v912 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v911);
						(((v912.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v915 = (((v874 as u64)) as *const u32).read_unaligned();
						v916 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v915);
						(((v916.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v919 = (((v874 as u64)) as *const u32).read_unaligned();
						v920 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v919);
						(((v920.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v923 = (((v874 as u64)) as *const u32).read_unaligned();
						v924 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v923);
						(((v924.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
						v927 = (((v874 as u64)) as *const u32).read_unaligned();
						v928 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v927);
						(((v928.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v931 = (((v874 as u64)) as *const u32).read_unaligned();
						v932 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v931);
						(((v932.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v935 = (((v874 as u64)) as *const u32).read_unaligned();
						v936 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v935);
						(((v936.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v939 = (((v874 as u64)) as *const u32).read_unaligned();
						v940 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v939);
						(((v940.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v943 = (((v874 as u64)) as *const u32).read_unaligned();
						v944 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v943);
						(((v944.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v947 = (((v874 as u64)) as *const u32).read_unaligned();
						v948 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v947);
						(((v948.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v951 = (((v874 as u64)) as *const u32).read_unaligned();
						v952 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v951);
						(((v952.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v955 = (((v874 as u64)) as *const u32).read_unaligned();
						v956 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v955);
						(((v956.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v959 = (((v874 as u64)) as *const u32).read_unaligned();
						v960 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v959);
						(((v960.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v963 = (((v874 as u64)) as *const u32).read_unaligned();
						v964 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v963);
						(((v964.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v967 = (((v874 as u64)) as *const u32).read_unaligned();
						v968 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v967);
						(((v968.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v971 = (((v874 as u64)) as *const u32).read_unaligned();
						v972 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v971);
						(((v972.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v975 = (((v874 as u64)) as *const u32).read_unaligned();
						v976 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v975);
						(((v976.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v979 = (((v874 as u64)) as *const u32).read_unaligned();
						v980 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v979);
						(((v980.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v983 = (((v874 as u64)) as *const u32).read_unaligned();
						v984 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v983);
						(((v984.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v987 = (((v874 as u64)) as *const u32).read_unaligned();
						v988 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v987);
						(((v988.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v991 = (((v874 as u64)) as *const u32).read_unaligned();
						v992 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v991);
						(((v992.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v995 = (((v874 as u64)) as *const u32).read_unaligned();
						v996 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v995);
						(((v996.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v999 = (((v874 as u64)) as *const u32).read_unaligned();
						v1000 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v999);
						(((v1000.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1003 = (((v874 as u64)) as *const u32).read_unaligned();
						v1004 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1003);
						v1005 = (((v874 as u64)) as *const u32).read_unaligned();
						v1006 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v1005);
						v1008 = (((v1006.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v1004, v1008);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1012 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1012.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						v1017 = v114.wrapping_add(40u64);
						v1018 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1019 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1018);
						(((v1019.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1022 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1023 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1022);
						(((v1023.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1026 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1027 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1026);
						(((v1027.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1030 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1031 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1030);
						(((v1031.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1034 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1035 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1034);
						(((v1035.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1038 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1039 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1038);
						(((v1039.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1042 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1043 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1042);
						(((v1043.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1046 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1047 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1046);
						(((v1047.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1050 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1051 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1050);
						(((v1051.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1054 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1055 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1054);
						(((v1055.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1058 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1059 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1058);
						(((v1059.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1062 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1063 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1062);
						(((v1063.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1066 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1067 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1066);
						(((v1067.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1070 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1071 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1070);
						(((v1071.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1074 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1075 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1074);
						(((v1075.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1078 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1079 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1078);
						(((v1079.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1082 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1083 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1082);
						(((v1083.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1086 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1087 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1086);
						(((v1087.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1090 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1091 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1090);
						(((v1091.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1094 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1095 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1094);
						(((v1095.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1098 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1099 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1098);
						(((v1099.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1102 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1103 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1102);
						(((v1103.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1106 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1107 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1106);
						(((v1107.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1110 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1111 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1110);
						(((v1111.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1114 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1115 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1114);
						(((v1115.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1118 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1119 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1118);
						(((v1119.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1122 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1123 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1122);
						(((v1123.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1126 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1127 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1126);
						(((v1127.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1130 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1131 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1130);
						(((v1131.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1134 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1135 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1134);
						(((v1135.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1138 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1139 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1138);
						(((v1139.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1142 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1143 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1142);
						(((v1143.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1146 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1147 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1146);
						v1148 = (((v1017 as u64)) as *const u32).read_unaligned();
						v1149 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v1148);
						v1151 = (((v1149.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v1147, v1151);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				'b33: {
					v1155 = (((v152 as u64)) as *const u32).read_unaligned();
					if ((((v1155.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
						v1160 = v114.wrapping_add(44u64);
						v1161 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1162 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1161);
						(((v1162.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
						v1165 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1166 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1165);
						(((v1166.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1169 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1170 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1169);
						(((v1170.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1173 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1174 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1173);
						(((v1174.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1177 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1178 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1177);
						(((v1178.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1181 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1182 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1181);
						(((v1182.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1185 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1186 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1185);
						(((v1186.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1189 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1190 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1189);
						(((v1190.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1193 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1194 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1193);
						(((v1194.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1197 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1198 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1197);
						(((v1198.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1201 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1202 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1201);
						(((v1202.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1205 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1206 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1205);
						(((v1206.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1209 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1210 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1209);
						(((v1210.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
						v1213 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1214 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1213);
						(((v1214.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1217 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1218 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1217);
						(((v1218.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1221 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1222 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1221);
						(((v1222.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1225 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1226 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1225);
						(((v1226.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1229 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1230 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1229);
						(((v1230.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1233 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1234 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1233);
						(((v1234.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1237 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1238 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1237);
						(((v1238.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1241 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1242 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1241);
						(((v1242.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1245 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1246 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1245);
						(((v1246.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1249 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1250 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1249);
						(((v1250.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1253 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1254 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1253);
						(((v1254.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1257 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1258 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1257);
						(((v1258.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1261 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1262 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1261);
						(((v1262.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1265 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1266 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1265);
						(((v1266.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1269 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1270 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1269);
						(((v1270.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1273 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1274 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1273);
						(((v1274.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1277 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1278 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1277);
						(((v1278.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1281 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1282 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1281);
						(((v1282.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1285 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1286 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1285);
						(((v1286.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
						v1289 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1290 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1289);
						v1291 = (((v1160 as u64)) as *const u32).read_unaligned();
						v1292 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v1291);
						v1294 = (((v1292.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v1290, v1294);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v1298 = (((v152 as u64)) as *const u32).read_unaligned();
				if ((((v1298.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
					v1303 = v114.wrapping_add(48u64);
					v1304 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1305 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1304);
					(((v1305.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v1308 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1309 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1308);
					(((v1309.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1312 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1313 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1312);
					(((v1313.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1316 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1317 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1316);
					(((v1317.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1320 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1321 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1320);
					(((v1321.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1324 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1325 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1324);
					(((v1325.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1328 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1329 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1328);
					(((v1329.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1332 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1333 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1332);
					(((v1333.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1336 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1337 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1336);
					(((v1337.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1340 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1341 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1340);
					(((v1341.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1344 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1345 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1344);
					(((v1345.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1348 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1349 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1348);
					(((v1349.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1352 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1353 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1352);
					(((v1353.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v1356 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1357 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1356);
					(((v1357.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v1360 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1361 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1360);
					(((v1361.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1364 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1365 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1364);
					(((v1365.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1368 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1369 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1368);
					(((v1369.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1372 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1373 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1372);
					(((v1373.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1376 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1377 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1376);
					(((v1377.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1380 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1381 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1380);
					(((v1381.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1384 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1385 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1384);
					(((v1385.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1388 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1389 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1388);
					(((v1389.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1392 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1393 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1392);
					(((v1393.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1396 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1397 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1396);
					(((v1397.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1400 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1401 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1400);
					(((v1401.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1404 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1405 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1404);
					(((v1405.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1408 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1409 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1408);
					(((v1409.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1412 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1413 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1412);
					(((v1413.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1416 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1417 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1416);
					(((v1417.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1420 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1421 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1420);
					(((v1421.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1424 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1425 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1424);
					(((v1425.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1428 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1429 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1428);
					(((v1429.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1432 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1433 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v149, v97, v1432);
					v1434 = (((v1303 as u64)) as *const u32).read_unaligned();
					v1435 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v149, v105, v1434);
					v1437 = (((v1435.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v149, v1433, v1437);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35c14775f69a27f9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v49: R<4>;
	let mut v51: u64;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v70: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v1, 0u32, splat(v12 as u32), v6);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v43 = clt_r(splat(v32 as u32), a3);
						v44 = and_r(v31, v43);
						v45 = any(&v44);
						if v45 {
							v49 = lda_u64(add64(a0, splat64(280u64 as u64)), v44);
							v51 = (4u32.wrapping_mul(v32) as u64);
							v55 = i0e3adb03cd4f352b(cx, fp.wrapping_add(4608), v44, a1, a2, and_r((lo::<2, 4>(shr64(v49, (v51 as u32) % 64))), splat(15u32 as u32)));
							v56 = ie8f48420da6e021b(cx, fp.wrapping_add(4608), v44, a0, v32);
							v58 = ne64(v55, v56);
							v59 = and_r(v44, v58);
							v61 = lt64s(v55, v56);
							v62 = bic_r(v59, v61);
							v64 = bsl_r(v59, bsl_r(v62, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v33);
							v65 = orr_r(v34, v59);
							v66 = bic_r(v44, v65);
							v67 = any(&v66);
							if v67 {
								v70 = v32.wrapping_add(1u32);
								(v31, v32, v33, v34) = (v66, v70, v64, v65);
								continue 'l3;
							} else {
								(v37, v38) = (v65, v64);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v1, v37);
				v40 = bsl_r(v39, splat((0i64 as i32) as u32), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = i6f5bc68396d34b7a(cx, fp.wrapping_add(0), v1, v15, v19, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35c39a42a0e1fc7b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		ic4b0088e2dc91b26(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		v20 = (fp as u64).wrapping_add(29184);
		i19f34fa7df511e7d(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_given`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35cccfa85a9f7da2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32_o(add64(v29, cat_w(add_r(a3, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
		v34 = i8096fd2ab1584026(cx, fp.wrapping_add(11776), v4, v27, v33);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32_o(add64(v42, splat64(324u64 as u64)), v37);
			v51 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v44, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v58 = lda_u32_o(add64(a2, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v60 = bsl_r(v37, cne_r(v58, v34), v35);
			v63 = v60;
			break 'b3;
		} else {
			v63 = v35;
			break 'b3;
		}
	}
	'b6: {
		v64 = v63;
		v65 = bic_r(v4, v64);
		v66 = any(&v65);
		if v66 {
			v68 = add64(a0, splat64(200u64 as u64));
			v69 = add64(a0, splat64(192u64 as u64));
			v70 = lda_u64(v69, v65);
			v71 = lda_u64(v69, v65);
			v73 = lda_u32_o(add64(v71, splat64(324u64 as u64)), v65);
			v80 = lda_u32_o(add64(v70, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v65);
			v81 = i6a4d59365a296a3e(cx, fp.wrapping_add(11776), v65, v68, v80);
			v83 = bsl_r(v65, ceq_r(v81, R([vdupq_n_u32(0); 2])), v63);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v63;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v92 = lda_u64(v26, v89);
			v99 = lda_u32_o(add64(v92, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v89);
			v100 = add64(a0, splat64(192u64 as u64));
			v101 = lda_u64(v100, v89);
			v102 = lda_u64(v100, v89);
			v104 = lda_u32_o(add64(v102, splat64(324u64 as u64)), v89);
			v111 = lda_u32_o(add64(v101, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v104, a1), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v89);
			v113 = ceq_r(v99, splat(4294967295u32 as u32));
			v114 = and_r(v89, v113);
			v115 = orr_r(v88, v114);
			v116 = bic_r(v89, v115);
			v117 = any(&v116);
			if v117 {
				(v124, v125, v126, v127) = (v116, 0u32, splat(if false { u32::MAX } else { 0 }), v115);
				'l12: loop {
					'b17: {
						v128 = any(&v124);
						if v128 {
							v135 = lda_u64(v28, v124);
							v139 = lda_u32(add64(v135, cat_w(add_r(a3, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v124);
							v141 = clt_r(splat(v125 as u32), v139);
							v142 = and_r(v124, v141);
							v143 = any(&v142);
							if v143 {
								'b20: {
									v149 = add_r(a3, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v125))) as u32));
									v150 = lda_u64(v28, v142);
									v153 = lda_u32(add64(v150, cat_w(v149, R([vdupq_n_u32(0); 2]))), v142);
									v154 = ceq_r(v153, splat(3u32 as u32));
									v155 = v154;
									v156 = and_r(v142, v155);
									v157 = any(&v156);
									if v157 {
										v160 = lda_u64(v26, v156);
										v161 = ib509142a5acc4f49(cx, fp.wrapping_add(11776), v156, a0, v160, v34, v99, v111, splat(v125 as u32));
										v162 = lda_u64(v26, v156);
										v163 = lda_u64(v28, v156);
										v167 = lda_u32(add64(v163, cat_w(add_r(v149, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v156);
										v170 = ib509142a5acc4f49(cx, fp.wrapping_add(11776), v156, a0, v162, v34, v99, v111, and_r(R(core::array::from_fn(|r| vshlq_u32(v167.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v172 = bsl_r(v156, ne64(v161, v170), v154);
										v175 = v172;
										break 'b20;
									} else {
										v175 = v154;
										break 'b20;
									}
								}
								'b25: {
									v176 = v175;
									v177 = and_r(v142, v176);
									v178 = bsl_r(v177, splat(if false { u32::MAX } else { 0 }), v126);
									v179 = orr_r(v127, v177);
									v180 = bic_r(v142, v179);
									v181 = any(&v180);
									if v181 {
										'b26: {
											v183 = ceq_r(v153, splat(4u32 as u32));
											v185 = orr_r(v183, ceq_r(v153, splat(5u32 as u32)));
											v186 = v185;
											v187 = and_r(v180, v186);
											v188 = any(&v187);
											if v188 {
												v196 = lda_u64(v26, v187);
												v197 = ib509142a5acc4f49(cx, fp.wrapping_add(11776), v187, a0, v196, v34, v99, v111, splat(v125 as u32));
												v198 = lda_u64(v28, v187);
												v202 = lda_u32(add64(v198, cat_w(add_r(v149, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
												v203 = cat_w(v202, R([vdupq_n_u32(0); 2]));
												v207 = lda_u32(add64(v198, cat_w(add_r(v149, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v187);
												v213 = bsl_r(v187, ne64(v197, orr_r(v203, shl64(cat_w(v207, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v185);
												v216 = v213;
												break 'b26;
											} else {
												v216 = v185;
												break 'b26;
											}
										}
										v217 = v216;
										v218 = and_r(v180, v217);
										v219 = bsl_r(v218, splat(if false { u32::MAX } else { 0 }), v178);
										v220 = orr_r(v179, v218);
										(v191, v192) = (v220, v219);
										break 'b25;
									} else {
										(v191, v192) = (v179, v178);
										break 'b25;
									}
								}
								v193 = bic_r(v142, v191);
								v194 = any(&v193);
								if v194 {
									v222 = v125.wrapping_add(1u32);
									(v124, v125, v126, v127) = (v193, v222, v192, v191);
									continue 'l12;
								} else {
									(v130, v131) = (v191, v192);
									break 'b17;
								}
							} else {
								(v130, v131) = (v127, v126);
								break 'b17;
							}
						} else {
							(v130, v131) = (v127, v126);
							break 'b17;
						}
					}
					v132 = bic_r(v116, v130);
					v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v131);
					v120 = v133;
					break 'b11;
				}
			} else {
				v120 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v120 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v120;
}

/// `wave_semi_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35da4c868a58db2b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ied686c66cd9b5029(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i35ed7c8d0994ce53(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		v13 = (fp as u64).wrapping_add(46080);
		ic4b0088e2dc91b26(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(23296);
		v22 = (fp as u64).wrapping_add(29184);
		i19f34fa7df511e7d(cx, fp.wrapping_add(26112), v3, v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = if4efe24dd03617c6(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i363d5ab1c171655f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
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
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i65f176a58fd6c97a(cx, fp.wrapping_add(2560), v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3641076c5fafb3d3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: i32;
	let mut v31: R<2>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<2>;
	let mut v41: R<2>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = if8995b9f5ee07487(cx, fp.wrapping_add(4608), v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v1, a0, v17);
					if ((v27 != v28)) {
						'b10: {
							if ((v27 < v28)) {
								v48 = (-1i64 as i32);
								break 'b10;
							} else {
								v48 = (1i64 as i32);
								break 'b10;
							}
						}
						v49 = orr_r(v18, v1);
						(v41, v42) = (v49, v48);
						break 'b9;
					} else {
						(v41, v42) = (v18, v19);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = any(&v43);
				if v44 {
					v51 = v17.wrapping_add(1u32);
					if v44 {
						if ((v51 < a3)) {
							(v17, v18, v19) = (v51, v41, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v41, v42);
							break 'b4;
						}
					} else {
						(v31, v32) = (v41, v42);
						break 'b4;
					}
				} else {
					(v31, v32) = (v41, v42);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v7, v14);
			break 'b4;
		}
	}
	v33 = bic_r(v1, v31);
	return (if any(&v33) { (0i64 as i32) } else { v32 });
}

/// `clif_rel_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36518ad62d7e5d56(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<2, 4>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32_o(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32_o(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32_o(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32_o(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 2]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32_o(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 2]))), v46);
				v76 = lda_u32_o(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 2]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i96f5479b9f344665(cx, fp.wrapping_add(0), v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `extra_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i369cbca8a4cce34e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: u8;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

