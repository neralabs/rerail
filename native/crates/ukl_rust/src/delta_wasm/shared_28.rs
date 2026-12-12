//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_analyse`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4d90af107883c602(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v42: u32;
	let mut v52: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v73: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v276: bool;
	let mut v152: bool;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v278: R<4>;
	let mut v164: bool;
	let mut v154: R<2>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v360: R<2>;
	let mut v361: u32;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<4>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v256: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v364: bool;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: bool;
	let mut v305: R<2>;
	let mut v312: R<2>;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v308: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v186: u32;
	let mut v187: i64;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v315: bool;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v377: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v384: R<4>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v317: R<2>;
	let mut v355: R<2>;
	let mut v393: bool;
	let mut v200: u32;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v323: R<4>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v340: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<4>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v434: R<2>;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v555: R<2>;
	let mut v556: u32;
	let mut v557: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v352: u32;
	let mut v439: bool;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v558: bool;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v543: R<4>;
	let mut v544: R<4>;
	let mut v545: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: bool;
	let mut v560: R<2>;
	let mut v1192: u32;
	let mut v447: R<4>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v578: R<4>;
	let mut v581: R<4>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v465: R<2>;
	let mut v466: u32;
	let mut v467: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v590: bool;
	let mut v648: R<4>;
	let mut v651: R<4>;
	let mut v654: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<4>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<4>;
	let mut v661: R<2>;
	let mut v468: bool;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v602: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v592: R<2>;
	let mut v668: bool;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v470: R<2>;
	let mut v540: u32;
	let mut v610: R<4>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: bool;
	let mut v593: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v670: R<4>;
	let mut v1077: R<4>;
	let mut v1080: R<4>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1086: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v617: R<4>;
	let mut v619: R<2>;
	let mut v622: R<2>;
	let mut v645: u32;
	let mut v680: R<4>;
	let mut v681: R<4>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v1089: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: R<2>;
	let mut v1092: R<2>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v511: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v698: R<2>;
	let mut v699: u32;
	let mut v700: R<4>;
	let mut v694: R<4>;
	let mut v746: R<2>;
	let mut v747: R<4>;
	let mut v748: R<4>;
	let mut v1150: bool;
	let mut v1093: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1104: R<2>;
	let mut v1105: R<2>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1115: R<2>;
	let mut v1117: R<4>;
	let mut v1118: R<2>;
	let mut v1121: R<2>;
	let mut v1125: R<2>;
	let mut v1129: R<2>;
	let mut v1133: R<2>;
	let mut v1137: R<2>;
	let mut v1141: R<2>;
	let mut v1143: R<4>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v627: R<2>;
	let mut v628: u32;
	let mut v629: R<2>;
	let mut v632: R<4>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v701: bool;
	let mut v695: R<2>;
	let mut v696: bool;
	let mut v749: bool;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1155: bool;
	let mut v502: u32;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: bool;
	let mut v741: R<2>;
	let mut v752: R<4>;
	let mut v754: R<4>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: bool;
	let mut v1158: R<4>;
	let mut v1159: R<2>;
	let mut v1160: R<2>;
	let mut v1161: R<2>;
	let mut v1162: bool;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v534: R<4>;
	let mut v535: R<4>;
	let mut v537: R<2>;
	let mut v642: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: bool;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<4>;
	let mut v766: R<4>;
	let mut v769: R<2>;
	let mut v773: R<4>;
	let mut v774: R<4>;
	let mut v777: R<4>;
	let mut v780: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v1165: R<4>;
	let mut v1167: R<2>;
	let mut v1170: R<2>;
	let mut v717: R<2>;
	let mut v718: u32;
	let mut v719: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v727: R<2>;
	let mut v786: bool;
	let mut v917: R<2>;
	let mut v918: u32;
	let mut v919: R<2>;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: bool;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<4>;
	let mut v734: R<4>;
	let mut v735: R<2>;
	let mut v736: bool;
	let mut v797: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: bool;
	let mut v788: R<2>;
	let mut v920: bool;
	let mut v1175: R<4>;
	let mut v1176: R<2>;
	let mut v1178: R<2>;
	let mut v1181: R<2>;
	let mut v738: u32;
	let mut v805: R<4>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: bool;
	let mut v922: R<2>;
	let mut v1182: R<2>;
	let mut v1183: R<2>;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1187: bool;
	let mut v813: R<4>;
	let mut v816: R<2>;
	let mut v819: R<2>;
	let mut v829: R<4>;
	let mut v831: R<2>;
	let mut v834: R<2>;
	let mut v835: u32;
	let mut v836: R<4>;
	let mut v939: R<4>;
	let mut v942: R<4>;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: bool;
	let mut v1189: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v837: bool;
	let mut v951: bool;
	let mut v1012: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v826: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v962: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v953: R<2>;
	let mut v1019: R<4>;
	let mut v1022: R<4>;
	let mut v1025: R<2>;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v845: R<4>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: bool;
	let mut v970: R<4>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v959: R<2>;
	let mut v960: bool;
	let mut v1031: bool;
	let mut v855: R<4>;
	let mut v858: R<4>;
	let mut v861: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: R<4>;
	let mut v864: R<4>;
	let mut v977: R<4>;
	let mut v978: R<4>;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v1009: u32;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: bool;
	let mut v871: bool;
	let mut v865: R<2>;
	let mut v866: bool;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: bool;
	let mut v1039: R<4>;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: R<2>;
	let mut v1043: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v912: u32;
	let mut v991: R<2>;
	let mut v992: u32;
	let mut v993: R<2>;
	let mut v996: R<4>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v1001: R<2>;
	let mut v1046: R<4>;
	let mut v1047: R<4>;
	let mut v1052: R<2>;
	let mut v1055: R<2>;
	let mut v879: R<4>;
	let mut v880: R<4>;
	let mut v883: R<2>;
	let mut v884: R<4>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1056: R<2>;
	let mut v1057: R<2>;
	let mut v1058: bool;
	let mut v894: R<4>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v899: R<2>;
	let mut v1006: R<2>;
	let mut v1060: R<4>;
	let mut v1061: R<2>;
	let mut v1063: R<2>;
	let mut v1066: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v905: R<4>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1070: R<2>;
	let mut v1071: R<2>;
	let mut v1072: bool;
	let mut v909: R<2>;
	let mut v1074: R<2>;
	'b3: {
		v5 = k;
		v42 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v42 == 4294967295u32)) {
			v52 = splat(0u32 as u32);
			break 'b3;
		} else {
			v47 = cgt_r(a3, splat(32u32 as u32));
			v48 = and_r(v5, v47);
			v49 = bic_r(v5, v48);
			v50 = any(&v49);
			if v50 {
				v54 = fla((fp as u64).wrapping_add(8960), 384);
				v55 = fla((fp as u64).wrapping_add(144640), 384);
				v56 = (fp as u64).wrapping_add(144640);
				v57 = (fp as u64).wrapping_add(201216);
				v58 = v56.wrapping_sub(v57);
				i68283428d3be995d(cx, fp.wrapping_add(169472), v49, a0, v42, 0u32, a4, 1u32, a5, v58);
				v60 = fla((fp as u64).wrapping_add(157184), 384);
				cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v49, 384);
				v62 = fla((fp as u64).wrapping_add(21248), 4);
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(144640), &v49, 384);
				v65 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v49, v54);
				(v68, v69, v70) = (v49, v65, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v71 = any(&v68);
						if v71 {
							v82 = cne_r(v69, splat(4294967295u32 as u32));
							v83 = and_r(v68, v82);
							v84 = any(&v83);
							if v84 {
								v88 = bsl_r(v83, add_r(v70, splat(1u32 as u32)), v70);
								v89 = bic_r(v83, v48);
								v90 = any(&v89);
								if v90 {
									v93 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v89, v54);
									(v68, v69, v70) = (v89, v93, v88);
									continue 'l6;
								} else {
									v73 = v88;
									break 'b11;
								}
							} else {
								v73 = v70;
								break 'b11;
							}
						} else {
							v73 = v70;
							break 'b11;
						}
					}
					v75 = cgt_r(v73, splat(64u32 as u32));
					v76 = and_r(v49, v75);
					v77 = orr_r(v48, v76);
					v78 = bic_r(v49, v77);
					v79 = any(&v78);
					if v79 {
						v96 = i0d03ee5d35e36706(cx, fp.wrapping_add(137216), v78, a0, a4, a5, true, (0i64 as i64), (0i64 as i64));
						(v99, v100, v101, v102, v103) = (v78, v96, splat(1u32 as u32), v77, splat(0u32 as u32));
						'l16: loop {
							'b21: {
								v104 = any(&v99);
								if v104 {
									v112 = cne_r(v100, splat(4294967295u32 as u32));
									v113 = and_r(v99, v112);
									v114 = any(&v113);
									if v114 {
										'b28: {
											v117 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v113, a0, splat(v42 as u32), v100, splat(2u32 as u32));
											v118 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v113, a0, splat(v42 as u32), v100, splat(3u32 as u32));
											v119 = lt64s(v117, splat64((0i64 as i64) as u64));
											v121 = orr_r(v119, ge64s(v117, splat64((64i64 as i64) as u64)));
											v124 = orr_r(v121, ge64s(v118, splat64((64i64 as i64) as u64)));
											v125 = and_r(v113, v124);
											v126 = bsl_r(v125, splat(1u32 as u32), v101);
											v127 = orr_r(v102, v125);
											v128 = bic_r(v113, v127);
											v129 = any(&v128);
											if v129 {
												v132 = ia3832fbc4d89846b(cx, fp.wrapping_add(137216), v128, a0, a1, v100);
												v134 = ceq_r(v132, R([vdupq_n_u32(0); 2]));
												v135 = and_r(v128, v134);
												v136 = bic_r(v128, v135);
												v137 = bic_r(v136, v127);
												v138 = any(&v137);
												if v138 {
													(v149, v150, v151) = (v137, 0u32, splat(4294967295u32 as u32));
													'l30: loop {
														'b42: {
															v152 = any(&v149);
															if v152 {
																'b47: {
																	v164 = (v150 < 4u32);
																	if v164 {
																		v168 = bsl_r(v149, ceq_r(v151, splat(4294967295u32 as u32)), splat(if v164 { u32::MAX } else { 0 }));
																		v171 = v168;
																		break 'b47;
																	} else {
																		v171 = splat(if v164 { u32::MAX } else { 0 });
																		break 'b47;
																	}
																}
																v172 = v171;
																v173 = and_r(v149, v172);
																v174 = any(&v173);
																if v174 {
																	'b65: {
																		v180 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(29u32.wrapping_add(v150))) as u64)));
																		v181 = (((v180 as u64)) as *const u32).read_unaligned();
																		v183 = (((v181 as i64)) != (0i64 as i64));
																		if v183 {
																			v186 = (((v180 as u64)) as *const u32).read_unaligned();
																			v187 = (v186 as i64);
																			v188 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(137216), v173, a0, splat(v42 as u32), v100, splat(5u32 as u32));
																			v190 = bsl_r(v173, eq64(splat64(v187 as u64), v188), splat(if v183 { u32::MAX } else { 0 }));
																			v193 = v190;
																			break 'b65;
																		} else {
																			v193 = splat(if v183 { u32::MAX } else { 0 });
																			break 'b65;
																		}
																	}
																	v194 = v193;
																	v195 = and_r(v173, v194);
																	v196 = bsl_r(v195, splat(v150 as u32), v151);
																	v197 = bic_r(v173, v127);
																	v198 = any(&v197);
																	if v198 {
																		v200 = v150.wrapping_add(1u32);
																		(v149, v150, v151) = (v197, v200, v196);
																		continue 'l30;
																	} else {
																		v154 = v196;
																		break 'b42;
																	}
																} else {
																	v154 = v151;
																	break 'b42;
																}
															} else {
																v154 = v151;
																break 'b42;
															}
														}
														v156 = ceq_r(v154, splat(4294967295u32 as u32));
														v157 = and_r(v137, v156);
														v158 = bsl_r(v157, splat(13u32 as u32), v126);
														v159 = orr_r(v127, v157);
														v160 = bic_r(v137, v135);
														v161 = bic_r(v160, v159);
														v162 = any(&v161);
														if v162 {
															v204 = add_r(a2, mul_r(splat(184u32 as u32), v103));
															v205 = add_r(v204, splat(0u32 as u32));
															v207 = add64(splat64(a1 as u64), cat_w(v205, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v205); stj_u32(v161, (lo::<2, 4>(v117)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v210 = add_r(v204, splat(4u32 as u32));
															v212 = add64(splat64(a1 as u64), cat_w(v210, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v210); stj_u32(v161, add_r(v154, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v215 = add_r(v204, splat(8u32 as u32));
															{ let i = words2(v215); stj_u32(v161, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v219 = add_r(v204, splat(12u32 as u32));
															{ let i = words2(v219); stj_u32(v161, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v223 = add_r(v204, splat(16u32 as u32));
															{ let i = words2(v223); stj_u32(v161, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v227 = add_r(v204, splat(20u32 as u32));
															{ let i = words2(v227); stj_u32(v161, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v231 = add_r(v204, splat(32u32 as u32));
															{ let i = words2(v231); stj_u32(v161, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v235 = add_r(v204, splat(36u32 as u32));
															{ let i = words2(v235); stj_u32(v161, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v239 = add_r(v204, splat(40u32 as u32));
															{ let i = words2(v239); stj_u32(v161, splat(16u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v243 = add_r(v204, splat(44u32 as u32));
															{ let i = words2(v243); stj_u32(v161, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v247 = add_r(v204, splat(48u32 as u32));
															{ let i = words2(v247); stj_u32(v161, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v251 = add_r(v204, splat(24u32 as u32));
															{ let i = words2(v251); stj_u64(v161, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v256 = bsl_r(v161, add_r(v103, splat(1u32 as u32)), v103);
															(v141, v142, v143) = (v159, v158, v256);
															break 'b28;
														} else {
															(v141, v142, v143) = (v159, v158, v103);
															break 'b28;
														}
													}
												} else {
													(v141, v142, v143) = (v127, v126, v103);
													break 'b28;
												}
											} else {
												(v141, v142, v143) = (v127, v126, v103);
												break 'b28;
											}
										}
										v144 = bic_r(v113, v141);
										v145 = any(&v144);
										if v145 {
											v259 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v144, a0, splat(v42 as u32), v100, splat(2u32 as u32));
											v260 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v144, a0, splat(v42 as u32), v100, splat(3u32 as u32));
											v261 = ic2fdc849d22d73e6(cx, fp.wrapping_add(137216), v144, a0, a4, a5, false, v259, v260);
											(v99, v100, v101, v102, v103) = (v144, v261, v142, v141, v143);
											continue 'l16;
										} else {
											(v106, v107) = (v141, v142);
											break 'b21;
										}
									} else {
										(v106, v107) = (v102, v101);
										break 'b21;
									}
								} else {
									(v106, v107) = (v102, v101);
									break 'b21;
								}
							}
							v108 = bic_r(v78, v106);
							v109 = any(&v108);
							if v109 {
								v264 = fla((fp as u64).wrapping_add(33792), 384);
								i68283428d3be995d(cx, fp.wrapping_add(169472), v108, a0, v42, 0u32, a4, 1u32, a5, v58);
								cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v108, 384);
								v267 = fla((fp as u64).wrapping_add(46080), 4);
								cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(144640), &v108, 384);
								v270 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v108, v264);
								(v273, v274, v275) = (v108, v270, splat64(0u64 as u64));
								'l29: loop {
									'b39: {
										v276 = any(&v273);
										if v276 {
											v281 = cne_r(v274, splat(4294967295u32 as u32));
											v282 = and_r(v273, v281);
											v283 = any(&v282);
											if v283 {
												'b50: {
													v286 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v282, a0, splat(v42 as u32), v274, splat(2u32 as u32));
													v287 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v282, a0, splat(v42 as u32), v274, splat(3u32 as u32));
													v288 = ge64s(v287, splat64((0i64 as i64) as u64));
													v289 = v288;
													v290 = bic_r(v282, v289);
													v291 = any(&v290);
													if v291 {
														v294 = ia3832fbc4d89846b(cx, fp.wrapping_add(137216), v290, a0, a1, v274);
														v295 = bsl_r(v290, v294, v288);
														v298 = v295;
														break 'b50;
													} else {
														v298 = v288;
														break 'b50;
													}
												}
												'b61: {
													v299 = v298;
													v300 = and_r(v282, v299);
													v301 = bic_r(v282, v300);
													v302 = bic_r(v301, v106);
													v303 = any(&v302);
													if v303 {
														v305 = i9ea490103e6321d1(cx, fp.wrapping_add(137216), v302, a0, a4, a5, v286, v287);
														(v312, v313, v314) = (v302, 0u32, splat(if true { u32::MAX } else { 0 }));
														'l60: loop {
															'b75: {
																v315 = any(&v312);
																if v315 {
																	v327 = and_r(clt_r(splat(v313 as u32), v305), v314);
																	v328 = and_r(v312, v327);
																	v329 = any(&v328);
																	if v329 {
																		'b83: {
																			v332 = fla((fp as u64).wrapping_add(59904), 8);
																			v333 = i1a0596f5bee28950(cx, fp.wrapping_add(137216), v328, splat64(a0 as u64), splat64(a1 as u64), a4, a5, v274, splat(v313 as u32), v332);
																			v334 = ceq_r(v333, splat(1u32 as u32));
																			v335 = v334;
																			v336 = and_r(v328, v335);
																			v337 = any(&v336);
																			if v337 {
																				v340 = ld64n((fp as u64).wrapping_add(59904) as u64);
																				v341 = i7f2dfff2449d6b62(cx, fp.wrapping_add(137216), v336, a0, a1, a4, a5, v340);
																				v342 = bsl_r(v336, v341, v334);
																				v345 = v342;
																				break 'b83;
																			} else {
																				v345 = v334;
																				break 'b83;
																			}
																		}
																		v346 = v345;
																		v347 = and_r(v328, v346);
																		v348 = bsl_r(v347, splat(if false { u32::MAX } else { 0 }), v314);
																		v349 = bic_r(v328, v106);
																		v350 = any(&v349);
																		if v350 {
																			v352 = v313.wrapping_add(1u32);
																			(v312, v313, v314) = (v349, v352, v348);
																			continue 'l60;
																		} else {
																			v317 = v348;
																			break 'b75;
																		}
																	} else {
																		v317 = v314;
																		break 'b75;
																	}
																} else {
																	v317 = v314;
																	break 'b75;
																}
															}
															v318 = v317;
															v319 = and_r(v302, v318);
															v323 = bsl_w(v319, orr_r(v275, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v286), splat(63)))), v275);
															v308 = v323;
															break 'b61;
														}
													} else {
														v308 = v275;
														break 'b61;
													}
												}
												v309 = bic_r(v282, v106);
												v310 = any(&v309);
												if v310 {
													v355 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v309, v264);
													(v273, v274, v275) = (v309, v355, v308);
													continue 'l29;
												} else {
													v278 = v308;
													break 'b39;
												}
											} else {
												v278 = v275;
												break 'b39;
											}
										} else {
											v278 = v275;
											break 'b39;
										}
									}
									if v109 {
										(v360, v361, v362, v363) = (v108, 0u32, v106, v107);
										'l51: loop {
											'b64: {
												v364 = any(&v360);
												if v364 {
													v372 = clt_r(splat(v361 as u32), a3);
													v373 = and_r(v360, v372);
													v374 = any(&v373);
													if v374 {
														v377 = 184u32.wrapping_mul(v361);
														v378 = add_r(a2, splat(v377 as u32));
														v379 = add_r(v378, splat(0u32 as u32));
														v382 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v373, v379), 1);
														v384 = sx64(v382);
														v385 = i0d03ee5d35e36706(cx, fp.wrapping_add(137216), v373, a0, a4, a5, true, (0i64 as i64), (0i64 as i64));
														(v388, v389, v390, v391, v392) = (v373, v385, v362, splat(0u32 as u32), v363);
														'l70: loop {
															'b82: {
																v393 = any(&v388);
																if v393 {
																	v402 = cne_r(v389, splat(4294967295u32 as u32));
																	v403 = and_r(v388, v402);
																	v404 = any(&v403);
																	if v404 {
																		'b91: {
																			v407 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v403, a0, splat(v42 as u32), v389, splat(2u32 as u32));
																			v408 = fla((fp as u64).wrapping_add(59904), 8);
																			v409 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v403, a0, splat(v42 as u32), v389, splat(3u32 as u32));
																			{ let o = ld64n((fp as u64).wrapping_add(59904) as u64); st64n((fp as u64).wrapping_add(59904) as u64, bsl_w(v403, v409, o)); }
																			v411 = ne64(v407, v384);
																			v412 = v411;
																			v413 = bic_r(v403, v412);
																			v414 = ld64n((fp as u64).wrapping_add(59904) as u64);
																			v417 = orr_r(v411, lt64s(v414, splat64((0i64 as i64) as u64)));
																			v418 = and_r(v403, v417);
																			v419 = bic_r(v403, v418);
																			v420 = bic_r(v419, v390);
																			v421 = any(&v420);
																			if v421 {
																				v424 = ld64n((fp as u64).wrapping_add(59904) as u64);
																				v425 = i9ea490103e6321d1(cx, fp.wrapping_add(137216), v420, a0, a4, a5, v407, v424);
																				(v434, v435, v436, v437, v438) = (v420, 0u32, v390, v391, v392);
																				'l90: loop {
																					v439 = any(&v434);
																					if v439 {
																						v442 = clt_r(splat(v435 as u32), v425);
																						v443 = and_r(v434, v442);
																						v444 = any(&v443);
																						if v444 {
																							'b113: {
																								v447 = fla((fp as u64).wrapping_add(60672), 8);
																								v448 = i1a0596f5bee28950(cx, fp.wrapping_add(137216), v443, splat64(a0 as u64), splat64(a1 as u64), a4, a5, v389, splat(v435 as u32), v447);
																								v450 = cne_r(v448, splat(1u32 as u32));
																								v451 = and_r(v443, v450);
																								v452 = bic_r(v443, v451);
																								v453 = bic_r(v452, v436);
																								v454 = any(&v453);
																								if v454 {
																									(v465, v466, v467) = (v453, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l112: loop {
																										'b131: {
																											v468 = any(&v465);
																											if v468 {
																												v476 = clt_r(splat(v466 as u32), v437);
																												v477 = and_r(v465, v476);
																												v478 = any(&v477);
																												if v478 {
																													'b152: {
																														v481 = v467;
																														v482 = bic_r(v477, v481);
																														v483 = any(&v482);
																														if v483 {
																															v486 = add_r(v378, splat(56u32 as u32));
																															v487 = 8u32.wrapping_mul(v466);
																															v488 = add_r(v486, splat(v487 as u32));
																															v491 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v482, v488), 1);
																															v492 = ld64n((fp as u64).wrapping_add(60672) as u64);
																															v494 = bsl_r(v482, eq64(v491, v492), v467);
																															v497 = v494;
																															break 'b152;
																														} else {
																															v497 = v467;
																															break 'b152;
																														}
																													}
																													v498 = bsl_r(v477, v497, v467);
																													v499 = bic_r(v477, v436);
																													v500 = any(&v499);
																													if v500 {
																														v502 = v466.wrapping_add(1u32);
																														(v465, v466, v467) = (v499, v502, v498);
																														continue 'l112;
																													} else {
																														v470 = v498;
																														break 'b131;
																													}
																												} else {
																													v470 = v467;
																													break 'b131;
																												}
																											} else {
																												v470 = v467;
																												break 'b131;
																											}
																										}
																										'b153: {
																											v471 = v470;
																											v472 = bic_r(v453, v471);
																											v473 = any(&v472);
																											if v473 {
																												v505 = ld64n((fp as u64).wrapping_add(60672) as u64);
																												v506 = i9dbced2573181950(cx, fp.wrapping_add(137216), v472, a0, a4, a5, v384, v505);
																												v508 = bsl_r(v472, ceq_r(v506, R([vdupq_n_u32(0); 2])), v470);
																												v511 = v508;
																												break 'b153;
																											} else {
																												v511 = v470;
																												break 'b153;
																											}
																										}
																										v512 = v511;
																										v513 = and_r(v453, v512);
																										v514 = orr_r(v451, v513);
																										v515 = bic_r(v453, v514);
																										v516 = bic_r(v515, v436);
																										v517 = any(&v516);
																										if v517 {
																											v519 = add_r(v437, splat(1u32 as u32));
																											v521 = cge_r(v519, splat(16u32 as u32));
																											v522 = and_r(v516, v521);
																											v523 = bsl_r(v522, splat(2u32 as u32), v438);
																											v524 = orr_r(v436, v522);
																											v525 = bic_r(v516, v514);
																											v526 = bic_r(v525, v524);
																											v527 = any(&v526);
																											if v527 {
																												v530 = add_r(v378, splat(56u32 as u32));
																												v532 = add_r(v530, mul_r(splat(8u32 as u32), v437));
																												v534 = add64(splat64(a1 as u64), cat_w(v532, R([vdupq_n_u32(0); 2])));
																												v535 = ld64n((fp as u64).wrapping_add(60672) as u64);
																												{ let i = words2(v532); stj_u64(v526, v535, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v537 = bsl_r(v526, v519, v437);
																												(v459, v460, v461) = (v524, v537, v523);
																												break 'b113;
																											} else {
																												(v459, v460, v461) = (v524, v437, v523);
																												break 'b113;
																											}
																										} else {
																											(v459, v460, v461) = (v436, v437, v438);
																											break 'b113;
																										}
																									}
																								} else {
																									(v459, v460, v461) = (v436, v437, v438);
																									break 'b113;
																								}
																							}
																							v462 = bic_r(v443, v459);
																							v463 = any(&v462);
																							if v463 {
																								v540 = v435.wrapping_add(1u32);
																								(v434, v435, v436, v437, v438) = (v462, v540, v459, v460, v461);
																								continue 'l90;
																							} else {
																								(v428, v429, v430) = (v459, v460, v461);
																								break 'b91;
																							}
																						} else {
																							(v428, v429, v430) = (v436, v437, v438);
																							break 'b91;
																						}
																					} else {
																						(v428, v429, v430) = (v436, v437, v438);
																						break 'b91;
																					}
																				}
																			} else {
																				(v428, v429, v430) = (v390, v391, v392);
																				break 'b91;
																			}
																		}
																		v431 = bic_r(v403, v428);
																		v432 = any(&v431);
																		if v432 {
																			v543 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v431, a0, splat(v42 as u32), v389, splat(2u32 as u32));
																			v544 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v431, a0, splat(v42 as u32), v389, splat(3u32 as u32));
																			v545 = ic2fdc849d22d73e6(cx, fp.wrapping_add(137216), v431, a0, a4, a5, false, v543, v544);
																			(v388, v389, v390, v391, v392) = (v431, v545, v428, v429, v430);
																			continue 'l70;
																		} else {
																			(v395, v396, v397) = (v428, v429, v430);
																			break 'b82;
																		}
																	} else {
																		(v395, v396, v397) = (v390, v391, v392);
																		break 'b82;
																	}
																} else {
																	(v395, v396, v397) = (v390, v391, v392);
																	break 'b82;
																}
															}
															'b93: {
																v398 = bic_r(v373, v395);
																v399 = any(&v398);
																if v399 {
																	(v555, v556, v557) = (v398, 0u32, splat(0u32 as u32));
																	'l92: loop {
																		'b106: {
																			v558 = any(&v555);
																			if v558 {
																				v573 = clt_r(splat(v556 as u32), v396);
																				v574 = and_r(v555, v573);
																				v575 = any(&v574);
																				if v575 {
																					v578 = fla((fp as u64).wrapping_add(60160), 384);
																					i68283428d3be995d(cx, fp.wrapping_add(169472), v574, a0, v42, 0u32, a4, 1u32, a5, v58);
																					cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v574, 384);
																					v581 = fla((fp as u64).wrapping_add(72448), 384);
																					cpyb((fp as u64).wrapping_add(72448), (fp as u64).wrapping_add(144640), &v574, 384);
																					cpyb((fp as u64).wrapping_add(60160), (fp as u64).wrapping_add(144640), &v574, 384);
																					v584 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v574, v578);
																					(v587, v588, v589) = (v574, v584, splat(if false { u32::MAX } else { 0 }));
																					'l109: loop {
																						'b124: {
																							v590 = any(&v587);
																							if v590 {
																								v602 = cne_r(v588, splat(4294967295u32 as u32));
																								v605 = and_r(v602, ceq_r(v589, R([vdupq_n_u32(0); 2])));
																								v606 = and_r(v587, v605);
																								v607 = any(&v606);
																								if v607 {
																									'b145: {
																										v610 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v606, a0, splat(v42 as u32), v588, splat(2u32 as u32));
																										v611 = eq64(v610, v384);
																										v612 = v611;
																										v613 = and_r(v606, v612);
																										v614 = any(&v613);
																										if v614 {
																											v617 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v613, a0, splat(v42 as u32), v588, splat(3u32 as u32));
																											v619 = bsl_r(v613, ge64s(v617, splat64((0i64 as i64) as u64)), v611);
																											v622 = v619;
																											break 'b145;
																										} else {
																											v622 = v611;
																											break 'b145;
																										}
																									}
																									'b165: {
																										v623 = v622;
																										v624 = and_r(v606, v623);
																										v625 = any(&v624);
																										if v625 {
																											v627 = add_r(v378, splat(56u32 as u32));
																											v628 = 8u32.wrapping_mul(v556);
																											v629 = add_r(v627, splat(v628 as u32));
																											v632 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v624, v629), 1);
																											v633 = i2270d065a5ee337e(cx, fp.wrapping_add(137216), v624, a0, a1, a4, a5, v588, v632);
																											v634 = bsl_r(v624, v633, v622);
																											v637 = v634;
																											break 'b165;
																										} else {
																											v637 = v622;
																											break 'b165;
																										}
																									}
																									v638 = bsl_r(v606, v637, v589);
																									v639 = bic_r(v606, v395);
																									v640 = any(&v639);
																									if v640 {
																										v642 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v639, v578);
																										(v587, v588, v589) = (v639, v642, v638);
																										continue 'l109;
																									} else {
																										v592 = v638;
																										break 'b124;
																									}
																								} else {
																									v592 = v589;
																									break 'b124;
																								}
																							} else {
																								v592 = v589;
																								break 'b124;
																							}
																						}
																						v593 = bic_r(v574, v395);
																						v595 = ceq_r(v592, R([vdupq_n_u32(0); 2]));
																						v596 = and_r(v593, v595);
																						v599 = bsl_r(v596, orr_r(v557, splat(1u32.wrapping_shl(v556 as u32) as u32)), v557);
																						v600 = any(&v593);
																						if v600 {
																							v645 = v556.wrapping_add(1u32);
																							(v555, v556, v557) = (v593, v645, v599);
																							continue 'l92;
																						} else {
																							v560 = v599;
																							break 'b106;
																						}
																					}
																				} else {
																					v560 = v557;
																					break 'b106;
																				}
																			} else {
																				v560 = v557;
																				break 'b106;
																			}
																		}
																		'b117: {
																			v561 = a6;
																			v562 = bic_r(v398, v561);
																			v564 = cne_r(v560, splat(0u32 as u32));
																			v565 = bic_r(v562, v564);
																			v568 = bsl_r(v562, add_r(splat(1u32 as u32), bsl_r(v565, splat(0u32 as u32), splat(1u32 as u32))), splat(1u32 as u32));
																			v569 = and_r(v398, v564);
																			v570 = any(&v569);
																			if v570 {
																				v648 = fla((fp as u64).wrapping_add(60672), 384);
																				i68283428d3be995d(cx, fp.wrapping_add(169472), v569, a0, v42, 0u32, a4, 1u32, a5, v58);
																				cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v569, 384);
																				v651 = fla((fp as u64).wrapping_add(72960), 384);
																				cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(144640), &v569, 384);
																				cpyb((fp as u64).wrapping_add(60672), (fp as u64).wrapping_add(144640), &v569, 384);
																				v654 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v569, v648);
																				(v665, v666, v667) = (v569, v654, splat64((0i64 as i64) as u64));
																				'l116: loop {
																					'b138: {
																						v668 = any(&v665);
																						if v668 {
																							v675 = cne_r(v666, splat(4294967295u32 as u32));
																							v676 = and_r(v665, v675);
																							v677 = any(&v676);
																							if v677 {
																								'b157: {
																									v680 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v676, a0, splat(v42 as u32), v666, splat(2u32 as u32));
																									v681 = v680;
																									v685 = eq64(and_r(shrv64(v278, and_r(lo::<2, 4>(v681), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																									v686 = and_r(v676, v685);
																									v687 = bic_r(v676, v686);
																									v688 = bic_r(v687, v395);
																									v689 = any(&v688);
																									if v689 {
																										(v698, v699, v700) = (v688, 0u32, v667);
																										'l156: loop {
																											v701 = any(&v698);
																											if v701 {
																												v704 = clt_r(splat(v699 as u32), v396);
																												v705 = and_r(v698, v704);
																												v706 = any(&v705);
																												if v706 {
																													'b191: {
																														v711 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v560.0[r], vdupq_n_s32(-(((v699 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
																														v712 = v711;
																														v713 = and_r(v705, v712);
																														v714 = any(&v713);
																														if v714 {
																															v717 = add_r(v378, splat(56u32 as u32));
																															v718 = 8u32.wrapping_mul(v699);
																															v719 = add_r(v717, splat(v718 as u32));
																															v722 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v713, v719), 1);
																															v723 = i3f505ecb6575bacb(cx, fp.wrapping_add(137216), v713, a0, a1, a4, a5, v666, v722);
																															v724 = bsl_r(v713, v723, v711);
																															v727 = v724;
																															break 'b191;
																														} else {
																															v727 = v711;
																															break 'b191;
																														}
																													}
																													v728 = v727;
																													v729 = and_r(v705, v728);
																													v730 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v681), splat(63)));
																													v734 = bsl_w(v729, orr_r(v700, v730), v700);
																													v735 = bic_r(v705, v395);
																													v736 = any(&v735);
																													if v736 {
																														v738 = v699.wrapping_add(1u32);
																														(v698, v699, v700) = (v735, v738, v734);
																														continue 'l156;
																													} else {
																														v694 = v734;
																														break 'b157;
																													}
																												} else {
																													v694 = v700;
																													break 'b157;
																												}
																											} else {
																												v694 = v700;
																												break 'b157;
																											}
																										}
																									} else {
																										v694 = v667;
																										break 'b157;
																									}
																								}
																								v695 = bic_r(v676, v395);
																								v696 = any(&v695);
																								if v696 {
																									v741 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v695, v648);
																									(v665, v666, v667) = (v695, v741, v694);
																									continue 'l116;
																								} else {
																									v670 = v694;
																									break 'b138;
																								}
																							} else {
																								v670 = v667;
																								break 'b138;
																							}
																						} else {
																							v670 = v667;
																							break 'b138;
																						}
																					}
																					v671 = bic_r(v569, v395);
																					v672 = any(&v671);
																					if v672 {
																						(v746, v747, v748) = (v671, v670, splat64(0u64 as u64));
																						'l158: loop {
																							'b182: {
																								v749 = any(&v746);
																								if v749 {
																									v752 = v747;
																									v754 = and_r(v752, mvn_r(v748));
																									v756 = ne64(v754, splat64(0u64 as u64));
																									v757 = and_r(v746, v756);
																									v758 = any(&v757);
																									if v758 {
																										v762 = eq64(v754, splat64(0u64 as u64));
																										v763 = bic_r(v757, v762);
																										v765 = and_r(v754, sub64(splat64(0u64 as u64), v754));
																										v766 = { let w0 = l64(v765); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
																										v769 = bsl_r(v763, sub_r(splat(63u32 as u32), (lo::<2, 4>(v766))), splat(64u32 as u32));
																										v773 = bsl_w(v757, orr_r(v748, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v769, R([vdupq_n_u32(0); 2]))), splat(63)))), v748);
																										v774 = fla((fp as u64).wrapping_add(86016), 384);
																										i68283428d3be995d(cx, fp.wrapping_add(169472), v757, a0, v42, 0u32, a4, 1u32, a5, v58);
																										cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v757, 384);
																										v777 = fla((fp as u64).wrapping_add(98304), 384);
																										cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(144640), &v757, 384);
																										cpyb((fp as u64).wrapping_add(86016), (fp as u64).wrapping_add(144640), &v757, 384);
																										v780 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v757, v774);
																										(v783, v784, v785) = (v757, v780, splat(4294967295u32 as u32));
																										'l187: loop {
																											'b201: {
																												v786 = any(&v783);
																												if v786 {
																													v797 = cne_r(v784, splat(4294967295u32 as u32));
																													v800 = and_r(v797, ceq_r(v785, splat(4294967295u32 as u32)));
																													v801 = and_r(v783, v800);
																													v802 = any(&v801);
																													if v802 {
																														'b214: {
																															v805 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v801, a0, splat(v42 as u32), v784, splat(2u32 as u32));
																															v807 = eq64(v805, cat_w(v769, R([vdupq_n_u32(0); 2])));
																															v808 = v807;
																															v809 = and_r(v801, v808);
																															v810 = any(&v809);
																															if v810 {
																																v813 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v809, a0, splat(v42 as u32), v784, splat(3u32 as u32));
																																v816 = bsl_r(v809, eq64(v813, splat64((((-1i64 as i32) as i64)) as u64)), v807);
																																v819 = v816;
																																break 'b214;
																															} else {
																																v819 = v807;
																																break 'b214;
																															}
																														}
																														v820 = v819;
																														v821 = and_r(v801, v820);
																														v822 = bsl_r(v821, v784, v785);
																														v823 = bic_r(v801, v395);
																														v824 = any(&v823);
																														if v824 {
																															v826 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v823, v774);
																															(v783, v784, v785) = (v823, v826, v822);
																															continue 'l187;
																														} else {
																															v788 = v822;
																															break 'b201;
																														}
																													} else {
																														v788 = v785;
																														break 'b201;
																													}
																												} else {
																													v788 = v785;
																													break 'b201;
																												}
																											}
																											v789 = bic_r(v757, v395);
																											v791 = ceq_r(v788, splat(4294967295u32 as u32));
																											v792 = and_r(v789, v791);
																											v793 = bic_r(v789, v792);
																											v794 = bic_r(v793, v395);
																											v795 = any(&v794);
																											if v795 {
																												v829 = cat_w(v769, R([vdupq_n_u32(0); 2]));
																												v831 = icb99eed20ce302f8(cx, fp.wrapping_add(137216), v794, a0, a4, a5, v829, (((-1i64 as i32) as i64)));
																												(v834, v835, v836) = (v794, 0u32, v747);
																												'l215: loop {
																													v837 = any(&v834);
																													if v837 {
																														v840 = clt_r(splat(v835 as u32), v831);
																														v841 = and_r(v834, v840);
																														v842 = any(&v841);
																														if v842 {
																															'b242: {
																																v845 = fla((fp as u64).wrapping_add(111104), 8);
																																v846 = i1a0596f5bee28950(cx, fp.wrapping_add(137216), v841, splat64(a0 as u64), splat64(a1 as u64), a4, a5, v788, splat(v835 as u32), v845);
																																v848 = cne_r(v846, splat(1u32 as u32));
																																v849 = and_r(v841, v848);
																																v850 = bic_r(v841, v849);
																																v851 = bic_r(v850, v395);
																																v852 = any(&v851);
																																if v852 {
																																	v855 = fla((fp as u64).wrapping_add(111360), 384);
																																	i68283428d3be995d(cx, fp.wrapping_add(169472), v851, a0, v42, 0u32, a4, 1u32, a5, v58);
																																	cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v851, 384);
																																	v858 = fla((fp as u64).wrapping_add(123648), 4);
																																	cpyb((fp as u64).wrapping_add(111360), (fp as u64).wrapping_add(144640), &v851, 384);
																																	v861 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v851, v855);
																																	(v868, v869, v870) = (v851, v861, v836);
																																	'l241: loop {
																																		v871 = any(&v868);
																																		if v871 {
																																			v874 = cne_r(v869, splat(4294967295u32 as u32));
																																			v875 = and_r(v868, v874);
																																			v876 = any(&v875);
																																			if v876 {
																																				'b264: {
																																					v879 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v875, a0, splat(v42 as u32), v869, splat(2u32 as u32));
																																					v880 = v879;
																																					v883 = ne64(and_r(shrv64(v278, and_r(lo::<2, 4>(v880), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v884 = v870;
																																					v888 = and_r(v883, eq64(and_r(shrv64(v884, and_r(lo::<2, 4>(v880), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v889 = v888;
																																					v890 = and_r(v875, v889);
																																					v891 = any(&v890);
																																					if v891 {
																																						v894 = ld64n((fp as u64).wrapping_add(111104) as u64);
																																						v895 = i3f505ecb6575bacb(cx, fp.wrapping_add(137216), v890, a0, a1, a4, a5, v869, v894);
																																						v896 = bsl_r(v890, v895, v888);
																																						v899 = v896;
																																						break 'b264;
																																					} else {
																																						v899 = v888;
																																						break 'b264;
																																					}
																																				}
																																				v900 = v899;
																																				v901 = and_r(v875, v900);
																																				v905 = bsl_w(v901, orr_r(v884, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v880), splat(63)))), v870);
																																				v906 = bic_r(v875, v395);
																																				v907 = any(&v906);
																																				if v907 {
																																					v909 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v906, v855);
																																					(v868, v869, v870) = (v906, v909, v905);
																																					continue 'l241;
																																				} else {
																																					v864 = v905;
																																					break 'b242;
																																				}
																																			} else {
																																				v864 = v870;
																																				break 'b242;
																																			}
																																		} else {
																																			v864 = v870;
																																			break 'b242;
																																		}
																																	}
																																} else {
																																	v864 = v836;
																																	break 'b242;
																																}
																															}
																															v865 = bic_r(v841, v395);
																															v866 = any(&v865);
																															if v866 {
																																v912 = v835.wrapping_add(1u32);
																																(v834, v835, v836) = (v865, v912, v864);
																																continue 'l215;
																															} else {
																																(v746, v747, v748) = (v789, v864, v773);
																																continue 'l158;
																															}
																														} else {
																															(v746, v747, v748) = (v789, v836, v773);
																															continue 'l158;
																														}
																													} else {
																														(v746, v747, v748) = (v789, v836, v773);
																														continue 'l158;
																													}
																												}
																											} else {
																												(v746, v747, v748) = (v789, v747, v773);
																												continue 'l158;
																											}
																										}
																									} else {
																										break 'b182;
																									}
																								} else {
																									break 'b182;
																								}
																							}
																							if v672 {
																								(v917, v918, v919) = (v671, 0u32, splat(0u32 as u32));
																								'l194: loop {
																									'b211: {
																										v920 = any(&v917);
																										if v920 {
																											v934 = clt_r(splat(v918 as u32), v396);
																											v935 = and_r(v917, v934);
																											v936 = any(&v935);
																											if v936 {
																												v939 = fla((fp as u64).wrapping_add(86016), 384);
																												i68283428d3be995d(cx, fp.wrapping_add(169472), v935, a0, v42, 0u32, a4, 1u32, a5, v58);
																												cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v935, 384);
																												v942 = fla((fp as u64).wrapping_add(98304), 384);
																												cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(144640), &v935, 384);
																												cpyb((fp as u64).wrapping_add(86016), (fp as u64).wrapping_add(144640), &v935, 384);
																												v945 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v935, v939);
																												(v948, v949, v950) = (v935, v945, splat(if false { u32::MAX } else { 0 }));
																												'l216: loop {
																													'b231: {
																														v951 = any(&v948);
																														if v951 {
																															v962 = cne_r(v949, splat(4294967295u32 as u32));
																															v965 = and_r(v962, ceq_r(v950, R([vdupq_n_u32(0); 2])));
																															v966 = and_r(v948, v965);
																															v967 = any(&v966);
																															if v967 {
																																'b243: {
																																	v970 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v966, a0, splat(v42 as u32), v949, splat(3u32 as u32));
																																	v971 = lt64s(v970, splat64((0i64 as i64) as u64));
																																	v972 = v971;
																																	v973 = and_r(v966, v972);
																																	v974 = any(&v973);
																																	if v974 {
																																		v977 = v747;
																																		v978 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v973, a0, splat(v42 as u32), v949, splat(2u32 as u32));
																																		v983 = bsl_r(v973, ne64(and_r(shrv64(v977, and_r(lo::<2, 4>(v978), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v971);
																																		v986 = v983;
																																		break 'b243;
																																	} else {
																																		v986 = v971;
																																		break 'b243;
																																	}
																																}
																																'b256: {
																																	v987 = v986;
																																	v988 = and_r(v966, v987);
																																	v989 = any(&v988);
																																	if v989 {
																																		v991 = add_r(v378, splat(56u32 as u32));
																																		v992 = 8u32.wrapping_mul(v918);
																																		v993 = add_r(v991, splat(v992 as u32));
																																		v996 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v988, v993), 1);
																																		v997 = i2270d065a5ee337e(cx, fp.wrapping_add(137216), v988, a0, a1, a4, a5, v949, v996);
																																		v998 = bsl_r(v988, v997, v986);
																																		v1001 = v998;
																																		break 'b256;
																																	} else {
																																		v1001 = v986;
																																		break 'b256;
																																	}
																																}
																																v1002 = bsl_r(v966, v1001, v950);
																																v1003 = bic_r(v966, v395);
																																v1004 = any(&v1003);
																																if v1004 {
																																	v1006 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v1003, v939);
																																	(v948, v949, v950) = (v1003, v1006, v1002);
																																	continue 'l216;
																																} else {
																																	v953 = v1002;
																																	break 'b231;
																																}
																															} else {
																																v953 = v950;
																																break 'b231;
																															}
																														} else {
																															v953 = v950;
																															break 'b231;
																														}
																													}
																													v954 = bic_r(v935, v395);
																													v955 = v953;
																													v956 = and_r(v954, v955);
																													v959 = bsl_r(v956, orr_r(v919, splat(1u32.wrapping_shl(v918 as u32) as u32)), v919);
																													v960 = any(&v954);
																													if v960 {
																														v1009 = v918.wrapping_add(1u32);
																														(v917, v918, v919) = (v954, v1009, v959);
																														continue 'l194;
																													} else {
																														v922 = v959;
																														break 'b211;
																													}
																												}
																											} else {
																												v922 = v919;
																												break 'b211;
																											}
																										} else {
																											v922 = v919;
																											break 'b211;
																										}
																									}
																									v926 = cne_r(and_r(v560, mvn_r(v922)), splat(0u32 as u32));
																									v927 = and_r(v671, v926);
																									v928 = bsl_r(v927, splat(14u32 as u32), v397);
																									v929 = orr_r(v395, v927);
																									v930 = bic_r(v671, v929);
																									v931 = any(&v930);
																									if v931 {
																										v1012 = bsl_r(v930, splat(1u32 as u32), splat(0u32 as u32));
																										v1014 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																										v1015 = and_r(v930, v1014);
																										v1016 = any(&v1015);
																										if v1016 {
																											v1019 = fla((fp as u64).wrapping_add(85504), 384);
																											i68283428d3be995d(cx, fp.wrapping_add(169472), v1015, a0, v42, 0u32, a4, 1u32, a5, v58);
																											cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v1015, 384);
																											v1022 = fla((fp as u64).wrapping_add(97792), 384);
																											cpyb((fp as u64).wrapping_add(97792), (fp as u64).wrapping_add(144640), &v1015, 384);
																											cpyb((fp as u64).wrapping_add(85504), (fp as u64).wrapping_add(144640), &v1015, 384);
																											v1025 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v1015, v1019);
																											(v1028, v1029, v1030) = (v1015, v1025, v1012);
																											'l232: loop {
																												v1031 = any(&v1028);
																												if v1031 {
																													v1034 = cne_r(v1029, splat(4294967295u32 as u32));
																													v1035 = and_r(v1028, v1034);
																													v1036 = any(&v1035);
																													if v1036 {
																														'b257: {
																															v1039 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v1035, a0, splat(v42 as u32), v1029, splat(3u32 as u32));
																															v1040 = lt64s(v1039, splat64((0i64 as i64) as u64));
																															v1041 = v1040;
																															v1042 = and_r(v1035, v1041);
																															v1043 = any(&v1042);
																															if v1043 {
																																v1046 = v747;
																																v1047 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v1042, a0, splat(v42 as u32), v1029, splat(2u32 as u32));
																																v1052 = bsl_r(v1042, ne64(and_r(shrv64(v1046, and_r(lo::<2, 4>(v1047), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1040);
																																v1055 = v1052;
																																break 'b257;
																															} else {
																																v1055 = v1040;
																																break 'b257;
																															}
																														}
																														'b265: {
																															v1056 = v1055;
																															v1057 = and_r(v1035, v1056);
																															v1058 = any(&v1057);
																															if v1058 {
																																v1060 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(137216), v1057, a0, v42, v1029, 4u32);
																																v1061 = ic23b52e6a1337d0b(cx, fp.wrapping_add(137216), v1057, a1, v1060);
																																v1063 = bsl_r(v1057, ceq_r(v1061, R([vdupq_n_u32(0); 2])), v1055);
																																v1066 = v1063;
																																break 'b265;
																															} else {
																																v1066 = v1055;
																																break 'b265;
																															}
																														}
																														v1067 = v1066;
																														v1068 = and_r(v1035, v1067);
																														v1070 = bsl_r(v1068, add_r(v1030, splat(1u32 as u32)), v1030);
																														v1071 = bic_r(v1035, v929);
																														v1072 = any(&v1071);
																														if v1072 {
																															v1074 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v1071, v1019);
																															(v1028, v1029, v1030) = (v1071, v1074, v1070);
																															continue 'l232;
																														} else {
																															(v657, v658, v659, v660, v661) = (v929, v922, v1070, v747, v928);
																															break 'b117;
																														}
																													} else {
																														(v657, v658, v659, v660, v661) = (v929, v922, v1030, v747, v928);
																														break 'b117;
																													}
																												} else {
																													(v657, v658, v659, v660, v661) = (v929, v922, v1030, v747, v928);
																													break 'b117;
																												}
																											}
																										} else {
																											(v657, v658, v659, v660, v661) = (v929, v922, v1012, v747, v928);
																											break 'b117;
																										}
																									} else {
																										(v657, v658, v659, v660, v661) = (v929, v922, splat(0u32 as u32), v747, v928);
																										break 'b117;
																									}
																								}
																							} else {
																								(v657, v658, v659, v660, v661) = (v395, splat(0u32 as u32), splat(0u32 as u32), v747, v397);
																								break 'b117;
																							}
																						}
																					} else {
																						(v657, v658, v659, v660, v661) = (v395, splat(0u32 as u32), splat(0u32 as u32), v670, v397);
																						break 'b117;
																					}
																				}
																			} else {
																				(v657, v658, v659, v660, v661) = (v395, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), v397);
																				break 'b117;
																			}
																		}
																		v662 = bic_r(v398, v657);
																		v663 = any(&v662);
																		if v663 {
																			'b151: {
																				v1077 = fla((fp as u64).wrapping_add(60672), 384);
																				i68283428d3be995d(cx, fp.wrapping_add(169472), v662, a0, v42, 0u32, a4, 1u32, a5, v58);
																				cpyb((fp as u64).wrapping_add(157184), (fp as u64).wrapping_add(144640), &v662, 384);
																				v1080 = fla((fp as u64).wrapping_add(72960), 384);
																				cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(144640), &v662, 384);
																				cpyb((fp as u64).wrapping_add(60672), (fp as u64).wrapping_add(144640), &v662, 384);
																				v1083 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
																				v1084 = v1083;
																				v1085 = and_r(v662, v1084);
																				v1086 = any(&v1085);
																				if v1086 {
																					v1089 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v1085, v1077);
																					(v1147, v1148, v1149) = (v1085, v1089, v568);
																					'l150: loop {
																						v1150 = any(&v1147);
																						if v1150 {
																							v1153 = cne_r(v1148, splat(4294967295u32 as u32));
																							v1154 = and_r(v1147, v1153);
																							v1155 = any(&v1154);
																							if v1155 {
																								'b190: {
																									v1158 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v1154, a0, splat(v42 as u32), v1148, splat(2u32 as u32));
																									v1159 = eq64(v1158, v384);
																									v1160 = v1159;
																									v1161 = and_r(v1154, v1160);
																									v1162 = any(&v1161);
																									if v1162 {
																										v1165 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(144896), v1161, a0, splat(v42 as u32), v1148, splat(3u32 as u32));
																										v1167 = bsl_r(v1161, ge64s(v1165, splat64((0i64 as i64) as u64)), v1159);
																										v1170 = v1167;
																										break 'b190;
																									} else {
																										v1170 = v1159;
																										break 'b190;
																									}
																								}
																								'b204: {
																									v1171 = v1170;
																									v1172 = and_r(v1154, v1171);
																									v1173 = any(&v1172);
																									if v1173 {
																										v1175 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(137216), v1172, a0, v42, v1148, 4u32);
																										v1176 = ic23b52e6a1337d0b(cx, fp.wrapping_add(137216), v1172, a1, v1175);
																										v1178 = bsl_r(v1172, ceq_r(v1176, R([vdupq_n_u32(0); 2])), v1170);
																										v1181 = v1178;
																										break 'b204;
																									} else {
																										v1181 = v1170;
																										break 'b204;
																									}
																								}
																								v1182 = v1181;
																								v1183 = and_r(v1154, v1182);
																								v1185 = bsl_r(v1183, add_r(v1149, splat(1u32 as u32)), v1149);
																								v1186 = bic_r(v1154, v657);
																								v1187 = any(&v1186);
																								if v1187 {
																									v1189 = ib12153af08d061e4(cx, fp.wrapping_add(137216), v1186, v1077);
																									(v1147, v1148, v1149) = (v1186, v1189, v1185);
																									continue 'l150;
																								} else {
																									v1092 = v1185;
																									break 'b151;
																								}
																							} else {
																								v1092 = v1149;
																								break 'b151;
																							}
																						} else {
																							v1092 = v1149;
																							break 'b151;
																						}
																					}
																				} else {
																					v1092 = v568;
																					break 'b151;
																				}
																			}
																			v1093 = add_r(v378, splat(4u32 as u32));
																			v1096 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v662, v1093), 1);
																			v1097 = ceq_r(v1096, splat(3u32 as u32));
																			v1101 = and_r(v1083, orr_r(v1097, ceq_r(v1096, splat(4u32 as u32))));
																			v1102 = and_r(v662, v1101);
																			v1104 = bsl_r(v1102, add_r(v1092, splat(1u32 as u32)), v1092);
																			v1105 = i3720fbe8cc976b4d(cx, fp.wrapping_add(137216), v662, a0, a1, v378, a4, a5, v396, v560, v658);
																			v1107 = cne_r(v1105, splat(0u32 as u32));
																			v1108 = and_r(v662, v1107);
																			v1110 = bsl_r(v1108, add_r(v1104, splat(2u32 as u32)), v1104);
																			v1111 = add_r(v378, splat(44u32 as u32));
																			{ let i = words2(v1111); stj_u32(v662, v1105, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1115 = add_r(v378, splat(48u32 as u32));
																			v1117 = add64(splat64(a1 as u64), cat_w(v1115, R([vdupq_n_u32(0); 2])));
																			v1118 = bic_r(v662, v1107);
																			{ let i = words2(v1115); stj_u32(v662, bsl_r(v1118, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1121 = add_r(v378, splat(12u32 as u32));
																			{ let i = words2(v1121); stj_u32(v662, v396, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1125 = add_r(v378, splat(16u32 as u32));
																			{ let i = words2(v1125); stj_u32(v662, v658, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1129 = add_r(v378, splat(20u32 as u32));
																			{ let i = words2(v1129); stj_u32(v662, v560, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1133 = add_r(v378, splat(32u32 as u32));
																			{ let i = words2(v1133); stj_u32(v662, v659, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1137 = add_r(v378, splat(36u32 as u32));
																			{ let i = words2(v1137); stj_u32(v662, v1110, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1141 = add_r(v378, splat(24u32 as u32));
																			v1143 = add64(splat64(a1 as u64), cat_w(v1141, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1141); stj_u64(v662, v660, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v550, v551) = (v657, v661);
																			break 'b93;
																		} else {
																			(v550, v551) = (v657, v661);
																			break 'b93;
																		}
																	}
																} else {
																	(v550, v551) = (v395, v397);
																	break 'b93;
																}
															}
															v552 = bic_r(v373, v550);
															v553 = any(&v552);
															if v553 {
																v1192 = v361.wrapping_add(1u32);
																(v360, v361, v362, v363) = (v552, v1192, v550, v551);
																continue 'l51;
															} else {
																(v366, v367) = (v550, v551);
																break 'b64;
															}
														}
													} else {
														(v366, v367) = (v362, v363);
														break 'b64;
													}
												} else {
													(v366, v367) = (v362, v363);
													break 'b64;
												}
											}
											v368 = bic_r(v108, v366);
											v369 = bsl_r(v368, splat(0u32 as u32), v367);
											v52 = v369;
											break 'b3;
										}
									} else {
										v52 = v107;
										break 'b3;
									}
								}
							} else {
								v52 = v107;
								break 'b3;
							}
						}
					} else {
						v52 = splat(1u32 as u32);
						break 'b3;
					}
				}
			} else {
				v52 = splat(1u32 as u32);
				break 'b3;
			}
		}
	}
	return v52;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4dc3f73c285cb1cf(cx: Cx) {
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
	i0158be5024a231ea(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ch_kkind`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4e13e593b892c2df(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	'b3: {
		v0 = k;
		v12 = cne_r(a4, splat(4294967295u32 as u32));
		v15 = and_r(v12, clt_r(a5, splat(64u32 as u32)));
		v16 = and_r(v0, v15);
		v17 = bic_r(v0, v15);
		v18 = add_r(a4, splat(1688u32 as u32));
		v20 = add_r(v18, mul_r(splat(8u32 as u32), a5));
		v23 = ldg_u64_o(base_on(&v16, 0u64.wrapping_add((a3 as u64))), ix_on(v16, v20), 1);
		v24 = any(&v17);
		if v24 {
			v26 = idd115af14cad5404(cx, fp.wrapping_add(10752), v17, a0, a1, a2, a6);
			v27 = bsl_w(v17, v26, v23);
			v30 = v27;
			break 'b3;
		} else {
			v30 = v23;
			break 'b3;
		}
	}
	return v30;
}

/// `po_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4eaf11aa2b113a65(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = clt_r(a2, splat(64u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v18);
		v21 = any(&v19);
		if v21 {
			v24 = v15.wrapping_add(1712u32).wrapping_add(2200u32);
			v26 = add_r(splat(v24 as u32), mul_r(splat(8u32 as u32), a2));
			v29 = ldg_u64_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v19, v26), 1);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v20);
		if v33 {
			v35 = a1.wrapping_add(72u64);
			v36 = ic178b44e5cff8453(cx, fp.wrapping_add(11776), v20, a0, a1, a2);
			v37 = i5ab4a48bba05898f(cx, fp.wrapping_add(11776), v20, a0, v16, v35, v36);
			v38 = bsl_w(v20, v37, v32);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v32;
			break 'b6;
		}
	}
	return v41;
}

/// `wv_px_chain`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4ec0a0fce2272cf7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(556u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(564u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `wn_heap`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4ef50ac2cef4cd80(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u64) {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v2 = k;
	v10 = fla((fp as u64).wrapping_add(768), 8);
	v12 = lda_u32(add64(a0, splat64(420u64 as u64)), v2);
	v13 = add_r(splat(384u32 as u32), v12);
	v14 = add_r(a1, splat(8u32 as u32));
	v16 = lda_u32(add64(a0, splat64(384u64 as u64)), v2);
	v22 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v14, mul_r(splat(8u32 as u32), v16)), splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
	stj_u32(v2, add_r(v13, v22), |j| (((fp as u64).wrapping_add(768)).wrapping_add(j as u64 * 8)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(772), 8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(772)).wrapping_add(j as u64 * 8)) as *mut u8);
	v27 = fla((fp as u64).wrapping_add(1024), 8);
	cpyb((fp as u64).wrapping_add(1024).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(768), &v2, 8);
	return ;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f25d4e15c3e2fb1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		v10 = (fp as u64).wrapping_add(31744);
		if5bc16c1213ea05c(cx, fp.wrapping_add(17408), v0, a0, a1, a2, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = if4efe24dd03617c6(cx, fp.wrapping_add(17408), v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f28b72b811ea82a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v15 = 0u32;
		v20 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v20 > 15u32)) {
			v25 = 15u32;
			break 'b3;
		} else {
			v25 = v20;
			break 'b3;
		}
	}
	'b6: {
		v29 = ice07057a28c3e1de(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v25)).wrapping_add(a4), 1u32);
		v30 = (v29 as u32);
		if ((v30 != 255u32)) {
			v35 = splat(v30 as u32);
			break 'b6;
		} else {
			(v37, v38, v39) = (v0, v0, splat(v15 as u32));
			'l7: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = i2c6f17293f0d4ba4(cx, fp.wrapping_add(3072), v46, a0, a1, a2, a6, a7);
					v48 = bsl_r(v46, splat(v47 as u32), v39);
					v49 = bic_r(v37, v46);
					(v37, v38, v39) = (v49, v46, v48);
					continue 'l7;
				} else {
					v35 = v39;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `consolidate_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f9bc2d8d583aac2(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v5: R<2>;
	let mut v52: i32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<2>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v125: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v193: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v208: u32;
	v5 = k;
	v52 = 0i32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(57856);
	ifda0216f638d56dc(cx, fp.wrapping_add(40960), v5, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(8704), 176);
	v63 = (l64(v62)[first(&v5) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = ic2c17aa8155b9af3(cx, fp.wrapping_add(40960), v5, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = ib9bd12cf59c960a7(cx, fp.wrapping_add(40960), v5, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words2(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = fla((fp as u64).wrapping_add(27904), 216);
			v129 = (fp as u64).wrapping_add(27904);
			v130 = (fp as u64).wrapping_add(60928);
			i0e2e9fe770bd96dc(cx, fp.wrapping_add(40960), v5, v58, v73, v76, true, v129.wrapping_sub(v130));
			v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v135 = v73.wrapping_add(4u64);
			v136 = (((v135 as u64)) as *const u32).read_unaligned();
			v137 = if4efe24dd03617c6(cx, fp.wrapping_add(40960), v5, v58, v136);
			v138 = fla((fp as u64).wrapping_add(36864), 64);
			v139 = (fp as u64).wrapping_add(36864);
			v140 = (fp as u64).wrapping_add(44032);
			i7c01ab7a53887ba9(cx, fp.wrapping_add(40960), v5, v137, v134, v139.wrapping_sub(v140));
			v144 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v148 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v150 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v151 = (((v135 as u64)) as *const u32).read_unaligned();
			v152 = if4efe24dd03617c6(cx, fp.wrapping_add(40960), v5, v58, v151);
			(v154, v155, v156) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b17: {
					v159 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v154) as u32), a30);
					v161 = clt_r(add_r(splat(v154 as u32), a30), splat(64u32 as u32));
					v164 = and_r(v161, clt_r(v159, v134));
					v165 = and_r(v5, v164);
					v166 = bic_r(v5, v164);
					v167 = any(&v165);
					if v167 {
						v174 = lda_u32(add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), v159)), R([vdupq_n_u32(0); 2]))), v165);
						v177 = v174;
						break 'b17;
					} else {
						v177 = splat(v52 as u32);
						break 'b17;
					}
				}
				'b22: {
					v178 = bsl_r(v166, splat((0i64 as i32) as u32), v177);
					v180 = cne_r(v178, splat((0i64 as i32) as u32));
					v181 = bic_r(v5, v180);
					v183 = i61bcfa55701745d2(cx, fp.wrapping_add(40960), v5, bsl_r(v181, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v184 = v155.wrapping_add(v183);
					v186 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v178.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v187 = bic_r(v5, v186);
					v189 = i61bcfa55701745d2(cx, fp.wrapping_add(40960), v5, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v190 = v156.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v193 = v154.wrapping_add(a31);
						if v191 {
							if ((v193 < 64u32)) {
								(v154, v155, v156) = (v193, v184, v190);
								continue 'l14;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				if v89 {
					v201 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v88) as u64 * 64)) as *const u64).read_unaligned();
					v202 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					v203 = 4u32.wrapping_mul(v85);
					(((v201.wrapping_add(((v202.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v184);
					v208 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					(((v201.wrapping_add(((v208.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `ch_is_agg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4f9dc65114ef73c6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	'b3: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = (l64(a1)[first(&v1) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
			v20 = i623357a786526f15(cx, fp.wrapping_add(8192), v1, a0, v19, a2, splat(4u32 as u32));
			v22 = lda_u32_o(add64(a1, splat64(432u64 as u64)), v1);
			v24 = eq64(v20, cat_w(v22, R([vdupq_n_u32(0); 2])));
			v28 = v24;
			break 'b3;
		} else {
			v26 = ia3832fbc4d89846b(cx, fp.wrapping_add(0), v1, v7, v11, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `ungiven_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4fa1fc306403c433(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v86: R<2>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v93: u64;
	let mut v89: R<4>;
	let mut v107: u32;
	'b5: {
		v4 = k;
		v17 = ibb9ec9bac089ce05(cx, fp.wrapping_add(8192), v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 2]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(4u64.wrapping_mul(((v38 as u64)))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = i3dc533730280eee0(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(8192), v53, a0, a1, a2, v88);
										i91225793c7ae9338(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v107 = v88.wrapping_add(1u32);
											if v54 {
												if ((v107 < a4)) {
													v88 = v107;
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v93 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						(((a5.wrapping_add(((v93.wrapping_add(4u64.wrapping_mul(((a6 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
						i70abfe8d9069e430(cx, fp.wrapping_add(9728), v53, a5, a6, (-1i64 as i32));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `wv_run_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4fa381754b267ffe(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v32: R<4>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v0);
			v22 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
			v27 = lda_u32_o(add64(v20, mul64(cat_w(add_r(v22, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v0);
			v28 = i3156f28262064e8b(cx, fp.wrapping_add(16896), v0, a0, v27);
			v30 = ia84b22cd7130f0bc(cx, fp.wrapping_add(8704), v0, v28, and_r(a3, splat(268435455u32 as u32)), a4);
			v34 = v30;
			break 'b3;
		} else {
			v32 = ic296e3982780fff4(cx, fp.wrapping_add(0), v0, v9, v13, a2, a3, a4);
			v34 = v32;
			break 'b3;
		}
	}
	return v34;
}

/// `wv_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4fdc13a49792f72e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: bool;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(40u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = i32c3ea0225e64711(cx, fp.wrapping_add(3072), v1, v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b9: {
						v25 = i04930f591700c3be(cx, fp.wrapping_add(2048), v1, a0, v16);
						if v25 {
							v27 = v17.wrapping_add((1i64 as i64));
							v30 = v27;
							break 'b9;
						} else {
							v30 = v17;
							break 'b9;
						}
					}
					v31 = any(&v1);
					if v31 {
						v33 = i7206713b24d9e912(cx, fp.wrapping_add(2048), v1, a0, a1, v16);
						if v31 {
							if ((v33 != 4294967295u32)) {
								(v16, v17) = (v33, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4fe85f7897f9ca48(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64) {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: R<4>;
	let mut v48: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v89: R<4>;
	'b3: {
		v0 = k;
		v14 = mul_r(splat(8u32 as u32), a3);
		v20 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v22 = i3156f28262064e8b(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v20)));
		v28 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v34 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v36 = i3156f28262064e8b(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v34)));
		v42 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v48 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v54 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v56 = i3156f28262064e8b(cx, fp.wrapping_add(18432), v0, a0, (lo::<2, 4>(v54)));
		v57 = fla((fp as u64).wrapping_add(6400), 184);
		v58 = (l64(v22)[first(&v0) & 7] as u64);
		v60 = eq64(v22, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v36)[first(&v0) & 7] as u64);
		v64 = eq64(v36, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v56)[first(&v0) & 7] as u64);
		v69 = eq64(v56, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a2)[first(&v0) & 7] as u64);
		v74 = eq64(a2, splat64(v72 as u64));
		v75 = bic_r(v0, v74);
		v76 = orr_r(v71, v75);
		v77 = any(&v76);
		if v77 {
			v79 = (fp as u64).wrapping_add(6400);
			v80 = (fp as u64).wrapping_add(26112);
			i95dab648530ffbc9(cx, fp.wrapping_add(18432), v0, v22, v28, v36, v42, v48, v56, a2, v79.wrapping_sub(v80));
			break 'b3;
		} else {
			v84 = (fp as u64).wrapping_add(6400);
			v85 = (fp as u64).wrapping_add(26112);
			ib3596137db8a8d69(cx, fp.wrapping_add(18432), v0, v58, v28, v62, v42, v48, v67, v72, v84.wrapping_sub(v85));
			break 'b3;
		}
	}
	v89 = fla((fp as u64).wrapping_add(12288), 184);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 184);
	return ;
}

/// `wv_xemit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i4ffe3e24a6331537(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: u32, a7: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(splat(a6 as u32), a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			ie709fa1d5c11dd10(cx, fp.wrapping_add(11776), v1, v15, a1, a5, v20, a4, v24, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `rr_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5034576dc019e01e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v0);
	v15 = ie1e0575341a8d21c(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i9f07df18b1ab11c1(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = ic2e5e6f008fb052b(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

