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
pub(super) unsafe fn i4cabda5c97c676b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v196: R<2>;
	let mut v200: u64;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v210: R<1>;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: bool;
	let mut v211: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v244: R<1>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v267: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: u64;
	let mut v271: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v281: R<1>;
	let mut v291: bool;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v305: R<1>;
	let mut v307: u32;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v848: u32;
	let mut v849: R<1>;
	let mut v850: R<2>;
	let mut v852: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v361: bool;
	let mut v859: bool;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v350: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v363: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v861: R<1>;
	let mut v1014: bool;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1016: R<1>;
	let mut v397: u32;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v882: R<1>;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v913: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<2>;
	let mut v922: R<1>;
	let mut v923: R<2>;
	let mut v1024: u32;
	let mut v1025: u32;
	let mut v1026: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v438: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v929: bool;
	let mut v1034: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v892: u32;
	let mut v893: u32;
	let mut v895: R<1>;
	let mut v898: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v999: u32;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1038: R<1>;
	let mut v1039: bool;
	let mut v1071: u32;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<2>;
	let mut v1077: R<2>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v446: u32;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v1042: u32;
	let mut v1043: R<1>;
	let mut v1048: R<1>;
	let mut v1050: R<2>;
	let mut v1054: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v431: R<1>;
	let mut v468: bool;
	let mut v903: R<1>;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v949: R<1>;
	let mut v1060: R<1>;
	let mut v1061: bool;
	let mut v1084: bool;
	let mut v1213: u64;
	let mut v1214: u64;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: bool;
	let mut v1064: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v1086: R<1>;
	let mut v481: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: u32;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v499: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v472: bool;
	let mut v954: u32;
	let mut v955: u32;
	let mut v957: R<1>;
	let mut v960: R<1>;
	let mut v1100: u32;
	let mut v1101: u32;
	let mut v1102: bool;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: bool;
	let mut v508: bool;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v1105: R<1>;
	let mut v1107: R<1>;
	let mut v1110: R<1>;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1128: u32;
	let mut v1129: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1135: R<1>;
	let mut v1143: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: R<2>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v602: R<1>;
	let mut v603: u64;
	let mut v606: R<1>;
	let mut v609: R<1>;
	let mut v970: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v980: R<1>;
	let mut v981: R<2>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v1149: bool;
	let mut v523: u32;
	let mut v524: u32;
	let mut v525: u32;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v985: u32;
	let mut v986: u32;
	let mut v988: R<1>;
	let mut v989: u32;
	let mut v992: R<2>;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v1119: R<1>;
	let mut v1152: R<1>;
	let mut v1153: R<1>;
	let mut v1154: bool;
	let mut v1205: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v530: bool;
	let mut v592: R<1>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v996: R<1>;
	let mut v1157: u32;
	let mut v1158: u32;
	let mut v1159: bool;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v623: u32;
	let mut v624: u64;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v1166: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v588: R<1>;
	let mut v548: u32;
	let mut v549: u64;
	let mut v551: u32;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: u32;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v629: bool;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: R<1>;
	let mut v1171: bool;
	let mut v565: bool;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v1174: u32;
	let mut v1175: R<1>;
	let mut v1180: R<1>;
	let mut v1182: R<2>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1191: R<2>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<2>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v644: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v1198: R<1>;
	let mut v1199: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v573: R<1>;
	let mut v653: R<1>;
	let mut v665: bool;
	let mut v1202: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: bool;
	let mut v675: u32;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: u32;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v693: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v719: u32;
	let mut v720: u32;
	let mut v721: u32;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v726: bool;
	let mut v840: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v836: R<1>;
	let mut v739: u32;
	let mut v740: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v749: u32;
	let mut v750: u64;
	let mut v752: u32;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v759: u32;
	let mut v761: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v775: R<2>;
	let mut v778: R<1>;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v788: R<2>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v823: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v812: R<1>;
	let mut v814: R<1>;
	let mut v832: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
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
				'b15: {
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
					v177 = fla(cx.fp as u64 + 22528, 48);
					v178 = v101.wrapping_add(56u64);
					v179 = (((v178 as u64)) as *const u32).read_unaligned();
					v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
					v181 = v101.wrapping_add(60u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
					v184 = fla(cx.fp as u64 + 24064, 48);
					v186 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
					v187 = bic_r(v150, v186);
					v189 = splat(if ((v183 == v183)) { u32::MAX } else { 0 });
					v190 = bic_r(v150, v189);
					v191 = orr_r(v187, v190);
					v192 = any(&v191);
					if v192 {
						ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, splat64(v180 as u64), splat64(v183 as u64), 5u32, v174, 2u32);
						v196 = fla(cx.fp as u64 + 34816, 48);
						cpyb((cx.fp as u64 + 24064), (cx.fp as u64 + 34816), &v150, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
						v200 = (cx.fp as u64 + 34816);
						cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v200 as u64); 16], &v150, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v150, 48);
				(v205, v206, v207) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l16: loop {
					'b21: {
						v208 = any(&v205);
						if v208 {
							v221 = clt_r(v206, splat(v176 as u32));
							v222 = and_r(v205, v221);
							v223 = any(&v222);
							if v223 {
								'b26: {
									v226 = (words1(v206)[first(&v222)] as u32);
									v227 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172, v174);
									v228 = (v227 != 4294967295u32);
									if v228 {
										v231 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v222, v156, v165, v168, v226, v172);
										v232 = bsl_r(v222, v231, splat(if v228 { u32::MAX } else { 0 }));
										v235 = v232;
										break 'b26;
									} else {
										v235 = splat(if v228 { u32::MAX } else { 0 });
										break 'b26;
									}
								}
								v236 = v235;
								v237 = and_r(v222, v236);
								v239 = bsl_r(v237, add_r(v207, splat(1u32 as u32)), v207);
								v240 = bic_r(v222, v149);
								v241 = any(&v240);
								if v241 {
									v244 = bsl_r(v240, add_r(v206, splat(1u32 as u32)), v206);
									(v205, v206, v207) = (v240, v244, v239);
									continue 'l16;
								} else {
									v210 = v239;
									break 'b21;
								}
							} else {
								v210 = v207;
								break 'b21;
							}
						} else {
							v210 = v207;
							break 'b21;
						}
					}
					'b27: {
						v211 = (((v178 as u64)) as *const u32).read_unaligned();
						v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v211);
						v214 = (((v212.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v215 = cgt_r(v210, splat(0u32 as u32));
						v216 = v215;
						v217 = and_r(v150, v216);
						v218 = any(&v217);
						if v218 {
							v251 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v217, v112, 14u32, cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v214 as u32), v210))), R([vdupq_n_u32(0); 1])));
							v253 = bsl_r(v217, ceq_r(v251, R([vdupq_n_u32(0); 1])), v215);
							v256 = v253;
							break 'b27;
						} else {
							v256 = v215;
							break 'b27;
						}
					}
					v257 = v256;
					v258 = and_r(v150, v257);
					v259 = orr_r(v149, v258);
					v260 = bic_r(v150, v259);
					v261 = any(&v260);
					if v261 {
						'b35: {
							v263 = (((v178 as u64)) as *const u32).read_unaligned();
							v264 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v260, v87, v263);
							v266 = (((v264.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v267 = (v266 != 0u32);
							v268 = splat(if v267 { u32::MAX } else { 0 });
							v269 = and_r(v260, v268);
							v270 = v264.wrapping_add(360u64);
							v271 = (((base_on(&v269, (v270 as u64)) as u64)) as *const u32).read_unaligned();
							v274 = splat(if ((v267 & ((v271 == 0u32)))) { u32::MAX } else { 0 });
							v275 = and_r(v260, v274);
							v276 = any(&v275);
							if v276 {
								(v285, v286, v287, v288, v289, v290) = (v275, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v291 = any(&v285);
										if v291 {
											v299 = clt_r(v286, splat(8u32 as u32));
											v300 = and_r(v285, v299);
											v301 = any(&v300);
											if v301 {
												'b51: {
													v305 = add_r(splat(v174.wrapping_mul(8u32) as u32), v286);
													v307 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v310 = add_r(add_r(splat(v307 as u32), mul_r(splat(128u32 as u32), v305)), splat(8u32 as u32));
													v313 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v300, v310), 1);
													v315 = bsl_r(v300, cne_r(v313, splat(0u32 as u32)), v287);
													v317 = ceq_r(v315, R([vdupq_n_u32(0); 1]));
													v318 = and_r(v300, v317);
													v319 = bic_r(v300, v318);
													v320 = bic_r(v319, v259);
													v321 = any(&v320);
													if v321 {
														v324 = bsl_r(v320, splat(if true { u32::MAX } else { 0 }), v288);
														v325 = add_r(splat(5u32 as u32), v286);
														v329 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v320, v325), 4);
														v330 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v320, v87, v329);
														v332 = lda_u32(add64(v330, splat64(328u64 as u64)), v320);
														v334 = bsl_r(v320, ceq_r(v332, splat(810440018u32 as u32)), v289);
														v335 = v334;
														v336 = and_r(v320, v335);
														v338 = lda_u32(add64(v330, splat64(332u64 as u64)), v336);
														v340 = bsl_r(v336, add_r(v290, v338), v290);
														(v343, v344, v345) = (v324, v334, v340);
														break 'b51;
													} else {
														(v343, v344, v345) = (v288, v289, v290);
														break 'b51;
													}
												}
												v346 = bic_r(v300, v259);
												v347 = any(&v346);
												if v347 {
													v350 = bsl_r(v346, add_r(v286, splat(1u32 as u32)), v286);
													(v285, v286, v287, v288, v289, v290) = (v346, v350, v315, v343, v344, v345);
													continue 'l34;
												} else {
													(v293, v294) = (v345, v343);
													break 'b42;
												}
											} else {
												(v293, v294) = (v290, v288);
												break 'b42;
											}
										} else {
											(v293, v294) = (v290, v288);
											break 'b42;
										}
									}
									v295 = bic_r(v275, v259);
									v296 = any(&v295);
									if v296 {
										(v355, v356, v357, v358, v359, v360) = (v295, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v293);
										'l52: loop {
											'b65: {
												v361 = any(&v355);
												if v361 {
													v369 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v370 = bsl_r(v355, splat(v369 as u32), v357);
													v372 = clt_r(v356, v370);
													v373 = and_r(v355, v372);
													v374 = any(&v373);
													if v374 {
														'b82: {
															v377 = mul_r(splat(8u32 as u32), v356);
															v380 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v377, splat(4u32 as u32))));
															v383 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v373, v380), 1);
															v384 = bsl_r(v373, v383, v358);
															v385 = cne_r(v384, splat(4294967295u32 as u32));
															v386 = v385;
															v387 = and_r(v373, v386);
															v390 = and_r(v385, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v384.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v391 = v390;
															v392 = and_r(v373, v391);
															v393 = any(&v392);
															if v393 {
																v397 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v400 = add_r(add_r(splat(v397 as u32), mul_r(splat(128u32 as u32), v384)), splat(8u32 as u32));
																v403 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v392, v400), 1);
																v405 = bsl_r(v392, cne_r(v403, splat(0u32 as u32)), v390);
																v408 = v405;
																break 'b82;
															} else {
																v408 = v390;
																break 'b82;
															}
														}
														'b104: {
															v409 = v408;
															v410 = and_r(v373, v409);
															v411 = any(&v410);
															if v411 {
																v415 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v377, splat(2u32 as u32))));
																v418 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v410, v415), 1);
																v419 = bsl_r(v410, v418, v359);
																v420 = i9546faa76ff82eff(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v410, v87, v419);
																v422 = bsl_r(v410, add_r(v360, v420), v360);
																(v425, v426) = (v419, v422);
																break 'b104;
															} else {
																(v425, v426) = (v359, v360);
																break 'b104;
															}
														}
														v427 = bic_r(v373, v259);
														v428 = any(&v427);
														if v428 {
															v431 = bsl_r(v427, add_r(v356, splat(1u32 as u32)), v356);
															(v355, v356, v357, v358, v359, v360) = (v427, v431, v370, v384, v425, v426);
															continue 'l52;
														} else {
															v363 = v426;
															break 'b65;
														}
													} else {
														v363 = v360;
														break 'b65;
													}
												} else {
													v363 = v360;
													break 'b65;
												}
											}
											v364 = v294;
											v365 = and_r(v295, v364);
											v366 = any(&v365);
											if v366 {
												(v436, v437) = (v365, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v438 = any(&v436);
														if v438 {
															v450 = clt_r(v437, mul_r(splat(2u32 as u32), v363));
															v451 = and_r(v436, v450);
															v452 = any(&v451);
															if v452 {
																v456 = bsl_r(v451, mul_r(v437, splat(2u32 as u32)), v437);
																v457 = bic_r(v451, v259);
																(v436, v437) = (v457, v456);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v440 = bic_r(v365, v259);
													v442 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v437));
													v444 = add_r(add_r(v442, splat(4u32 as u32)), splat(160u32 as u32));
													v446 = (((base_on(&v440, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v460, v461, v462, v463, v464, v465, v466, v467) = (v440, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v444);
													'l119: loop {
														'b139: {
															v468 = any(&v460);
															if v468 {
																v475 = clt_r(v461, splat(v446 as u32));
																v476 = and_r(v460, v475);
																v477 = any(&v476);
																if v477 {
																	v481 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v483 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), v461));
																	v486 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v483), 1);
																	v487 = bsl_r(v476, v486, v462);
																	v489 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v491 = add_r(splat(v489 as u32), mul_r(splat(4u32 as u32), v487));
																	v494 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v491), 1);
																	v495 = bsl_r(v476, v494, v463);
																	v496 = add_r(v495, splat(24u32 as u32));
																	v499 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v496), 1);
																	(v502, v503, v504, v505, v506, v507) = (v476, splat(1u32 as u32), v464, v465, v466, v467);
																	'l145: loop {
																		'b164: {
																			v508 = any(&v502);
																			if v508 {
																				v518 = clt_r(v503, v499);
																				v519 = and_r(v502, v518);
																				v520 = any(&v519);
																				if v520 {
																					'b187: {
																						v523 = (words1(v461)[first(&v519)] as u32);
																						v524 = (words1(v503)[first(&v519)] as u32);
																						v525 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v156, v165, v174, v523, v524);
																						if ((v525 == 0u32)) {
																							(v535, v536, v537, v538) = (v504, v505, v506, v507);
																							break 'b187;
																						} else {
																							v530 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v156, v165, v174, v523, v524, v525);
																							if ((!v530)) {
																								(v535, v536, v537, v538) = (v504, v505, v506, v507);
																								break 'b187;
																							} else {
																								if v520 {
																									v548 = (((v101.wrapping_add((((5u32.wrapping_add(((v525.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v549 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v519, v87, v548);
																									v551 = (((v549.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v553 = bsl_r(v519, splat(if ((v551 == 810440018u32)) { u32::MAX } else { 0 }), v504);
																									v554 = v553;
																									v555 = and_r(v519, v554);
																									v556 = bic_r(v519, v554);
																									v558 = (((base_on(&v555, (v549.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v560 = bsl_r(v556, splat(0u32 as u32), bsl_r(v555, splat(v558 as u32), v505));
																									(v563, v564) = (v519, splat(16u32 as u32));
																									'l202: loop {
																										'b215: {
																											v565 = any(&v563);
																											if v565 {
																												v577 = clt_r(v564, mul_r(splat(2u32 as u32), v560));
																												v578 = and_r(v563, v577);
																												v579 = any(&v578);
																												if v579 {
																													v583 = bsl_r(v578, mul_r(v564, splat(2u32 as u32)), v564);
																													v584 = bic_r(v578, v259);
																													(v563, v564) = (v584, v583);
																													continue 'l202;
																												} else {
																													break 'b215;
																												}
																											} else {
																												break 'b215;
																											}
																										}
																										v567 = bic_r(v519, v259);
																										v569 = bsl_r(v567, add_r(v506, splat(1u32 as u32)), v506);
																										v573 = bsl_r(v567, add_r(v507, mul_r(splat(4u32 as u32), add_r(v564, v560))), v507);
																										(v535, v536, v537, v538) = (v553, v560, v569, v573);
																										break 'b187;
																									}
																								} else {
																									(v535, v536, v537, v538) = (v504, v505, v506, v507);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v539 = bic_r(v519, v259);
																					v540 = any(&v539);
																					if v540 {
																						v588 = bsl_r(v539, add_r(v503, splat(1u32 as u32)), v503);
																						(v502, v503, v504, v505, v506, v507) = (v539, v588, v535, v536, v537, v538);
																						continue 'l145;
																					} else {
																						(v510, v511, v512, v513) = (v535, v536, v537, v538);
																						break 'b164;
																					}
																				} else {
																					(v510, v511, v512, v513) = (v504, v505, v506, v507);
																					break 'b164;
																				}
																			} else {
																				(v510, v511, v512, v513) = (v504, v505, v506, v507);
																				break 'b164;
																			}
																		}
																		v514 = bic_r(v476, v259);
																		v515 = any(&v514);
																		if v515 {
																			v592 = bsl_r(v514, add_r(v461, splat(1u32 as u32)), v461);
																			(v460, v461, v462, v463, v464, v465, v466, v467) = (v514, v592, v487, v495, v510, v511, v512, v513);
																			continue 'l119;
																		} else {
																			(v470, v471) = (v512, v513);
																			break 'b139;
																		}
																	}
																} else {
																	(v470, v471) = (v466, v467);
																	break 'b139;
																}
															} else {
																(v470, v471) = (v466, v467);
																break 'b139;
															}
														}
														v472 = any(&v440);
														if v472 {
															'b165: {
																v596 = cgt_r(v470, splat(8u32 as u32));
																v597 = and_r(v440, v596);
																v598 = any(&v597);
																if v598 {
																	{ let a = [(v264.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v597); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v603 = v112.wrapping_add(360u64);
																	(((v603 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v606 = orr_r(v259, v597);
																	v609 = v606;
																	break 'b165;
																} else {
																	v609 = v259;
																	break 'b165;
																}
															}
															v610 = bic_r(v440, v609);
															v611 = any(&v610);
															if v611 {
																v614 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v610, v112, 15u32, cat_w(v471, R([vdupq_n_u32(0); 1])));
																v616 = ceq_r(v614, R([vdupq_n_u32(0); 1]));
																v617 = and_r(v610, v616);
																v618 = orr_r(v609, v617);
																v619 = bic_r(v610, v618);
																v620 = any(&v619);
																if v620 {
																	v623 = (((v181 as u64)) as *const u32).read_unaligned();
																	v624 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v619, v87, v623);
																	(v627, v628) = (v619, splat(0u32 as u32));
																	'l200: loop {
																		'b211: {
																			v629 = any(&v627);
																			if v629 {
																				v638 = clt_r(v628, v437);
																				v639 = and_r(v627, v638);
																				v640 = any(&v639);
																				if v640 {
																					v644 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v628));
																					{ let i = words1(v644); stj_u32(v639, splat(0u32 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v648 = bic_r(v639, v618);
																					v649 = any(&v648);
																					if v649 {
																						v653 = bsl_r(v648, add_r(v628, splat(1u32 as u32)), v628);
																						(v627, v628) = (v648, v653);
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
																		(((v624.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v437)[last(&v619)] as u32));
																		{ let i = words1(v442); stj_u32(v619, v470, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v619, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v444);
																		'l218: loop {
																			'b225: {
																				v665 = any(&v656);
																				if v665 {
																					v669 = clt_r(v657, splat(v446 as u32));
																					v670 = and_r(v656, v669);
																					v671 = any(&v670);
																					if v671 {
																						v675 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v677 = add_r(splat(v675 as u32), mul_r(splat(4u32 as u32), v657));
																						v680 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v677), 1);
																						v681 = bsl_r(v670, v680, v658);
																						v683 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v685 = add_r(splat(v683 as u32), mul_r(splat(4u32 as u32), v681));
																						v688 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v685), 1);
																						v689 = bsl_r(v670, v688, v659);
																						v690 = add_r(v689, splat(24u32 as u32));
																						v693 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v670, v690), 1);
																						(v696, v697, v698, v699, v700, v701, v702) = (v670, splat(1u32 as u32), v660, v661, v662, v663, v664);
																						'l226: loop {
																							'b233: {
																								v703 = any(&v696);
																								if v703 {
																									v714 = clt_r(v697, v693);
																									v715 = and_r(v696, v714);
																									v716 = any(&v715);
																									if v716 {
																										'b238: {
																											v719 = (words1(v657)[first(&v715)] as u32);
																											v720 = (words1(v697)[first(&v715)] as u32);
																											v721 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v156, v165, v174, v719, v720);
																											if ((v721 == 0u32)) {
																												(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																												break 'b238;
																											} else {
																												v726 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v156, v165, v174, v719, v720, v721);
																												if ((!v726)) {
																													(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																													break 'b238;
																												} else {
																													if v716 {
																														v739 = v721.wrapping_sub(1u32);
																														v740 = (v739 & 255u32);
																														v741 = bsl_r(v715, v442, v698);
																														v742 = add_r(v741, splat(4u32 as u32));
																														v744 = add_r(v742, mul_r(splat(20u32 as u32), v699));
																														v749 = (((v101.wrapping_add((((5u32.wrapping_add(v740) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																														v750 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v715, v87, v749);
																														v752 = (((v750.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																														v754 = bsl_r(v715, splat(if ((v752 == 810440018u32)) { u32::MAX } else { 0 }), v700);
																														v755 = v754;
																														v756 = and_r(v715, v755);
																														v757 = bic_r(v715, v755);
																														v759 = (((base_on(&v756, (v750.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																														v761 = bsl_r(v757, splat(0u32 as u32), bsl_r(v756, splat(v759 as u32), v701));
																														(v764, v765) = (v715, splat(16u32 as u32));
																														'l245: loop {
																															'b250: {
																																v766 = any(&v764);
																																if v766 {
																																	v795 = clt_r(v765, mul_r(splat(2u32 as u32), v761));
																																	v796 = and_r(v764, v795);
																																	v797 = any(&v796);
																																	if v797 {
																																		v801 = bsl_r(v796, mul_r(v765, splat(2u32 as u32)), v765);
																																		v802 = bic_r(v796, v618);
																																		(v764, v765) = (v802, v801);
																																		continue 'l245;
																																	} else {
																																		break 'b250;
																																	}
																																} else {
																																	break 'b250;
																																}
																															}
																															v768 = bic_r(v715, v618);
																															v769 = add_r(v744, splat(0u32 as u32));
																															{ let i = words1(v769); stj_u32(v768, splat(v740 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v773 = add_r(v744, splat(4u32 as u32));
																															v775 = add64(splat64(v624 as u64), cat_w(v773, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v773); stj_u32(v768, splat(v739.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v778 = add_r(v744, splat(8u32 as u32));
																															{ let i = words1(v778); stj_u32(v768, v765, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v782 = add_r(v744, splat(12u32 as u32));
																															{ let i = words1(v782); stj_u32(v768, v702, |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v786 = add_r(v744, splat(16u32 as u32));
																															v788 = add64(splat64(v624 as u64), cat_w(v786, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v786); stj_u32(v768, add_r(v702, mul_r(splat(4u32 as u32), v765)), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v805, v806) = (v768, splat(0u32 as u32));
																															'l251: loop {
																																'b256: {
																																	v807 = any(&v805);
																																	if v807 {
																																		v817 = clt_r(v806, v765);
																																		v818 = and_r(v805, v817);
																																		v819 = any(&v818);
																																		if v819 {
																																			v823 = add_r(v702, mul_r(splat(4u32 as u32), v806));
																																			{ let i = words1(v823); stj_u32(v818, splat(0u32 as u32), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v827 = bic_r(v818, v618);
																																			v828 = any(&v827);
																																			if v828 {
																																				v832 = bsl_r(v827, add_r(v806, splat(1u32 as u32)), v806);
																																				(v805, v806) = (v827, v832);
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
																																v812 = bsl_r(v768, add_r(v702, mul_r(splat(4u32 as u32), add_r(v765, v761))), v702);
																																v814 = bsl_r(v768, add_r(v699, splat(1u32 as u32)), v699);
																																(v731, v732, v733, v734, v735) = (v741, v814, v754, v761, v812);
																																break 'b238;
																															}
																														}
																													} else {
																														(v731, v732, v733, v734, v735) = (v698, v699, v700, v701, v702);
																														break 'b238;
																													}
																												}
																											}
																										}
																										v736 = bic_r(v715, v618);
																										v737 = any(&v736);
																										if v737 {
																											v836 = bsl_r(v736, add_r(v697, splat(1u32 as u32)), v697);
																											(v696, v697, v698, v699, v700, v701, v702) = (v736, v836, v731, v732, v733, v734, v735);
																											continue 'l226;
																										} else {
																											(v705, v706, v707, v708, v709) = (v731, v732, v733, v734, v735);
																											break 'b233;
																										}
																									} else {
																										(v705, v706, v707, v708, v709) = (v698, v699, v700, v701, v702);
																										break 'b233;
																									}
																								} else {
																									(v705, v706, v707, v708, v709) = (v698, v699, v700, v701, v702);
																									break 'b233;
																								}
																							}
																							v710 = bic_r(v670, v618);
																							v711 = any(&v710);
																							if v711 {
																								v840 = bsl_r(v710, add_r(v657, splat(1u32 as u32)), v657);
																								(v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v710, v840, v681, v689, v705, v706, v707, v708, v709);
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
																			if v620 {
																				(((v270 as u64)) as *mut u32).write_unaligned((words1(v437)[last(&v619)] as u32));
																				v281 = v618;
																				break 'b35;
																			} else {
																				v281 = v618;
																				break 'b35;
																			}
																		}
																	}
																} else {
																	v281 = v618;
																	break 'b35;
																}
															} else {
																v281 = v609;
																break 'b35;
															}
														} else {
															v281 = v259;
															break 'b35;
														}
													}
												}
											} else {
												v281 = v259;
												break 'b35;
											}
										}
									} else {
										v281 = v259;
										break 'b35;
									}
								}
							} else {
								v281 = v259;
								break 'b35;
							}
						}
						v282 = bic_r(v260, v281);
						v283 = any(&v282);
						if v283 {
							'b50: {
								if v283 {
									(v848, v849, v850) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l49: loop {
										(v856, v857, v858) = (v282, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v859 = any(&v856);
												if v859 {
													v870 = clt_r(v857, splat(v176 as u32));
													v871 = and_r(v856, v870);
													v872 = any(&v871);
													if v872 {
														'b84: {
															v875 = i0ab91415733565b6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v871, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v857, v172, v174);
															v876 = cne_r(v875, splat(4294967295u32 as u32));
															v877 = v876;
															v878 = and_r(v871, v877);
															v879 = any(&v878);
															if v879 {
																v882 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v878, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v857, v172);
																v884 = bsl_r(v878, ceq_r(v882, splat(v848 as u32)), v876);
																v887 = v884;
																break 'b84;
															} else {
																v887 = v876;
																break 'b84;
															}
														}
														'b108: {
															v888 = v887;
															v889 = and_r(v871, v888);
															v890 = any(&v889);
															if v890 {
																v892 = (words1(v875)[first(&v889)] as u32);
																v893 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v889, v171, v892);
																v895 = bsl_r(v889, add_r(v858, splat(v893 as u32)), v858);
																v898 = v895;
																break 'b108;
															} else {
																v898 = v858;
																break 'b108;
															}
														}
														v899 = bic_r(v871, v281);
														v900 = any(&v899);
														if v900 {
															v903 = bsl_r(v899, add_r(v857, splat(1u32 as u32)), v857);
															(v856, v857, v858) = (v899, v903, v898);
															continue 'l53;
														} else {
															v861 = v898;
															break 'b68;
														}
													} else {
														v861 = v858;
														break 'b68;
													}
												} else {
													v861 = v858;
													break 'b68;
												}
											}
											'b86: {
												v863 = ceq_r(v861, splat(0u32 as u32));
												v864 = and_r(v282, v863);
												v865 = bic_r(v282, v864);
												v866 = bic_r(v865, v281);
												v867 = any(&v866);
												if v867 {
													v910 = (((v101.wrapping_add((((5u32.wrapping_add(v848) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v911 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, v87, v910);
													v912 = (words1(v861)[first(&v866)] as u32);
													v913 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, splat64(v911 as u64), v912);
													v915 = ceq_r(v913, splat(4294967295u32 as u32));
													v916 = and_r(v866, v915);
													v917 = bic_r(v866, v915);
													v919 = bsl_r(v917, v913, bsl_r(v916, splat(268435455u32 as u32), v849));
													(v925, v926, v927, v928) = (v866, splat(0u32 as u32), v919, v850);
													'l85: loop {
														v929 = any(&v925);
														if v929 {
															v932 = clt_r(v926, splat(v176 as u32));
															v933 = and_r(v925, v932);
															v934 = any(&v933);
															if v934 {
																'b132: {
																	v937 = i0ab91415733565b6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v933, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), v177, splat64(v168 as u64), splat64(v171 as u64), v926, v172, v174);
																	v938 = ceq_r(v937, splat(4294967295u32 as u32));
																	v939 = v938;
																	v940 = bic_r(v933, v939);
																	v941 = any(&v940);
																	if v941 {
																		v944 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v940, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v926, v172);
																		v946 = bsl_r(v940, cne_r(v944, splat(v848 as u32)), v938);
																		v949 = v946;
																		break 'b132;
																	} else {
																		v949 = v938;
																		break 'b132;
																	}
																}
																'b148: {
																	v950 = v949;
																	v951 = bic_r(v933, v950);
																	v952 = any(&v951);
																	if v952 {
																		v954 = (words1(v937)[first(&v951)] as u32);
																		v955 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v951, v171, v954);
																		v957 = bsl_r(v951, splat(if ((v955 == 0u32)) { u32::MAX } else { 0 }), v949);
																		v960 = v957;
																		break 'b148;
																	} else {
																		v960 = v949;
																		break 'b148;
																	}
																}
																'b168: {
																	v961 = v960;
																	v962 = and_r(v933, v961);
																	v963 = bic_r(v933, v962);
																	v964 = bic_r(v963, v281);
																	v965 = any(&v964);
																	if v965 {
																		v970 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v937), splat(3u32 as u32))));
																		{ let i = words1(v970); stj_u32(v964, v927, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v975 = cne_r(v927, splat(268435455u32 as u32));
																		v976 = and_r(v964, v975);
																		v977 = any(&v976);
																		if v977 {
																			v985 = (words1(v937)[first(&v976)] as u32);
																			v986 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v171, v985);
																			v988 = bsl_r(v976, add_r(v927, splat(v986 as u32)), v927);
																			v989 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v976, v171, v985);
																			v992 = bsl_w(v976, add64(v928, splat64(((v989 as u64)) as u64)), v928);
																			(v980, v981) = (v988, v992);
																			break 'b168;
																		} else {
																			(v980, v981) = (v927, v928);
																			break 'b168;
																		}
																	} else {
																		(v980, v981) = (v927, v928);
																		break 'b168;
																	}
																}
																v982 = bic_r(v933, v281);
																v983 = any(&v982);
																if v983 {
																	v996 = bsl_r(v982, add_r(v926, splat(1u32 as u32)), v926);
																	(v925, v926, v927, v928) = (v982, v996, v980, v981);
																	continue 'l85;
																} else {
																	(v922, v923) = (v919, v981);
																	break 'b86;
																}
															} else {
																(v922, v923) = (v919, v928);
																break 'b86;
															}
														} else {
															(v922, v923) = (v919, v928);
															break 'b86;
														}
													}
												} else {
													(v922, v923) = (v849, v850);
													break 'b86;
												}
											}
											if v283 {
												v999 = v848.wrapping_add(1u32);
												if v283 {
													if ((v999 < 8u32)) {
														(v848, v849, v850) = (v999, v922, v923);
														continue 'l49;
													} else {
														v852 = v923;
														break 'b50;
													}
												} else {
													v852 = v923;
													break 'b50;
												}
											} else {
												v852 = v923;
												break 'b50;
											}
										}
									}
								} else {
									v852 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v283 {
								(v1009, v1010, v1011, v1012, v1013) = (v282, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v214 as u32));
								'l62: loop {
									'b81: {
										v1014 = any(&v1009);
										if v1014 {
											v1019 = clt_r(v1010, splat(v176 as u32));
											v1020 = and_r(v1009, v1019);
											v1021 = any(&v1020);
											if v1021 {
												'b101: {
													v1024 = (words1(v1010)[first(&v1020)] as u32);
													v1025 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1020, v156, v165, v168, v1024, v172, v174);
													v1026 = (v1025 == 4294967295u32);
													if v1026 {
														v1034 = splat(if v1026 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v1030 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1020, v156, v165, v168, v1024, v172);
														v1032 = bsl_r(v1020, ceq_r(v1030, R([vdupq_n_u32(0); 1])), splat(if v1026 { u32::MAX } else { 0 }));
														v1034 = v1032;
														break 'b101;
													}
												}
												'b126: {
													v1035 = v1034;
													v1036 = and_r(v1020, v1035);
													v1037 = bic_r(v1020, v1036);
													v1038 = bic_r(v1037, v281);
													v1039 = any(&v1038);
													if v1039 {
														v1042 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1043 = bsl_r(v1038, splat(v1042 as u32), v1011);
														v1048 = bsl_r(v1038, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1043, v1010), splat(3u32 as u32)))), v1012);
														v1050 = add64(splat64(v168 as u64), cat_w(v1048, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1048); stj_u32(v1038, orr_r(splat(1610612736u32 as u32), v1013), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1054 = bsl_r(v1038, add_r(v1013, splat(1u32 as u32)), v1013);
														(v1057, v1058, v1059) = (v1043, v1048, v1054);
														break 'b126;
													} else {
														(v1057, v1058, v1059) = (v1011, v1012, v1013);
														break 'b126;
													}
												}
												v1060 = bic_r(v1020, v281);
												v1061 = any(&v1060);
												if v1061 {
													v1064 = bsl_r(v1060, add_r(v1010, splat(1u32 as u32)), v1010);
													(v1009, v1010, v1011, v1012, v1013) = (v1060, v1064, v1057, v1058, v1059);
													continue 'l62;
												} else {
													v1016 = v1059;
													break 'b81;
												}
											} else {
												v1016 = v1013;
												break 'b81;
											}
										} else {
											v1016 = v1013;
											break 'b81;
										}
									}
									if v283 {
										'b116: {
											(((v264.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1016)[last(&v282)] as u32));
											if v283 {
												(v1071, v1072, v1073, v1074, v1075) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v852);
												'l115: loop {
													(v1081, v1082, v1083) = (v282, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1084 = any(&v1081);
															if v1084 {
																v1095 = clt_r(v1082, splat(v176 as u32));
																v1096 = and_r(v1081, v1095);
																v1097 = any(&v1096);
																if v1097 {
																	'b159: {
																		v1100 = (words1(v1082)[first(&v1096)] as u32);
																		v1101 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1100, v172, v174);
																		v1102 = (v1101 == v1071);
																		if v1102 {
																			v1105 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1096, v156, v165, v168, v1100, v172);
																			v1107 = bsl_r(v1096, ceq_r(v1105, R([vdupq_n_u32(0); 1])), splat(if v1102 { u32::MAX } else { 0 }));
																			v1110 = v1107;
																			break 'b159;
																		} else {
																			v1110 = splat(if v1102 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1111 = v1110;
																	v1112 = and_r(v1096, v1111);
																	v1114 = bsl_r(v1112, add_r(v1083, splat(1u32 as u32)), v1083);
																	v1115 = bic_r(v1096, v281);
																	v1116 = any(&v1115);
																	if v1116 {
																		v1119 = bsl_r(v1115, add_r(v1082, splat(1u32 as u32)), v1082);
																		(v1081, v1082, v1083) = (v1115, v1119, v1114);
																		continue 'l127;
																	} else {
																		v1086 = v1114;
																		break 'b144;
																	}
																} else {
																	v1086 = v1083;
																	break 'b144;
																}
															} else {
																v1086 = v1083;
																break 'b144;
															}
														}
														'b161: {
															v1088 = ceq_r(v1086, splat(0u32 as u32));
															v1089 = and_r(v282, v1088);
															v1090 = bic_r(v282, v1089);
															v1091 = bic_r(v1090, v281);
															v1092 = any(&v1091);
															if v1092 {
																v1126 = (((v101.wrapping_add((((5u32.wrapping_add(v1071) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, v87, v1126);
																v1128 = (words1(v1086)[first(&v1091)] as u32);
																v1129 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1091, splat64(v1127 as u64), v1128);
																v1131 = ceq_r(v1129, splat(4294967295u32 as u32));
																v1132 = and_r(v1091, v1131);
																v1133 = bic_r(v1091, v1131);
																v1135 = bsl_r(v1133, v1129, bsl_r(v1132, splat(268435455u32 as u32), v1072));
																(v1143, v1144, v1145, v1146, v1147, v1148) = (v1091, splat(0u32 as u32), v1073, v1074, v1135, v1075);
																'l160: loop {
																	v1149 = any(&v1143);
																	if v1149 {
																		v1152 = clt_r(v1144, splat(v176 as u32));
																		v1153 = and_r(v1143, v1152);
																		v1154 = any(&v1153);
																		if v1154 {
																			'b201: {
																				v1157 = (words1(v1144)[first(&v1153)] as u32);
																				v1158 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1153, v156, v165, v168, v1157, v172, v174);
																				v1159 = (v1158 != v1071);
																				if v1159 {
																					v1166 = splat(if v1159 { u32::MAX } else { 0 });
																					break 'b201;
																				} else {
																					v1163 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1153, v156, v165, v168, v1157, v172);
																					v1164 = bsl_r(v1153, v1163, splat(if v1159 { u32::MAX } else { 0 }));
																					v1166 = v1164;
																					break 'b201;
																				}
																			}
																			'b212: {
																				v1167 = v1166;
																				v1168 = and_r(v1153, v1167);
																				v1169 = bic_r(v1153, v1168);
																				v1170 = bic_r(v1169, v281);
																				v1171 = any(&v1170);
																				if v1171 {
																					v1174 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1175 = bsl_r(v1170, splat(v1174 as u32), v1145);
																					v1180 = bsl_r(v1170, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1175, v1144), splat(3u32 as u32)))), v1146);
																					v1182 = add64(splat64(v168 as u64), cat_w(v1180, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1180); stj_u32(v1170, orr_r(splat(1610612736u32 as u32), v1147), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1186 = cne_r(v1147, splat(268435455u32 as u32));
																					v1187 = and_r(v1170, v1186);
																					v1189 = bsl_r(v1187, add_r(v1147, splat(1u32 as u32)), v1147);
																					v1191 = bsl_w(v1187, add64(v1148, splat64(1u64 as u64)), v1148);
																					(v1194, v1195, v1196, v1197) = (v1175, v1180, v1189, v1191);
																					break 'b212;
																				} else {
																					(v1194, v1195, v1196, v1197) = (v1145, v1146, v1147, v1148);
																					break 'b212;
																				}
																			}
																			v1198 = bic_r(v1153, v281);
																			v1199 = any(&v1198);
																			if v1199 {
																				v1202 = bsl_r(v1198, add_r(v1144, splat(1u32 as u32)), v1144);
																				(v1143, v1144, v1145, v1146, v1147, v1148) = (v1198, v1202, v1194, v1195, v1196, v1197);
																				continue 'l160;
																			} else {
																				(v1138, v1139, v1140, v1141) = (v1135, v1194, v1195, v1197);
																				break 'b161;
																			}
																		} else {
																			(v1138, v1139, v1140, v1141) = (v1135, v1145, v1146, v1148);
																			break 'b161;
																		}
																	} else {
																		(v1138, v1139, v1140, v1141) = (v1135, v1145, v1146, v1148);
																		break 'b161;
																	}
																}
															} else {
																(v1138, v1139, v1140, v1141) = (v1072, v1073, v1074, v1075);
																break 'b161;
															}
														}
														if v283 {
															v1205 = v1071.wrapping_add(1u32);
															if v283 {
																if ((v1205 < 8u32)) {
																	(v1071, v1072, v1073, v1074, v1075) = (v1205, v1138, v1139, v1140, v1141);
																	continue 'l115;
																} else {
																	v1077 = v1141;
																	break 'b116;
																}
															} else {
																v1077 = v1141;
																break 'b116;
															}
														} else {
															v1077 = v1141;
															break 'b116;
														}
													}
												}
											} else {
												v1077 = v852;
												break 'b116;
											}
										}
										if v283 {
											v1213 = v264.wrapping_add(344u64);
											v1214 = (((v1213 as u64)) as *const u64).read_unaligned();
											(((v1213 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1214 as u64), v1077))[last(&v282)] as u64));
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

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ccf8dbfa5adcada(cx: Cx) {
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
	ie70e117623c7bd2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cfd90d907d7be76(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `member_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d255afe6c0911eb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v86: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i188aea2998c11a4b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i779acf4345e9dbbd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla(cx.fp as u64 + 8448, 352);
				v54 = fla(cx.fp as u64 + 19712, 352);
				i19c46680895d6e21(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla(cx.fp as u64 + 50688, 352);
				cpyb((cx.fp as u64 + 19712), (cx.fp as u64 + 50688), &v50, 352);
				cpyb((cx.fp as u64 + 8448), (cx.fp as u64 + 19712), &v50, 352);
				v59 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d41b77645fc83a3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i0ed98e5fa6da1de1(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d6b80304aa19a4b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25088, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
				v71 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v3);
				v74 = fla(cx.fp as u64 + 28416, 104);
				v75 = (l64(v68)[first(&v3)] as u64);
				v77 = eq64(v68, splat64(v75 as u64));
				v78 = bic_r(v3, v77);
				v79 = (l64(v24)[first(&v3)] as u64);
				v81 = eq64(v24, splat64(v79 as u64));
				v82 = bic_r(v3, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = fla(cx.fp as u64 + 25164, 104);
			v103 = ld_u32(((cx.fp as u64 + 25164)) as *const u8, iota(0), 104);
			v104 = mul_r(splat(2u32 as u32), v103);
			v105 = fla(cx.fp as u64 + 25180, 104);
			v106 = ld_u32(((cx.fp as u64 + 25180)) as *const u8, iota(0), 104);
			v108 = bsl_r(v101, mul_r(v104, v106), splat(0u32 as u32));
			v30 = v108;
			break 'b5;
		} else {
			v28 = i755e65a987aedd7a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `semi_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8245305bef8656(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: R<1>, a4: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v88: R<1>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v102: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v127: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (cx.fp as u64 + 6656);
		v20 = (cx.fp as u64 + 9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64 + 9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64 + 10240);
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v32 = (cx.fp as u64 + 6912);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v32 as u64) as *mut u8, 8); }
		{ let f = [(v32 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v19 as u64) as *mut u8, 8); }
		v35 = (cx.fp as u64 + 7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		{ let f = [(v20 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
		v46 = (cx.fp as u64 + 7424);
		{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v46 as u64) as *mut u8, 8); }
		{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 8); }
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = ica083ea5cfe77d85(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64 + 6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = ica083ea5cfe77d85(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 1])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				(((a4 as u64)) as *mut u32).write_unaligned(v64);
				v66 = (!a2);
				if v66 {
					v88 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v75 = (((v35 as u64)) as *const u32).read_unaligned();
					v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v78 = (((v19 as u64)) as *const u32).read_unaligned();
					v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v81 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v61, a0, splat(v78 as u32), a3, splat(v80 as u32));
					v82 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v61, a0, v75, v77, v81);
					v86 = bsl_r(v61, cne_r(and_r(cne_r(v82, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v88 = v86;
					break 'b6;
				}
			}
			v89 = v88;
			v90 = bic_r(v61, v89);
			v91 = bsl_r(v90, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v91);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b11: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b14: {
				v93 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
				v95 = and_r(v57, v93);
				v96 = and_r(v71, v95);
				v97 = any(&v96);
				if v97 {
					'b15: {
						v102 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v102);
						v104 = (!a2);
						if v104 {
							v127 = splat(if v104 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v113 = (cx.fp as u64 + 7172);
							v114 = (((v113 as u64)) as *const u32).read_unaligned();
							v116 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v117 = (((v55 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v120 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v96, a0, splat(v117 as u32), a3, splat(v119 as u32));
							v121 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v96, a0, v114, v116, v120);
							v125 = bsl_r(v96, cne_r(and_r(cne_r(v121, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v104 { u32::MAX } else { 0 }));
							v127 = v125;
							break 'b15;
						}
					}
					v128 = v127;
					v129 = bic_r(v96, v128);
					v131 = bsl_r(v96, bsl_r(v129, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v132 = orr_r(v69, v96);
					(v107, v108) = (v132, v131);
					break 'b14;
				} else {
					(v107, v108) = (v69, v70);
					break 'b14;
				}
			}
			v109 = bic_r(v71, v107);
			v110 = any(&v109);
			if v110 {
				v136 = orr_r(v93, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v137 = and_r(v109, v136);
				v138 = bsl_r(v137, splat((0i64 as i32) as u32), v108);
				v139 = orr_r(v107, v137);
				v140 = bic_r(v109, v139);
				v141 = any(&v140);
				if v141 {
					v144 = (((v55 as u64)) as *const u32).read_unaligned();
					(((a4 as u64)) as *mut u32).write_unaligned(v144);
					v146 = (((v55 as u64)) as *const u32).read_unaligned();
					v148 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v149 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v140, a0, splat(v146 as u32), a3, splat(v148 as u32));
					v150 = (((v35 as u64)) as *const u32).read_unaligned();
					v151 = a1.wrapping_add(44u64);
					v152 = (((v151 as u64)) as *const u32).read_unaligned();
					v153 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v150, v152, v149);
					v155 = and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1));
					v156 = (cx.fp as u64 + 7172);
					v157 = (((v156 as u64)) as *const u32).read_unaligned();
					v158 = (((v151 as u64)) as *const u32).read_unaligned();
					v159 = ia9123bd24e07fd6a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v140, a0, v157, v158, v149);
					v161 = and_r(cne_r(v159, splat(4294967295u32 as u32)), splat(1));
					v163 = ceq_r(v161, v155);
					v164 = and_r(v140, v163);
					v165 = bsl_r(v164, splat((0i64 as i32) as u32), v138);
					v166 = orr_r(v139, v164);
					v167 = bic_r(v140, v166);
					v169 = cne_r(v161, splat(v52 as u32));
					v170 = bic_r(v167, v169);
					v172 = bsl_r(v167, bsl_r(v170, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v165);
					v100 = v172;
					break 'b11;
				} else {
					v100 = v138;
					break 'b11;
				}
			} else {
				v100 = v108;
				break 'b11;
			}
		} else {
			v100 = v70;
			break 'b11;
		}
	}
	return v100;
}

/// `intern_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d9a63af468002a3(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: bool;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v84: u32;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = any(&v21);
	if v22 {
		if ((a3 == 0u32)) {
			return ;
		} else {
			'b8: {
				v29 = a2.wrapping_add(a3);
				if ((a2 < v29)) {
					v32 = a2;
					'l7: loop {
						v33 = a1.wrapping_add(v32);
						v34 = lda_u64(a0, v2);
						v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
						v37 = add_r(v36, splat(72u32 as u32));
						v40 = and_r(v37, splat(((!7u32)) as u32));
						v41 = lda_u64(a0, v2);
						v44 = lda_u32(add64(v41, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
						v47 = add_r(v40, mul_r(v44, splat((8i64 as i32) as u32)));
						v52 = lda_u64(add64(v34, cat_w(add_r(v47, splat(8u32.wrapping_mul(v32) as u32)), R([vdupq_n_u32(0); 1]))), v2);
						v53 = (l64(v52)[first(&v2)] as u64);
						if9e08649b5a7cb9c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v33, v53);
						v55 = any(&v2);
						if v55 {
							v84 = v32.wrapping_add(1u32);
							if v55 {
								if ((v84 < v29)) {
									v32 = v84;
									continue 'l7;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						} else {
							break 'b8;
						}
					}
				} else {
					break 'b8;
				}
			}
			v57 = a4.wrapping_add(a3);
			v58 = lda_u64(a0, v2);
			v59 = add64(a0, splat64(8u64 as u64));
			v60 = lda_u32(v59, v2);
			v63 = add64(v58, cat_w(add_r(v60, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v63, v2, splat64(((v57 as u64)) as u64));
			v66 = a5.wrapping_add(a6);
			v67 = lda_u64(a0, v2);
			v68 = lda_u32(v59, v2);
			v71 = add64(v67, cat_w(add_r(v68, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v71, v2, splat64(((v66 as u64)) as u64));
			v74 = lda_u64(a0, v2);
			v75 = lda_u32(v59, v2);
			v78 = add64(v74, cat_w(add_r(v75, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v78, v2, splat64(((v29 as u64)) as u64));
			return ;
		}
	} else {
		i9db8667517b8b784(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2, a3, a4, a5, a6);
		return ;
	}
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4db609b5cf03611f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ic635dc5db2702610(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dc1efe882f56684(cx: Cx) {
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
	ib5088d593c3fb5a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4df9e7a4f7514df0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = fla(cx.fp as u64 + 20748, 64);
			v62 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
			v26 = v62;
			break 'b5;
		} else {
			v24 = i7a5228561a924bb7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e45d9e1fabf1809(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e98058fc420929e(cx: Cx) {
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
	ic17ff1b20ecc354a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eb79d60e06e8905(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ec49414372975c0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_first2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ede88c2212788ce(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v19: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v19 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla(cx.fp as u64 + 6400, 352);
			v12 = fla(cx.fp as u64 + 17664, 352);
			ia60bf708d1b15692(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
			v14 = fla(cx.fp as u64 + 59392, 352);
			cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 59392), &v0, 352);
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 17664), &v0, 352);
			v17 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v11);
			v19 = v17;
			break 'b3;
		}
	}
	return v19;
}

