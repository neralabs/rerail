//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0610ff04e256b4cd(cx: Cx) {
	let mut v11: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v53: u32;
	let mut v61: i32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v108: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v112: u32;
	let mut v116: u64;
	let mut v119: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: u64;
	let mut v138: u32;
	let mut v139: bool;
	let mut v153: R<1>;
	let mut v150: u32;
	let mut v151: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: bool;
	let mut v154: bool;
	let mut v162: R<1>;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: u64;
	let mut v201: u64;
	let mut v205: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: bool;
	let mut v170: u32;
	let mut v164: i32;
	let mut v166: R<1>;
	let mut v218: bool;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v236: u32;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v245: bool;
	let mut v248: bool;
	let mut v250: i32;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v292: bool;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v299: bool;
	let mut v285: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v341: u32;
	let mut v348: u32;
	let mut v343: u32;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v328: u32;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v338: R<1>;
	let mut v387: u32;
	let mut v389: u32;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v357: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v432: u64;
	let mut v402: R<2>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v437: u32;
	let mut v438: R<2>;
	let mut v440: u32;
	let mut v407: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v364: R<1>;
	let mut v365: u32;
	let mut v452: u32;
	let mut v453: u32;
	let mut v454: u32;
	let mut v463: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v384: R<1>;
	let mut v455: R<1>;
	let mut v456: R<2>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v409: R<1>;
	let mut v410: u32;
	let mut v468: R<1>;
	let mut v471: R<1>;
	let mut v429: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v925: u32;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v929: u32;
	let mut v933: u32;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v930: u32;
	let mut v939: u32;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v493: R<1>;
	let mut v494: u32;
	let mut v497: R<2>;
	let mut v549: R<1>;
	let mut v550: u32;
	let mut v941: bool;
	let mut v499: R<1>;
	let mut v520: R<1>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: u32;
	let mut v943: u32;
	let mut v1028: u32;
	let mut v1029: u32;
	let mut v500: R<1>;
	let mut v501: u32;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v517: u32;
	let mut v521: R<1>;
	let mut v523: R<2>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v528: u32;
	let mut v530: R<2>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v947: u32;
	let mut v1031: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v948: R<2>;
	let mut v953: R<1>;
	let mut v1026: u32;
	let mut v1033: R<2>;
	let mut v1036: R<1>;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1042: R<1>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1057: R<1>;
	let mut v1060: R<2>;
	let mut v1063: R<1>;
	let mut v1064: R<2>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v678: R<1>;
	let mut v679: u32;
	let mut v682: R<2>;
	let mut v729: R<1>;
	let mut v730: u32;
	let mut v954: bool;
	let mut v1070: R<2>;
	let mut v1075: R<1>;
	let mut v1076: u32;
	let mut v1073: R<2>;
	let mut v1110: R<1>;
	let mut v1111: u32;
	let mut v1246: u64;
	let mut v1251: u64;
	let mut v684: R<1>;
	let mut v705: R<1>;
	let mut v731: R<2>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v741: R<1>;
	let mut v743: R<1>;
	let mut v744: u32;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v956: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1084: R<1>;
	let mut v1086: R<1>;
	let mut v1087: u32;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1119: R<1>;
	let mut v1121: R<1>;
	let mut v1122: u32;
	let mut v685: R<1>;
	let mut v686: u32;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: u32;
	let mut v706: R<1>;
	let mut v708: R<2>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v713: u32;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v611: u32;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v1021: u32;
	let mut v1091: R<1>;
	let mut v1093: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<1>;
	let mut v1098: u32;
	let mut v1100: R<2>;
	let mut v1128: R<1>;
	let mut v1129: bool;
	let mut v721: R<2>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v755: R<2>;
	let mut v756: R<1>;
	let mut v615: R<2>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v655: u32;
	let mut v630: R<2>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v639: R<2>;
	let mut v643: u32;
	let mut v972: R<1>;
	let mut v978: R<1>;
	let mut v976: R<1>;
	let mut v1103: R<2>;
	let mut v1104: R<2>;
	let mut v1108: bool;
	let mut v1133: R<2>;
	let mut v1134: R<1>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v646: u32;
	let mut v647: u32;
	let mut v1230: R<1>;
	let mut v1233: R<1>;
	let mut v879: u64;
	let mut v880: u32;
	let mut v855: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v650: u64;
	let mut v651: u32;
	let mut v653: u32;
	let mut v983: R<1>;
	let mut v987: R<1>;
	let mut v985: R<1>;
	let mut v1239: R<2>;
	let mut v1240: R<1>;
	let mut v1241: u32;
	let mut v1242: u32;
	let mut v1244: u32;
	let mut v1142: R<1>;
	let mut v1143: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<1>;
	let mut v1156: R<1>;
	let mut v1157: u32;
	let mut v857: u32;
	let mut v865: u32;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: u64;
	let mut v870: R<1>;
	let mut v874: R<2>;
	let mut v875: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: R<1>;
	let mut v899: u32;
	let mut v900: R<2>;
	let mut v902: R<1>;
	let mut v779: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: u32;
	let mut v666: u32;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1164: R<1>;
	let mut v1166: R<1>;
	let mut v1167: u32;
	let mut v858: u32;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<2>;
	let mut v908: R<2>;
	let mut v909: R<1>;
	let mut v910: u32;
	let mut v911: u32;
	let mut v912: R<2>;
	let mut v913: R<1>;
	let mut v914: u32;
	let mut v915: u32;
	let mut v916: u32;
	let mut v794: R<2>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v802: R<2>;
	let mut v803: R<1>;
	let mut v834: u32;
	let mut v809: R<2>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v818: R<2>;
	let mut v822: u32;
	let mut v995: R<1>;
	let mut v997: R<2>;
	let mut v998: R<2>;
	let mut v1000: R<1>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: bool;
	let mut v1171: R<2>;
	let mut v1172: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1179: R<2>;
	let mut v1180: R<1>;
	let mut v1211: u32;
	let mut v1186: R<2>;
	let mut v1190: R<1>;
	let mut v1191: R<1>;
	let mut v1195: R<2>;
	let mut v1199: u32;
	let mut v886: u32;
	let mut v774: R<2>;
	let mut v825: u32;
	let mut v826: u32;
	let mut v1152: R<2>;
	let mut v1153: R<2>;
	let mut v1202: u32;
	let mut v1203: u32;
	let mut v889: u32;
	let mut v829: u64;
	let mut v830: u32;
	let mut v832: u32;
	let mut v1015: R<1>;
	let mut v1206: u64;
	let mut v1207: u32;
	let mut v1209: u32;
	let mut v845: u32;
	let mut v1222: u32;
	'b5: {
		v11 = R([vdupq_n_u32(u32::MAX); 1]);
		v12 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(3) as u64);
		v16 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 272);
		v53 = 0u32;
		v61 = 0i32;
		v65 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v15 as u64)) as *const u32).read_unaligned();
		if ((v39 != 0)) {
			v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v75 = (((v39.wrapping_add((((v40 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v71 >= v75)) {
				return;
			} else {
				v80 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v85 = (((v39.wrapping_add((((v40.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v80 >= v85)) {
					return;
				} else {
					v89 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v94 = (((v39.wrapping_add((((v40.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v89 >= v94)) {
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
	v99 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v100 = iota(cx.lid0);
	v101 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v102 = (cx.fp as u64 + 16896);
	v103 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v12, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38);
	v105 = (cx.fp as u64 + 46592);
	{ let f = [(v105 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v103 as u64) as *mut u8, 176); }
	{ let f = [(v103 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v102 as u64) as *mut u8, 176); }
	v108 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v99);
	if ((v108 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v112 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v17, v15, v108);
			v116 = v13.wrapping_add((((v108.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v119 = v14.wrapping_add(((v108.wrapping_mul(v67) as u64)));
			v125 = ((v108.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v126 = v16.wrapping_add(v125);
			v127 = v17.wrapping_add(v125);
			v128 = v99.wrapping_sub(v112);
			v130 = ceq_r(v100, splat(0u32 as u32));
			v131 = any(&v130);
			if v131 {
				'b17: {
					v133 = v45.wrapping_add(0u64);
					v138 = (((v126.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v139 = (v128 >= v138);
					if v139 {
						v153 = splat(if v139 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v150 = (((v127.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v151 = (v150 != 0u32);
							if v151 {
								v162 = splat(if v151 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v158 = (((v127.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v160 = bsl_r(v130, splat(if ((v158 != 0u32)) { u32::MAX } else { 0 }), splat(if v151 { u32::MAX } else { 0 }));
								v162 = v160;
								break 'b24;
							}
						}
						v164 = (words1(and_r(v162, splat(1)))[first(&v130)] as i32);
						v166 = bsl_r(v130, splat(if ((v164 != 0)) { u32::MAX } else { 0 }), splat(if v139 { u32::MAX } else { 0 }));
						v153 = v166;
						break 'b17;
					}
				}
				'b27: {
					v154 = (words1(v153)[first(&v130)] != 0);
					if v154 {
						v170 = 1u32;
						break 'b27;
					} else {
						v170 = 0u32;
						break 'b27;
					}
				}
				(((v133 as u64)) as *mut u32).write_unaligned(v170);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v143 = v45.wrapping_add(0u64);
		v144 = (((v143 as u64)) as *const u32).read_unaligned();
		v145 = (v144 != 0u32);
		if v145 {
			return;
		} else {
			'b28: {
				v175 = (((v116.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v102, v175);
				v178 = (((v116.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v11, v102, v178);
				v180 = (cx.fp as u64 + 29696);
				{ let f = [(v102 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v180 as u64) as *mut u8, 176); }
				v182 = (cx.fp as u64 + 37632);
				v183 = (cx.fp as u64 + 48896);
				core::ptr::write_bytes((v183 as u64) as *mut u8, 0, 8);
				v185 = (((v119 as u64)) as *const u64).read_unaligned();
				(((v183 as u64)) as *mut u32).write_unaligned(((v185 as u32)));
				v188 = (cx.fp as u64 + 48900);
				v190 = (((v119.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v188 as u64)) as *mut u32).write_unaligned(((v190 as u32)));
				v193 = (cx.fp as u64 + 49152);
				{ let f = [(v183 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v193 as u64) as *mut u8, 8); }
				v195 = (cx.fp as u64 + 37888);
				{ let f = [(v193 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v195 as u64) as *mut u8, 8); }
				{ let f = [(v195 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v182 as u64) as *mut u8, 8); }
				v198 = (cx.fp as u64 + 38144);
				core::ptr::write_bytes((v183 as u64) as *mut u8, 0, 8);
				v201 = (((v119.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v183 as u64)) as *mut u32).write_unaligned(((v201 as u32)));
				v205 = (((v119.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v188 as u64)) as *mut u32).write_unaligned(((v205 as u32)));
				{ let f = [(v183 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v193 as u64) as *mut u8, 8); }
				v209 = (cx.fp as u64 + 38400);
				{ let f = [(v193 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v209 as u64) as *mut u8, 8); }
				{ let f = [(v209 as u64); 16]; core::ptr::copy(f[first(&v11)] as *const u8, (v198 as u64) as *mut u8, 8); }
				v212 = (cx.fp as u64 + 37636);
				v213 = (((v212 as u64)) as *const u32).read_unaligned();
				v214 = (v213 != 4294967295u32);
				if v214 {
					v218 = true;
					break 'b28;
				} else {
					v218 = v214;
					break 'b28;
				}
			}
			'b31: {
				v219 = fla(cx.fp as u64 + 39168, 24);
				v220 = fla(cx.fp as u64 + 39936, 24);
				idd625d8ab16d2521(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v180, v182);
				v222 = fla(cx.fp as u64 + 60928, 24);
				cpy(at((cx.fp as u64 + 39936), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 39168), iota(0), 24), at((cx.fp as u64 + 39936), iota(0), 24), &v11, 24);
				v225 = fla(cx.fp as u64 + 40704, 24);
				v226 = fla(cx.fp as u64 + 41472, 24);
				idd625d8ab16d2521(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v11, v180, v198);
				cpy(at((cx.fp as u64 + 41472), iota(0), 24), at((cx.fp as u64 + 60928), iota(0), 24), &v11, 24);
				cpy(at((cx.fp as u64 + 40704), iota(0), 24), at((cx.fp as u64 + 41472), iota(0), 24), &v11, 24);
				if v218 {
					v231 = fla(cx.fp as u64 + 39184, 24);
					v232 = ld_u32(((cx.fp as u64 + 39184)) as *const u8, iota(0), 24);
					v233 = (((cx.fp as u64 + 39184).wrapping_add(first(&v11) as u64 * 24)) as *const u32).read_unaligned();
					v236 = v233;
					break 'b31;
				} else {
					v236 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				if v218 {
					v240 = false;
					break 'b34;
				} else {
					v240 = v218;
					break 'b34;
				}
			}
			'b37: {
				if v240 {
					v242 = fla(cx.fp as u64 + 39188, 24);
					v243 = cne_r(ld_u8(((cx.fp as u64 + 39188)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v244 = ((((cx.fp as u64 + 39188).wrapping_add(first(&v11) as u64 * 24)) as *const u8).read_unaligned() != 0);
					v245 = (!v244);
					v248 = v245;
					break 'b37;
				} else {
					v248 = v240;
					break 'b37;
				}
			}
			v250 = (((v119.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
			v251 = (v250 as u32);
			(v253, v254, v255) = (v11, v100, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v256 = any(&v253);
					if v256 {
						v259 = clt_r(v254, splat(v236 as u32));
						v260 = and_r(v253, v259);
						v261 = any(&v260);
						if v261 {
							'b48: {
								v264 = iedc54536761b9e9e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v260, splat64(v180 as u64), v219, v254);
								v265 = cne_r(v264, splat(4294967295u32 as u32));
								v266 = v265;
								v267 = and_r(v260, v266);
								v268 = any(&v267);
								if v268 {
									v271 = fla(cx.fp as u64 + 44032, 4);
									v272 = ib58d00b00980b793(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v267, splat64(v180 as u64), v119, false, v264, v271);
									v274 = bsl_r(v267, cne_r(v272, splat((0i64 as i32) as u32)), v265);
									v277 = v274;
									break 'b48;
								} else {
									v277 = v265;
									break 'b48;
								}
							}
							v278 = v277;
							v279 = bic_r(v260, v278);
							v282 = bsl_r(v260, add_r(v255, bsl_r(v279, splat(0u32 as u32), splat(1u32 as u32))), v255);
							if v261 {
								v285 = bsl_r(v260, add_r(v254, splat(v101 as u32)), v254);
								(v253, v254, v255) = (v260, v285, v282);
								continue 'l38;
							} else {
								(v288, v289, v290, v291) = (v11, v100, splat(0u32 as u32), v282);
								break 'b43;
							}
						} else {
							(v288, v289, v290, v291) = (v11, v100, splat(0u32 as u32), v255);
							break 'b43;
						}
					} else {
						(v288, v289, v290, v291) = (v11, v100, splat(0u32 as u32), v255);
						break 'b43;
					}
				}
				'l43: loop {
					'b51: {
						v292 = any(&v288);
						if v292 {
							v302 = clt_r(v289, splat(0u32 as u32));
							v303 = and_r(v288, v302);
							v304 = any(&v303);
							if v304 {
								'b60: {
									v308 = (((v119.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v309 = fla(cx.fp as u64 + 44032, 8);
									v310 = ibe22ea0268cc4af9(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v303, splat64(v180 as u64), v225, splat64(v198 as u64), v308, v289, v309);
									v314 = ceq_r(v310, splat((0i64 as i32) as u32));
									v315 = and_r(v303, v314);
									v316 = bic_r(v303, v315);
									v317 = any(&v316);
									if v317 {
										v321 = bsl_r(v316, add_r(v290, splat(0u32 as u32)), v290);
										if v248 {
											v328 = (((v119.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v330 = (((v119.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v331 = ld64n((cx.fp as u64 + 44032) as u64);
											v332 = id91569edbcea3c99(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v316, v180, v182, v328, v330, v331, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v251);
											v334 = bsl_r(v316, add_r(v291, v332), v291);
											(v324, v325) = (v321, v334);
											break 'b60;
										} else {
											(v324, v325) = (v321, v291);
											break 'b60;
										}
									} else {
										(v324, v325) = (v290, v291);
										break 'b60;
									}
								}
								if v304 {
									v338 = bsl_r(v303, add_r(v289, splat(v101 as u32)), v289);
									(v288, v289, v290, v291) = (v303, v338, v324, v325);
									continue 'l43;
								} else {
									(v294, v295) = (v325, v324);
									break 'b51;
								}
							} else {
								(v294, v295) = (v291, v290);
								break 'b51;
							}
						} else {
							(v294, v295) = (v291, v290);
							break 'b51;
						}
					}
					'b61: {
						v296 = and_r(v100, splat(15));
						v297 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-4))));
						v298 = v101.checked_div(16u32).unwrap_or(0);
						v299 = (v298 <= 1u32);
						if v299 {
							v341 = { let v = words1(v294); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v348 = v341;
							break 'b61;
						} else {
							'b68: {
								v343 = { let v = words1(v294); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v345 = ceq_r(v296, splat(0u32 as u32));
								v346 = any(&v345);
								if v346 {
									{ let i = words1(v297); stj_u32(v345, splat(v343 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b68;
								} else {
									break 'b68;
								}
							}
							v357 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v360, v361) = (v11, v296);
							'l72: loop {
								'b84: {
									v362 = any(&v360);
									if v362 {
										v369 = clt_r(v361, splat(v298 as u32));
										v370 = and_r(v360, v369);
										v371 = any(&v370);
										if v371 {
											v377 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v370, v361), 4);
											v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v370, add_r(v378, v377), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v371 {
												v384 = bsl_r(v370, add_r(v361, splat(16u32 as u32)), v361);
												(v360, v361) = (v370, v384);
												continue 'l72;
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									} else {
										break 'b84;
									}
								}
								v364 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v365 = { let v = words1(v364); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v348 = v365;
								break 'b61;
							}
						}
					}
					'b69: {
						if v299 {
							v387 = { let v = words1(v295); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							break 'b69;
						} else {
							'b75: {
								v389 = { let v = words1(v295); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v391 = ceq_r(v296, splat(0u32 as u32));
								v392 = any(&v391);
								if v392 {
									{ let i = words1(v297); stj_u32(v391, splat(v389 as u32), |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b75;
								} else {
									break 'b75;
								}
							}
							v402 = fla(cx.fp as u64 + 50688, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
							(v405, v406) = (v11, v296);
							'l81: loop {
								'b96: {
									v407 = any(&v405);
									if v407 {
										v414 = clt_r(v406, splat(v298 as u32));
										v415 = and_r(v405, v414);
										v416 = any(&v415);
										if v416 {
											v422 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v415, v406), 4);
											v423 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v415, add_r(v423, v422), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v416 {
												v429 = bsl_r(v415, add_r(v406, splat(16u32 as u32)), v406);
												(v405, v406) = (v415, v429);
												continue 'l81;
											} else {
												break 'b96;
											}
										} else {
											break 'b96;
										}
									} else {
										break 'b96;
									}
								}
								v409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
								v410 = { let v = words1(v409); let b = bits(&v11); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								break 'b69;
							}
						}
					}
					'b80: {
						if v131 {
							'b85: {
								v432 = v46.wrapping_add(0u64);
								if v218 {
									v444 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v130, v176, v348);
									v447 = v444;
									break 'b85;
								} else {
									v447 = splat(4294967295u32 as u32);
									break 'b85;
								}
							}
							(((v432 as u64)) as *mut u32).write_unaligned((words1(v447)[last(&v130)] as u32));
							(((v46.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
							break 'b80;
						} else {
							break 'b80;
						}
					}
					'b93: {
						v437 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v438 = fla(cx.fp as u64 + 44032, 4);
						v440 = (((v46.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						{ let v: R<1> = splat(v440 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44032)) as *mut u32).add(16 * r), v.0[r]); } }
						if ((0u32 < v236)) {
							(v452, v453, v454) = (0u32, 0u32, 0u32);
							'l92: loop {
								'b103: {
									v455 = add_r(splat(v452 as u32), v100);
									v456 = fla(cx.fp as u64 + 45568, 4);
									{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45568)) as *mut u32).add(16 * r), v.0[r]); } }
									v459 = clt_r(v455, splat(v236 as u32));
									v460 = bic_r(v11, v459);
									v461 = any(&v459);
									if v461 {
										v468 = iedc54536761b9e9e(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v459, splat64(v180 as u64), v219, v455);
										v471 = v468;
										break 'b103;
									} else {
										v471 = splat(v53 as u32);
										break 'b103;
									}
								}
								'b109: {
									v472 = bsl_r(v460, splat(4294967295u32 as u32), v471);
									v474 = cne_r(v472, splat(4294967295u32 as u32));
									v475 = bic_r(v11, v474);
									v476 = any(&v474);
									if v476 {
										v478 = ib58d00b00980b793(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v474, splat64(v180 as u64), v119, false, v472, v456);
										v481 = v478;
										break 'b109;
									} else {
										v481 = splat(v61 as u32);
										break 'b109;
									}
								}
								'b131: {
									v482 = bsl_r(v475, splat((0i64 as i32) as u32), v481);
									v483 = fla(cx.fp as u64 + 46336, 8);
									v484 = cne_r(v482, splat((0i64 as i32) as u32));
									v485 = v484;
									v486 = bic_r(v11, v485);
									v487 = bsl_r(v486, splat(0u32 as u32), splat(1u32 as u32));
									if v299 {
										'b123: {
											v489 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v491 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v494 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v494 < 16u32)) {
												v499 = v487;
												'l122: loop {
													v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v501 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v502 = { let v = words1(v499); let l = words1(splat(v501 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v503 = iota(cx.lid0 % 32);
													v505 = cge_r(v503, splat(v501 as u32));
													v506 = bic_r(v11, v505);
													v507 = bsl_r(v506, v499, v502);
													v508 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v510 = cge_r(v296, v508);
													v512 = bsl_r(v510, add_r(v499, v507), v499);
													v513 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v513.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v516 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v517 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v517 < 16u32)) {
														v499 = v512;
														continue 'l122;
													} else {
														v520 = v512;
														break 'b123;
													}
												}
											} else {
												v520 = v487;
												break 'b123;
											}
										}
										v521 = { let v = words1(v520); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v521; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v523 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v520, v487), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v526 = fla(cx.fp as u64 + 50436, 8);
										v527 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v528 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v528 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v530 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										break 'b131;
									} else {
										v497 = fla(cx.fp as u64 + 50688, 4);
										(v549, v550) = (v487, 1u32);
										'l119: loop {
											v551 = fla(cx.fp as u64 + 55296, 4);
											v552 = { let v = words1(v549); let l = words1(splat(v550 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v552; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v554 = iota(cx.lid0 % 32);
											v556 = cge_r(v554, splat(v550 as u32));
											v557 = bic_r(v11, v556);
											v558 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v559 = bsl_r(v557, v549, v558);
											v561 = cge_r(v296, splat(v550 as u32));
											v563 = bsl_r(v561, add_r(v549, v559), v549);
											v564 = v550.wrapping_shl(1u32 as u32);
											if ((v564 < 16u32)) {
												(v549, v550) = (v563, v564);
												continue 'l119;
											} else {
												'b140: {
													{ let v: R<1> = v563; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v570 = ceq_r(v296, splat(15u32 as u32));
													v571 = any(&v570);
													if v571 {
														v575 = add64(splat64(v45 as u64), mul64(cat_w(v297, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v576 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v297); stj_u32(v570, v576, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b140;
													} else {
														break 'b140;
													}
												}
												'b189: {
													if ((v298 <= 16u32)) {
														v584 = clt_r(v296, splat(v298 as u32));
														v585 = bic_r(v11, v584);
														v589 = ld_u32(base_on(&v584, 0u64.wrapping_add((v45 as u64))), ix_on(v584, v296), 4);
														v590 = bsl_r(v585, splat(0u32 as u32), v589);
														(v598, v599) = (v590, 1u32);
														'l159: loop {
															v600 = { let v = words1(v598); let l = words1(splat(v599 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v600; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v603 = cge_r(v554, splat(v599 as u32));
															v604 = bic_r(v11, v603);
															v605 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v606 = bsl_r(v604, v598, v605);
															v608 = cge_r(v296, splat(v599 as u32));
															v610 = bsl_r(v608, add_r(v598, v606), v598);
															v611 = v599.wrapping_shl(1u32 as u32);
															if ((v611 < 16u32)) {
																(v598, v599) = (v610, v611);
																continue 'l159;
															} else {
																v615 = fla(cx.fp as u64 + 50432, 8);
																v616 = sub_r(v610, v590);
																v618 = { let v = words1(v616); let l = words1(and_r(v297, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v619 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v618, v619), v487), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v623 = fla(cx.fp as u64 + 50436, 8);
																v624 = { let v = words1(v610); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v624, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b189;
															}
														}
													} else {
														'b178: {
															if v131 {
																'b192: {
																	if v131 {
																		if ((0u32 < v298)) {
																			(v646, v647) = (0u32, 0u32);
																			'l202: loop {
																				v650 = v45.wrapping_add((((v646 as u64)).wrapping_mul(4u64)));
																				v651 = (((v650 as u64)) as *const u32).read_unaligned();
																				(((v650 as u64)) as *mut u32).write_unaligned(v647);
																				v653 = v647.wrapping_add(v651);
																				if v131 {
																					v666 = v646.wrapping_add(1u32);
																					if v131 {
																						if ((v666 < v298)) {
																							(v646, v647) = (v666, v653);
																							continue 'l202;
																						} else {
																							v655 = v653;
																							break 'b192;
																						}
																					} else {
																						v655 = v653;
																						break 'b192;
																					}
																				} else {
																					v655 = v653;
																					break 'b192;
																				}
																			}
																		} else {
																			v655 = 0u32;
																			break 'b192;
																		}
																	} else {
																		v655 = 0u32;
																		break 'b192;
																	}
																}
																(((v45.wrapping_add((((v298 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v655);
																break 'b178;
															} else {
																break 'b178;
															}
														}
														v630 = fla(cx.fp as u64 + 50432, 8);
														v634 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v297, 4);
														v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v634, v635), v487), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v639 = fla(cx.fp as u64 + 50436, 8);
														v643 = (((v45.wrapping_add((((v298 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v643 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b189;
													}
												}
												v594 = fla(cx.fp as u64 + 50432, 8);
												v595 = fla(cx.fp as u64 + 51712, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												break 'b131;
											}
										}
									}
								}
								'b171: {
									v537 = fla(cx.fp as u64 + 51712, 8);
									v538 = fla(cx.fp as u64 + 46592, 8);
									cpy(at((cx.fp as u64 + 46592), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46336), iota(0), 8), at((cx.fp as u64 + 46592), iota(0), 8), &v11, 8);
									v541 = fla(cx.fp as u64 + 46848, 8);
									v542 = v482;
									v545 = and_r(v484, ceq_r(v542, splat(v251 as u32)));
									v546 = bic_r(v11, v545);
									v547 = bsl_r(v546, splat(0u32 as u32), splat(1u32 as u32));
									if v299 {
										'b156: {
											v674 = fla(cx.fp as u64 + 50688, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
											v676 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(1u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v678 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v679 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
											if ((v679 < 16u32)) {
												v684 = v547;
												'l155: loop {
													v685 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v686 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													v687 = { let v = words1(v684); let l = words1(splat(v686 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v688 = iota(cx.lid0 % 32);
													v690 = cge_r(v688, splat(v686 as u32));
													v691 = bic_r(v11, v690);
													v692 = bsl_r(v691, v684, v687);
													v693 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v695 = cge_r(v296, v693);
													v697 = bsl_r(v695, add_r(v684, v692), v684);
													v698 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													{ let v: R<1> = R(core::array::from_fn(|r| vshlq_u32(v698.0[r], vdupq_n_s32((((1u32 as u32) % 32) as i32))))); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v701 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v702 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													if ((v702 < 16u32)) {
														v684 = v697;
														continue 'l155;
													} else {
														v705 = v697;
														break 'b156;
													}
												}
											} else {
												v705 = v547;
												break 'b156;
											}
										}
										v706 = { let v = words1(v705); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v706; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v708 = fla(cx.fp as u64 + 50432, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v705, v547), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v711 = fla(cx.fp as u64 + 50436, 8);
										v712 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v713 = (((cx.fp as u64 + 50688).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v713 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
										break 'b171;
									} else {
										v682 = fla(cx.fp as u64 + 50688, 4);
										(v729, v730) = (v547, 1u32);
										'l148: loop {
											v731 = fla(cx.fp as u64 + 55296, 4);
											v732 = { let v = words1(v729); let l = words1(splat(v730 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											{ let v: R<1> = v732; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											v734 = iota(cx.lid0 % 32);
											v736 = cge_r(v734, splat(v730 as u32));
											v737 = bic_r(v11, v736);
											v738 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
											v739 = bsl_r(v737, v729, v738);
											v741 = cge_r(v296, splat(v730 as u32));
											v743 = bsl_r(v741, add_r(v729, v739), v729);
											v744 = v730.wrapping_shl(1u32 as u32);
											if ((v744 < 16u32)) {
												(v729, v730) = (v743, v744);
												continue 'l148;
											} else {
												'b188: {
													{ let v: R<1> = v743; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
													v750 = ceq_r(v296, splat(15u32 as u32));
													v751 = any(&v750);
													if v751 {
														v755 = add64(splat64(v45 as u64), mul64(cat_w(v297, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v756 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(v297); stj_u32(v750, v756, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b188;
													} else {
														break 'b188;
													}
												}
												'b242: {
													if ((v298 <= 16u32)) {
														v764 = clt_r(v296, splat(v298 as u32));
														v765 = bic_r(v11, v764);
														v769 = ld_u32(base_on(&v764, 0u64.wrapping_add((v45 as u64))), ix_on(v764, v296), 4);
														v770 = bsl_r(v765, splat(0u32 as u32), v769);
														(v777, v778) = (v770, 1u32);
														'l213: loop {
															v779 = { let v = words1(v777); let l = words1(splat(v778 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															{ let v: R<1> = v779; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
															v782 = cge_r(v734, splat(v778 as u32));
															v783 = bic_r(v11, v782);
															v784 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															v785 = bsl_r(v783, v777, v784);
															v787 = cge_r(v296, splat(v778 as u32));
															v789 = bsl_r(v787, add_r(v777, v785), v777);
															v790 = v778.wrapping_shl(1u32 as u32);
															if ((v790 < 16u32)) {
																(v777, v778) = (v789, v790);
																continue 'l213;
															} else {
																v794 = fla(cx.fp as u64 + 50432, 8);
																v795 = sub_r(v789, v770);
																v797 = { let v = words1(v795); let l = words1(and_r(v297, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v798 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v797, v798), v547), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v802 = fla(cx.fp as u64 + 50436, 8);
																v803 = { let v = words1(v789); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v803, |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																break 'b242;
															}
														}
													} else {
														'b228: {
															if v131 {
																'b245: {
																	if v131 {
																		if ((0u32 < v298)) {
																			(v825, v826) = (0u32, 0u32);
																			'l257: loop {
																				v829 = v45.wrapping_add((((v825 as u64)).wrapping_mul(4u64)));
																				v830 = (((v829 as u64)) as *const u32).read_unaligned();
																				(((v829 as u64)) as *mut u32).write_unaligned(v826);
																				v832 = v826.wrapping_add(v830);
																				if v131 {
																					v845 = v825.wrapping_add(1u32);
																					if v131 {
																						if ((v845 < v298)) {
																							(v825, v826) = (v845, v832);
																							continue 'l257;
																						} else {
																							v834 = v832;
																							break 'b245;
																						}
																					} else {
																						v834 = v832;
																						break 'b245;
																					}
																				} else {
																					v834 = v832;
																					break 'b245;
																				}
																			}
																		} else {
																			v834 = 0u32;
																			break 'b245;
																		}
																	} else {
																		v834 = 0u32;
																		break 'b245;
																	}
																}
																(((v45.wrapping_add((((v298 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v834);
																break 'b228;
															} else {
																break 'b228;
															}
														}
														v809 = fla(cx.fp as u64 + 50432, 8);
														v813 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v297, 4);
														v814 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v813, v814), v547), |j| (((cx.fp as u64 + 50432)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v818 = fla(cx.fp as u64 + 50436, 8);
														v822 = (((v45.wrapping_add((((v298 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v822 as u32), |j| (((cx.fp as u64 + 50436)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b242;
													}
												}
												v774 = fla(cx.fp as u64 + 50432, 8);
												cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 50432), iota(0), 8), &v11, 8);
												break 'b171;
											}
										}
									}
								}
								'b199: {
									v721 = fla(cx.fp as u64 + 47104, 8);
									cpy(at((cx.fp as u64 + 47104), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
									cpy(at((cx.fp as u64 + 46848), iota(0), 8), at((cx.fp as u64 + 47104), iota(0), 8), &v11, 8);
									v726 = and_r(v484, splat(if ((v437 != 4294967295u32)) { u32::MAX } else { 0 }));
									v727 = any(&v726);
									if v727 {
										'b210: {
											if v727 {
												v879 = v119.wrapping_add(32u64);
												v880 = (((v879 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v880)) {
													v857 = 0u32;
													'l222: loop {
														v858 = v437.wrapping_add(v453);
														v859 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
														v860 = add_r(splat(v858 as u32), v859);
														v861 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
														v862 = iddcd5f090e1d6b17(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v726, v180, v861, v472, v857);
														ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v726, v176, v860, v857, v862);
														if v727 {
															v886 = v857.wrapping_add(1u32);
															if v727 {
																v889 = (((v879 as u64)) as *const u32).read_unaligned();
																if ((v886 < v889)) {
																	v857 = v886;
																	continue 'l222;
																} else {
																	break 'b210;
																}
															} else {
																break 'b210;
															}
														} else {
															break 'b210;
														}
													}
												} else {
													break 'b210;
												}
											} else {
												break 'b210;
											}
										}
										v865 = v437.wrapping_add(v453);
										v866 = ld_u32(((cx.fp as u64 + 46336)) as *const u8, iota(0), 8);
										v867 = add_r(splat(v865 as u32), v866);
										v869 = (((v176.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v870 = mul_r(splat(4u32 as u32), v867);
										v874 = add64(splat64(v176 as u64), add64(splat64(v869 as u64), cat_w(v870, R([vdupq_n_u32(0); 1]))));
										v875 = v542;
										{ let i = words1(v870); stj_u32(v726, v875, |j| ((0u64.wrapping_add((v869 as u64)).wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i6b8b3fc668e2a4f4(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v726, v176, v867, v875);
										break 'b199;
									} else {
										break 'b199;
									}
								}
								'b223: {
									v855 = any(&v545);
									if v855 {
										v895 = ld_u32(((cx.fp as u64 + 46848)) as *const u8, iota(0), 8);
										v896 = add_r(splat(v454 as u32), v895);
										v897 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45568)) as *const u32).add(16 * r))));
										v899 = (((v119.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v900 = iddcd5f090e1d6b17(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v545, v180, v897, v472, v899);
										v902 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v896));
										{ let i = words1(v902); stj_u64(v545, v900, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b223;
									} else {
										break 'b223;
									}
								}
								v908 = fla(cx.fp as u64 + 46340, 8);
								v909 = ld_u32(((cx.fp as u64 + 46340)) as *const u8, iota(0), 8);
								v910 = (((cx.fp as u64 + 46340).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v911 = v453.wrapping_add(v910);
								v912 = fla(cx.fp as u64 + 46852, 8);
								v913 = ld_u32(((cx.fp as u64 + 46852)) as *const u8, iota(0), 8);
								v914 = (((cx.fp as u64 + 46852).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
								v915 = v454.wrapping_add(v914);
								v916 = v452.wrapping_add(v101);
								if ((v916 < v236)) {
									(v452, v453, v454) = (v916, v911, v915);
									continue 'l92;
								} else {
									v463 = v915;
									break 'b93;
								}
							}
						} else {
							v463 = 0u32;
							break 'b93;
						}
					}
					'b104: {
						if v131 {
							(((v143 as u64)) as *mut u32).write_unaligned(v463);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b111: {
						v925 = (((v143 as u64)) as *const u32).read_unaligned();
						if ((1u32 < v925)) {
							v929 = 1u32;
							'l110: loop {
								v930 = v929.wrapping_shl(1u32 as u32);
								if ((v930 < v925)) {
									v929 = v930;
									continue 'l110;
								} else {
									v933 = v930;
									break 'b111;
								}
							}
						} else {
							v933 = 1u32;
							break 'b111;
						}
					}
					v939 = 2u32;
					'l116: loop {
						v941 = ((v939 <= v933));
						if v941 {
							'b135: {
								v943 = v939.wrapping_shr(1u32 as u32);
								if ((v943 > 0u32)) {
									v947 = v943;
									'l134: loop {
										v948 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = v100; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v953 = v11;
										'l141: loop {
											'b164: {
												v954 = any(&v953);
												if v954 {
													v956 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
													v959 = clt_r(v956, splat(v933.checked_div(2u32).unwrap_or(0) as u32));
													v960 = and_r(v953, v959);
													v961 = any(&v960);
													if v961 {
														'b193: {
															v964 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v965 = bsl_r(v960, { let w0 = words1(v964); let w1 = words1(splat(v947 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v966 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															v967 = bsl_r(v960, { let w0 = words1(v966); let w1 = words1(splat(v947 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
															v968 = (v947 == v943);
															if v968 {
																v972 = add_r(mul_r(v965, splat(v939 as u32)), v967);
																v978 = v972;
																break 'b193;
															} else {
																v976 = add_r(mul_r(mul_r(v965, splat(2u32 as u32)), splat(v947 as u32)), v967);
																v978 = v976;
																break 'b193;
															}
														}
														'b218: {
															if v968 {
																v983 = sub_r(sub_r(add_r(mul_r(v965, splat(v939 as u32)), splat(v939 as u32)), splat(1u32 as u32)), v967);
																v987 = v983;
																break 'b218;
															} else {
																v985 = add_r(v978, splat(v947 as u32));
																v987 = v985;
																break 'b218;
															}
														}
														'b250: {
															v989 = cge_r(v987, splat(v925 as u32));
															v990 = and_r(v960, v989);
															v991 = bic_r(v960, v990);
															v992 = any(&v991);
															if v992 {
																v995 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v978));
																v997 = add64(splat64(v179 as u64), cat_w(v995, R([vdupq_n_u32(0); 1])));
																v998 = ld_u64((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v991, v995), 1);
																v1000 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v987));
																v1002 = add64(splat64(v179 as u64), cat_w(v1000, R([vdupq_n_u32(0); 1])));
																v1003 = ld_u64((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v991, v1000), 1);
																v1005 = lt64s(v1003, v998);
																v1006 = and_r(v991, v1005);
																v1007 = any(&v1006);
																if v1007 {
																	{ let i = words1(v995); stj_u64(v1006, v1003, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let i = words1(v1000); stj_u64(v1006, v998, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	break 'b250;
																} else {
																	break 'b250;
																}
															} else {
																break 'b250;
															}
														}
														if v961 {
															v1015 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stj_u32(v960, add_r(v1015, splat(v101 as u32)), |j| (((cx.fp as u64 + 50688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v953 = v960;
															continue 'l141;
														} else {
															break 'b164;
														}
													} else {
														break 'b164;
													}
												} else {
													break 'b164;
												}
											}
											v1021 = v947.wrapping_shr(1u32 as u32);
											if ((v1021 > 0u32)) {
												v947 = v1021;
												continue 'l134;
											} else {
												break 'b135;
											}
										}
									}
								} else {
									break 'b135;
								}
							}
							v1026 = v939.wrapping_shl(1u32 as u32);
							v939 = v1026;
							continue 'l116;
						} else {
							(v1028, v1029) = (0u32, 0u32);
							'l128: loop {
								v1031 = ((v1028 < v925));
								if v1031 {
									'b183: {
										v1033 = fla(cx.fp as u64 + 50688, 4);
										{ let v: R<1> = add_r(splat(v1028 as u32), v100); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 50688)) as *mut u32).add(16 * r), v.0[r]); } }
										v1036 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1038 = clt_r(v1036, splat(v925 as u32));
										v1039 = bic_r(v11, v1038);
										v1040 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1042 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v1040));
										v1045 = ld_u64(base_on(&v1038, 0u64.wrapping_add((v179 as u64))), ix_on(v1038, v1042), 1);
										v1046 = bsl_w(v1039, splat64((0i64 as i64) as u64), v1045);
										v1047 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1048 = clt_r(v1047, splat(v925 as u32));
										v1049 = v1048;
										v1050 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1051 = ceq_r(v1050, splat(0u32 as u32));
										v1052 = v1051;
										v1053 = bic_r(v1049, v1052);
										v1054 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 50688)) as *const u32).add(16 * r))));
										v1057 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v1054, splat(1u32 as u32))));
										v1060 = ld_u64(base_on(&v1053, 0u64.wrapping_add((v179 as u64))), ix_on(v1053, v1057), 1);
										v1063 = and_r(v1048, orr_r(v1051, ne64(v1060, v1046)));
										v1064 = fla(cx.fp as u64 + 51456, 8);
										v1065 = v1063;
										v1066 = bic_r(v11, v1065);
										v1067 = bsl_r(v1066, splat(0u32 as u32), splat(1u32 as u32));
										if v299 {
											v1070 = fla(cx.fp as u64 + 55296, 4);
											{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
											(v1075, v1076) = (v1067, 1u32);
											'l153: loop {
												v1077 = { let v = words1(v1075); let l = words1(splat(v1076 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1078 = iota(cx.lid0 % 32);
												v1080 = cge_r(v1078, splat(v1076 as u32));
												v1081 = bic_r(v11, v1080);
												v1082 = bsl_r(v1081, v1075, v1077);
												v1084 = cge_r(v296, splat(v1076 as u32));
												v1086 = bsl_r(v1084, add_r(v1075, v1082), v1075);
												v1087 = v1076.wrapping_shl(1u32 as u32);
												if ((v1087 < 16u32)) {
													(v1075, v1076) = (v1086, v1087);
													continue 'l153;
												} else {
													v1091 = { let v = words1(v1086); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													{ let v: R<1> = v1091; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
													v1093 = fla(cx.fp as u64 + 55040, 8);
													{ let i = words1(iota(0)); stjf_u32(sub_r(v1086, v1067), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1096 = fla(cx.fp as u64 + 55044, 8);
													v1097 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
													v1098 = (((cx.fp as u64 + 55296).wrapping_add(first(&v11) as u64 * 4)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stjf_u32(splat(v1098 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v1100 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													break 'b183;
												}
											}
										} else {
											v1073 = fla(cx.fp as u64 + 55296, 4);
											(v1110, v1111) = (v1067, 1u32);
											'l154: loop {
												v1112 = { let v = words1(v1110); let l = words1(splat(v1111 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v1113 = iota(cx.lid0 % 32);
												v1115 = cge_r(v1113, splat(v1111 as u32));
												v1116 = bic_r(v11, v1115);
												v1117 = bsl_r(v1116, v1110, v1112);
												v1119 = cge_r(v296, splat(v1111 as u32));
												v1121 = bsl_r(v1119, add_r(v1110, v1117), v1110);
												v1122 = v1111.wrapping_shl(1u32 as u32);
												if ((v1122 < 16u32)) {
													(v1110, v1111) = (v1121, v1122);
													continue 'l154;
												} else {
													'b196: {
														{ let v: R<1> = v1121; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 55296)) as *mut u32).add(16 * r), v.0[r]); } }
														v1128 = ceq_r(v296, splat(15u32 as u32));
														v1129 = any(&v1128);
														if v1129 {
															v1133 = add64(splat64(v45 as u64), mul64(cat_w(v297, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v1134 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(v297); stj_u32(v1128, v1134, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															break 'b196;
														} else {
															break 'b196;
														}
													}
													'b251: {
														if ((v298 <= 16u32)) {
															v1142 = clt_r(v296, splat(v298 as u32));
															v1143 = bic_r(v11, v1142);
															v1147 = ld_u32(base_on(&v1142, 0u64.wrapping_add((v45 as u64))), ix_on(v1142, v296), 4);
															v1148 = bsl_r(v1143, splat(0u32 as u32), v1147);
															(v1156, v1157) = (v1148, 1u32);
															'l219: loop {
																v1158 = { let v = words1(v1156); let l = words1(splat(v1157 as u32)); let b = bits(&v11); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v1160 = cge_r(v1113, splat(v1157 as u32));
																v1161 = bic_r(v11, v1160);
																v1162 = bsl_r(v1161, v1156, v1158);
																v1164 = cge_r(v296, splat(v1157 as u32));
																v1166 = bsl_r(v1164, add_r(v1156, v1162), v1156);
																v1167 = v1157.wrapping_shl(1u32 as u32);
																if ((v1167 < 16u32)) {
																	(v1156, v1157) = (v1166, v1167);
																	continue 'l219;
																} else {
																	v1171 = fla(cx.fp as u64 + 55040, 8);
																	v1172 = sub_r(v1166, v1148);
																	v1174 = { let v = words1(v1172); let l = words1(and_r(v297, splat(15u32 as u32))); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	v1175 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
																	{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1174, v1175), v1067), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	v1179 = fla(cx.fp as u64 + 55044, 8);
																	v1180 = { let v = words1(v1166); let l = words1(splat(15u32 as u32)); let b = bits(&v11); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																	{ let i = words1(iota(0)); stjf_u32(v1180, |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																	break 'b251;
																}
															}
														} else {
															'b237: {
																if v131 {
																	'b254: {
																		if v131 {
																			if ((0u32 < v298)) {
																				(v1202, v1203) = (0u32, 0u32);
																				'l260: loop {
																					v1206 = v45.wrapping_add((((v1202 as u64)).wrapping_mul(4u64)));
																					v1207 = (((v1206 as u64)) as *const u32).read_unaligned();
																					(((v1206 as u64)) as *mut u32).write_unaligned(v1203);
																					v1209 = v1203.wrapping_add(v1207);
																					if v131 {
																						v1222 = v1202.wrapping_add(1u32);
																						if v131 {
																							if ((v1222 < v298)) {
																								(v1202, v1203) = (v1222, v1209);
																								continue 'l260;
																							} else {
																								v1211 = v1209;
																								break 'b254;
																							}
																						} else {
																							v1211 = v1209;
																							break 'b254;
																						}
																					} else {
																						v1211 = v1209;
																						break 'b254;
																					}
																				}
																			} else {
																				v1211 = 0u32;
																				break 'b254;
																			}
																		} else {
																			v1211 = 0u32;
																			break 'b254;
																		}
																	}
																	(((v45.wrapping_add((((v298 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v1211);
																	break 'b237;
																} else {
																	break 'b237;
																}
															}
															v1186 = fla(cx.fp as u64 + 55040, 8);
															v1190 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v297, 4);
															v1191 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 55296)) as *const u32).add(16 * r))));
															{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v1190, v1191), v1067), |j| (((cx.fp as u64 + 55040)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v1195 = fla(cx.fp as u64 + 55044, 8);
															v1199 = (((v45.wrapping_add((((v298 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stjf_u32(splat(v1199 as u32), |j| (((cx.fp as u64 + 55044)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b251;
														}
													}
													v1152 = fla(cx.fp as u64 + 55040, 8);
													v1153 = fla(cx.fp as u64 + 56320, 8);
													cpy(at((cx.fp as u64 + 56320), iota(0), 8), at((cx.fp as u64 + 55040), iota(0), 8), &v11, 8);
													break 'b183;
												}
											}
										}
									}
									'b205: {
										v1103 = fla(cx.fp as u64 + 56320, 8);
										v1104 = fla(cx.fp as u64 + 51712, 8);
										cpy(at((cx.fp as u64 + 51712), iota(0), 8), at((cx.fp as u64 + 56320), iota(0), 8), &v11, 8);
										cpy(at((cx.fp as u64 + 51456), iota(0), 8), at((cx.fp as u64 + 51712), iota(0), 8), &v11, 8);
										v1108 = any(&v1065);
										if v1108 {
											v1230 = ld_u32(((cx.fp as u64 + 51456)) as *const u8, iota(0), 8);
											v1233 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(v1029 as u32), v1230)));
											{ let i = words1(v1233); stj_u64(v1065, v1046, |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b205;
										} else {
											break 'b205;
										}
									}
									v1239 = fla(cx.fp as u64 + 51460, 8);
									v1240 = ld_u32(((cx.fp as u64 + 51460)) as *const u8, iota(0), 8);
									v1241 = (((cx.fp as u64 + 51460).wrapping_add(first(&v11) as u64 * 8)) as *const u32).read_unaligned();
									v1242 = v1029.wrapping_add(v1241);
									v1244 = v1028.wrapping_add(v101);
									(v1028, v1029) = (v1244, v1242);
									continue 'l128;
								} else {
									if v131 {
										v1246 = v179.wrapping_add(320u64);
										(((v1246 as u64)) as *mut u64).write_unaligned(((16u32.wrapping_add(8u32.wrapping_mul(v1029)) as u64)));
										v1251 = v179.wrapping_add(328u64);
										(((v1251 as u64)) as *mut u64).write_unaligned(((v1029 as u64)));
										return;
									} else {
										return;
									}
								}
							}
						}
					}
				}
			}
		}
	}
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i064018754c123095(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = iccb25b78200ec62d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i068a0af13fc15e2a(cx: Cx, k: R<1>, a0: u64) -> i32 {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v14: i32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v31: i32;
	let mut v35: u32;
	let mut v32: bool;
	let mut v40: i32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v51: i32;
	'b10: {
		'b5: {
			v0 = k;
			v8 = R([vdupq_n_u32(0); 1]);
			v14 = 0i32;
			v15 = a0.wrapping_add(36u64);
			v16 = (((v15 as u64)) as *const u32).read_unaligned();
			v17 = a0.wrapping_add(32u64);
			v18 = (((v17 as u64)) as *const u32).read_unaligned();
			if ((v16 == v18)) {
				v21 = a0.wrapping_add(24u64);
				v23 = i40a987ea9a5c8abd(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, a0, v21, a0.wrapping_add(28u64));
				(((v17 as u64)) as *mut u32).write_unaligned((words1(v23)[last(&v0)] as u32));
				(((v15 as u64)) as *mut u32).write_unaligned(0u32);
				v26 = (((v17 as u64)) as *const u32).read_unaligned();
				if ((v26 == 0u32)) {
					(v30, v31) = (v8, (-1i64 as i32));
					break 'b5;
				} else {
					v35 = (((v17 as u64)) as *const u32).read_unaligned();
					if ((v35 == 4294967295u32)) {
						v40 = (-2i64 as i32);
						break 'b10;
					} else {
						(v30, v31) = (v0, v14);
						break 'b5;
					}
				}
			} else {
				(v30, v31) = (v0, v14);
				break 'b5;
			}
		}
		v32 = any(&v30);
		if v32 {
			v43 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v44 = (((v15 as u64)) as *const u32).read_unaligned();
			(((v15 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
			v51 = if any(&v30) { ((((v43.wrapping_shr(8u32.wrapping_mul(v44) as u32) & 255u32)) as i32)) } else { v31 };
			v40 = v51;
			break 'b10;
		} else {
			v40 = v31;
			break 'b10;
		}
	}
	return v40;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06d908b18437cfc2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i3b6d8cb8aa8ef176(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `killed_above`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06e69637c7ecef27(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v62: R<1>;
	'b5: {
		v2 = k;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v18 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
			v19 = ie446eaeac58c4082(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v18, a3);
			v21 = ceq_r(v19, R([vdupq_n_u32(0); 1]));
			v22 = and_r(v2, v21);
			v23 = bic_r(v2, v22);
			v24 = any(&v23);
			if v24 {
				(v32, v33, v34, v35) = (v23, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v22);
				'l6: loop {
					'b11: {
						v36 = any(&v32);
						if v36 {
							v44 = clt_r(v33, a1);
							v45 = and_r(v32, v44);
							v46 = any(&v45);
							if v46 {
								v52 = i361ebff64468c843(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v45, add64(a0, mul64(cat_w(v33, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), v18, a2, a3);
								v53 = v52;
								v54 = and_r(v45, v53);
								v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v34);
								v56 = orr_r(v35, v54);
								v57 = bic_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v62 = bsl_r(v57, add_r(v33, splat(1u32 as u32)), v33);
									(v32, v33, v34, v35) = (v57, v62, v55, v56);
									continue 'l6;
								} else {
									(v38, v39) = (v56, v55);
									break 'b11;
								}
							} else {
								(v38, v39) = (v35, v34);
								break 'b11;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b11;
						}
					}
					v40 = bic_r(v23, v38);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v39);
					v28 = v41;
					break 'b5;
				}
			} else {
				v28 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v26 = i193896f104ab52c3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i072a5e70272bd10b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i073d7d56c3866b76(cx: Cx) {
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
	i900c16f45bff73fb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_ours`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i073fc0a6411cee88(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v65: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	'b5: {
		v1 = k;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add64(a2, splat64(324u64 as u64));
			v30 = lda_u32(v29, v1);
			v37 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v1, v39);
			v41 = bic_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				'b8: {
					v48 = lda_u32(v29, v41);
					v55 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v48, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v41);
					v56 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v55, splat(a4 as u32));
					v57 = (a5 == 6u32);
					if v57 {
						v65 = splat(if v57 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v61 = i4afb330f40440f33(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v41, a0, v56);
						v63 = bsl_r(v41, cne_r(v61, splat(a5 as u32)), splat(if v57 { u32::MAX } else { 0 }));
						v65 = v63;
						break 'b8;
					}
				}
				'b11: {
					v66 = v65;
					v67 = bic_r(v41, v66);
					v68 = any(&v67);
					if v68 {
						v70 = lda_u32(v29, v67);
						v77 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v70, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
						v78 = ia873828ba6e702a0(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v67, a0, a1, v77);
						v80 = bsl_r(v67, ceq_r(v78, R([vdupq_n_u32(0); 1])), v65);
						v83 = v80;
						break 'b11;
					} else {
						v83 = v65;
						break 'b11;
					}
				}
				v84 = v83;
				v85 = and_r(v41, v84);
				v86 = orr_r(v40, v85);
				v87 = bic_r(v41, v86);
				v88 = bsl_r(v87, v56, splat(4294967295u32 as u32));
				v46 = v88;
				break 'b5;
			} else {
				v46 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v44 = i82fa3afbb2048890(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3, a4, a5);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i076dcd32b3e8d99f(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i077e047294cb9f89(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = ie7c411aa5b7dac7b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i077fb1a97d34f81d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i2873e5563f47b278(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, splat64(a3 as u64));
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0780e4356237e18f(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u8;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u8;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: u8;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u8;
		v10 = (l64(a0)[first(&v2)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(8u64 as u64));
				v17 = lda_u32(v16, v2);
				v19 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
				v21 = cge_r(v17, v19);
				v22 = and_r(v2, v21);
				v23 = any(&v22);
				if v23 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v22, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					(v33, v34) = (v22, 0u8);
					break 'b6;
				} else {
					(v33, v34) = (v4, v8);
					break 'b6;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = any(&v35);
			if v36 {
				v38 = lda_u64(a0, v35);
				v39 = lda_u32(v16, v35);
				sta_u32(v16, v35, add_r(v39, splat(1u32 as u32)));
				v44 = lda_u8(add64(v38, cat_w(v39, R([vdupq_n_u32(0); 1]))), v35);
				v45 = bsl_r(v35, v44, splat(v34 as u32));
				v27 = v45;
				break 'b5;
			} else {
				v27 = splat(v34 as u32);
				break 'b5;
			}
		} else {
			v25 = i4d0672715c7f1fdb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07baecfd5bc39d7d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v17 = (((a0 as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v28 = fla(cx.fp as u64 + 3840, 32);
	v30 = ceq_r(a2, splat(0u32 as u32));
	v31 = bic_r(v0, v30);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v31, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v42 = fla(cx.fp as u64 + 3860, 32);
	v50 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v50), 1);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v53, a2), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 3864, 32);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `po_waits_on`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07ec1f1bf6023793(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v28: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v132: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v20, v21, v22, v23) = (v4, splat(0u32 as u32), v13, splat(if v16 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = clt_r(v21, splat(v18 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ceq_r(v21, a2);
						v38 = v37;
						v39 = bic_r(v33, v38);
						if a4 {
							v46 = bsl_r(v39, eq64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v21, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v49 = v46;
							break 'b9;
						} else {
							v49 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v50 = orr_r(v37, v49);
						v51 = v50;
						v52 = bic_r(v33, v51);
						v53 = any(&v52);
						if v53 {
							v55 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v52, a0, a1, v21);
							v57 = bsl_r(v52, ceq_r(v55, R([vdupq_n_u32(0); 1])), v50);
							v60 = v57;
							break 'b12;
						} else {
							v60 = v50;
							break 'b12;
						}
					}
					'b17: {
						v61 = v60;
						v62 = and_r(v33, v61);
						v63 = bic_r(v33, v62);
						v64 = bic_r(v63, v22);
						v65 = any(&v64);
						if v65 {
							'b18: {
								v67 = a5;
								v68 = and_r(v64, v67);
								v69 = any(&v68);
								if v69 {
									v77 = ie38cfe7fd1d35617(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v68, a0, a1, v21);
									v79 = eq64(v77, a6);
									v80 = and_r(v68, v79);
									v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v23);
									v82 = orr_r(v22, v80);
									v83 = bic_r(v68, v62);
									v84 = bic_r(v83, v82);
									v85 = orr_r(v62, v84);
									(v88, v89, v90) = (v85, v82, v81);
									break 'b18;
								} else {
									(v88, v89, v90) = (v62, v22, v23);
									break 'b18;
								}
							}
							v91 = bic_r(v64, v88);
							v92 = bic_r(v91, v89);
							v93 = any(&v92);
							if v93 {
								v95 = i47ffe7b05cb43e34(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, a1, v21);
								(v98, v99, v100, v101) = (v92, splat(0u32 as u32), v90, v89);
								'l23: loop {
									v102 = any(&v98);
									if v102 {
										v105 = clt_r(v99, v95);
										v106 = and_r(v98, v105);
										v107 = any(&v106);
										if v107 {
											v110 = fla(cx.fp as u64 + 11008, 8);
											v111 = (words1(v99)[first(&v106)] as u32);
											v112 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, splat64(a0 as u64), splat64(a1 as u64), v21, v111, v110);
											v113 = ceq_r(v112, splat(1u32 as u32));
											v114 = v113;
											v115 = and_r(v106, v114);
											v116 = ld64n((cx.fp as u64 + 11008) as u64);
											v119 = and_r(v113, eq64(v116, a6));
											v120 = and_r(v106, v119);
											v121 = bsl_r(v120, splat(if true { u32::MAX } else { 0 }), v100);
											v122 = orr_r(v101, v120);
											v123 = bic_r(v106, v122);
											v124 = any(&v123);
											if v124 {
												v128 = bsl_r(v123, add_r(v99, splat(1u32 as u32)), v99);
												(v98, v99, v100, v101) = (v123, v128, v121, v122);
												continue 'l23;
											} else {
												(v72, v73) = (v122, v121);
												break 'b17;
											}
										} else {
											(v72, v73) = (v101, v100);
											break 'b17;
										}
									} else {
										(v72, v73) = (v101, v100);
										break 'b17;
									}
								}
							} else {
								(v72, v73) = (v89, v90);
								break 'b17;
							}
						} else {
							(v72, v73) = (v22, v23);
							break 'b17;
						}
					}
					v74 = bic_r(v33, v72);
					v75 = any(&v74);
					if v75 {
						v132 = bsl_r(v74, add_r(v21, splat(1u32 as u32)), v21);
						(v20, v21, v22, v23) = (v74, v132, v72, v73);
						continue 'l1;
					} else {
						(v26, v27) = (v72, v73);
						break 'b6;
					}
				} else {
					(v26, v27) = (v22, v23);
					break 'b6;
				}
			} else {
				(v26, v27) = (v22, v23);
				break 'b6;
			}
		}
		v28 = bic_r(v4, v26);
		return bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v27);
	}
}

