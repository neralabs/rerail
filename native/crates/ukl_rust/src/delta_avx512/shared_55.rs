//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib50037f0df2933fa(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v412: R<1>;
	let mut v413: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v421: bool;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v500: R<2>;
	let mut v501: R<1>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v521: R<2>;
	let mut v522: u64;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v529: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v444: R<1>;
	let mut v551: R<2>;
	let mut v555: R<2>;
	let mut v530: R<2>;
	let mut v532: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v456: R<2>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: u64;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: bool;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v243: bool;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v588: R<2>;
	let mut v592: R<2>;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v477: R<1>;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v665: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v603: bool;
	let mut v668: R<2>;
	let mut v669: u64;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v666: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v693: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: bool;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v282: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v630: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v297: R<2>;
	let mut v301: R<2>;
	let mut v294: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v714: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v351: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v723: R<2>;
	let mut v724: u64;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v731: R<1>;
	let mut v801: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v651: R<1>;
	let mut v738: R<2>;
	let mut v742: R<2>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v808: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v753: R<1>;
	let mut v816: R<2>;
	let mut v817: u64;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v825: R<2>;
	let mut v829: R<2>;
	let mut v837: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v763: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v852: bool;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: bool;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v1000: R<1>;
	let mut v1001: u32;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: u64;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v1005: bool;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v874: R<2>;
	let mut v878: R<2>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v784: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v888: u32;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: bool;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v892: bool;
	let mut v1026: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v897: R<1>;
	let mut v898: R<1>;
	let mut v1035: R<2>;
	let mut v1036: u64;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: bool;
	let mut v1043: R<1>;
	let mut v913: R<1>;
	let mut v1050: R<2>;
	let mut v1054: R<2>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: bool;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: bool;
	let mut v1067: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v931: R<1>;
	let mut v1072: R<2>;
	let mut v1073: u64;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: bool;
	let mut v1080: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1070: bool;
	let mut v936: R<2>;
	let mut v937: u64;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v944: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: bool;
	let mut v1084: R<2>;
	let mut v1088: R<2>;
	let mut v1081: R<1>;
	let mut v1094: R<1>;
	let mut v1096: R<1>;
	let mut v1099: R<1>;
	let mut v949: R<2>;
	let mut v953: R<2>;
	let mut v946: R<1>;
	let mut v959: R<1>;
	let mut v961: R<1>;
	let mut v964: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1109: R<1>;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v1110: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v1130: u32;
	let mut v995: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (l64(a0)[first(&v3) & 15] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3) & 15] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = i66332c11ea42863d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = ib16c16d3017c87b5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = i26f3e75f9c704aff(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = i0d14090680d7d68b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v14 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
							v145 = ceq_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v136, v145);
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b33: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = v145;
										v162 = bic_r(v156, v161);
										v163 = any(&v162);
										if v163 {
											'b47: {
												v180 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v181 = (l64(a0)[first(&v162) & 15] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, a0, v144);
													v189 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, v181, v144);
													v193 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												}
											}
											v197 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v198 = bsl_r(v162, v197, splat(0u32 as u32));
											v166 = v198;
											break 'b33;
										} else {
											v166 = splat(0u32 as u32);
											break 'b33;
										}
									} else {
										v166 = splat(v14 as u32);
										break 'b33;
									}
								}
								'b48: {
									v167 = bsl_r(v157, splat(0u32 as u32), v166);
									v168 = lda_u64(v43, v151);
									v169 = i26f3e75f9c704aff(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v217 = v214;
										break 'b48;
									} else {
										v217 = v175;
										break 'b48;
									}
								}
								'b60: {
									v218 = fla((cx.fp as u64).wrapping_add(12544), 368);
									v219 = fla((cx.fp as u64).wrapping_add(24320), 368);
									v220 = (l64(a0)[first(&v151) & 15] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										ibb5e85455bd938a2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, a1, v51, v95);
										v227 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										i12a2b8907a90bf25(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v220, a1, v51, v95);
										v231 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v151, 368);
								ibde1a6ca83efa458(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, v218, v51, v169);
								v236 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v218);
								(v238, v239, v240, v241, v242) = (v151, v236, v150, splat(0u32 as u32), v149);
								'l66: loop {
									'b83: {
										v243 = any(&v238);
										if v243 {
											v252 = cne_r(v239, splat(4294967295u32 as u32));
											v253 = and_r(v238, v252);
											v254 = any(&v253);
											if v254 {
												'b99: {
													v257 = and_r(v253, v155);
													v258 = any(&v257);
													if v258 {
														'b110: {
															v261 = cge_r(v239, v167);
															v262 = v261;
															v263 = bic_r(v257, v262);
															v264 = any(&v263);
															if v264 {
																'b121: {
																	v274 = i93e3afbe4ca11029(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v263, a0, v144, v239);
																	v275 = cne_r(v274, splat(4294967295u32 as u32));
																	v276 = v275;
																	v277 = and_r(v263, v276);
																	v278 = any(&v277);
																	if v278 {
																		'b130: {
																			v284 = fla((cx.fp as u64).wrapping_add(43776), 80);
																			v285 = (l64(a0)[first(&v277) & 15] as u64);
																			v287 = eq64(a0, splat64(v285 as u64));
																			v288 = bic_r(v277, v287);
																			v289 = any(&v288);
																			if v289 {
																				if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, a0, v274);
																				v297 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			} else {
																				i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, v285, v274);
																				v301 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			}
																		}
																		v304 = i97d7ada345fe7286(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, a0, v144, v274, v284, v239);
																		v305 = bsl_r(v277, v304, v275);
																		v292 = v305;
																		break 'b121;
																	} else {
																		v292 = v275;
																		break 'b121;
																	}
																}
																v294 = bsl_r(v263, ceq_r(v292, R([vdupq_n_u32(0); 1])), v261);
																v281 = v294;
																break 'b110;
															} else {
																v281 = v261;
																break 'b110;
															}
														}
														v282 = bsl_r(v257, v281, v136);
														v267 = v282;
														break 'b99;
													} else {
														v267 = v136;
														break 'b99;
													}
												}
												'b124: {
													v268 = v267;
													v269 = and_r(v253, v268);
													v270 = bic_r(v253, v269);
													v271 = bic_r(v270, v240);
													v272 = any(&v271);
													if v272 {
														v307 = i07d381c06d2d81c1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v271, a0, a1, v51, v95, v239);
														v309 = ceq_r(v307, R([vdupq_n_u32(0); 1]));
														v310 = and_r(v271, v309);
														v311 = orr_r(v269, v310);
														v312 = bic_r(v271, v311);
														v313 = bic_r(v312, v240);
														v314 = any(&v313);
														if v314 {
															'b140: {
																v323 = cne_r(v169, splat(4294967295u32 as u32));
																v324 = v323;
																v325 = and_r(v313, v324);
																v326 = any(&v325);
																if v326 {
																	v329 = lda_u64(v43, v325);
																	v330 = i5599ce261a8106b9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v325, a0, v329, v97, v51, v169, v95, v239, v217);
																	v332 = bsl_r(v325, ceq_r(v330, R([vdupq_n_u32(0); 1])), v323);
																	v335 = v332;
																	break 'b140;
																} else {
																	v335 = v323;
																	break 'b140;
																}
															}
															v336 = v335;
															v337 = and_r(v313, v336);
															v338 = orr_r(v311, v337);
															v339 = bic_r(v313, v338);
															v340 = bic_r(v339, v240);
															v341 = any(&v340);
															if v341 {
																v343 = ib11983535d72b011(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v340, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
																v344 = bsl_r(v340, v343, v241);
																if a2 {
																	v347 = bsl_r(v340, v343, v242);
																	v348 = orr_r(v240, v340);
																	(v317, v318, v319) = (v348, v344, v347);
																	break 'b124;
																} else {
																	(v317, v318, v319) = (v240, v344, v242);
																	break 'b124;
																}
															} else {
																(v317, v318, v319) = (v240, v241, v242);
																break 'b124;
															}
														} else {
															(v317, v318, v319) = (v240, v241, v242);
															break 'b124;
														}
													} else {
														(v317, v318, v319) = (v240, v241, v242);
														break 'b124;
													}
												}
												v320 = bic_r(v253, v317);
												v321 = any(&v320);
												if v321 {
													v351 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v320, v218);
													(v238, v239, v240, v241, v242) = (v320, v351, v317, v318, v319);
													continue 'l66;
												} else {
													(v245, v246, v247) = (v317, v318, v319);
													break 'b83;
												}
											} else {
												(v245, v246, v247) = (v240, v241, v242);
												break 'b83;
											}
										} else {
											(v245, v246, v247) = (v240, v241, v242);
											break 'b83;
										}
									}
									v248 = bic_r(v151, v245);
									v249 = any(&v248);
									if v249 {
										'b113: {
											v355 = cne_r(v169, splat(4294967295u32 as u32));
											v356 = and_r(v248, v355);
											v357 = bic_r(v248, v355);
											v358 = any(&v356);
											if v358 {
												v361 = i0d14090680d7d68b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v356, a0, a1, v169, a2, a3, a4, v246);
												v364 = v361;
												break 'b113;
											} else {
												v364 = splat(v14 as u32);
												break 'b113;
											}
										}
										v366 = bsl_r(v248, bsl_r(v357, v246, v364), v247);
										v367 = orr_r(v245, v248);
										(v105, v106, v107) = (v367, v366, v246);
										break 'b10;
									} else {
										(v105, v106, v107) = (v245, v247, v246);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v369 = lda_u64(v43, v108);
						v370 = add64(a0, splat64(208u64 as u64));
						v371 = if4976e744c3f9ba0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v369, v370, v51);
						v373 = cne_r(v371, splat(4294967295u32 as u32));
						v374 = and_r(v108, v373);
						v375 = any(&v374);
						if v375 {
							v378 = fla((cx.fp as u64).wrapping_add(37376), 56);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v370), &v374, 56);
							v380 = fla((cx.fp as u64).wrapping_add(37384), 56);
							v381 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v386 = lda_u32(add64(v381, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v371)), R([vdupq_n_u32(0); 1]))), v374);
							v387 = i45a127792d933bd7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v374, v370, v371);
							v389 = cge_r(v386, v387);
							v390 = and_r(v374, v389);
							v391 = bsl_r(v390, splat(0u32 as u32), v106);
							v392 = orr_r(v105, v390);
							v393 = bic_r(v374, v392);
							v394 = any(&v393);
							if v394 {
								v403 = fla((cx.fp as u64).wrapping_add(43008), 56);
								cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), l64(v370), &v393, 56);
								v405 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
								v406 = fla((cx.fp as u64).wrapping_add(43040), 56);
								v407 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
								v412 = lda_u32(add64(v405, mul64(cat_w(add_r(v407, v371), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v393);
								v413 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v393, a0, v412);
								(v416, v417, v418, v419, v420) = (v393, v386, v392, v107, v391);
								'l28: loop {
									'b44: {
										v421 = any(&v416);
										if v421 {
											v431 = clt_r(v417, v387);
											v432 = and_r(v416, v431);
											v433 = any(&v432);
											if v433 {
												'b56: {
													v436 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v432, a0);
													v438 = ne64(v436, splat64(0u64 as u64));
													v439 = and_r(v432, v438);
													v440 = any(&v439);
													if v440 {
														{ let a = l64(add64(v436, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v439); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v447 = i71a78ed90d9afcd5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v432, a0, a1, v413, v417);
													v449 = ceq_r(v447, R([vdupq_n_u32(0); 1]));
													v450 = and_r(v432, v449);
													v451 = bic_r(v432, v450);
													v452 = bic_r(v451, v418);
													v453 = any(&v452);
													if v453 {
														v456 = lda_u64(add64(v413, splat64(600u64 as u64)), v452);
														v462 = lda_u32(add64(v413, add64(v456, cat_w(mul_r(splat(4u32 as u32), v417), R([vdupq_n_u32(0); 1])))), v452);
														v463 = ib11983535d72b011(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v452, a0, a1, v417, v462, a3, a4, v419);
														v464 = bsl_r(v452, v463, v419);
														if a2 {
															v473 = bsl_r(v452, v463, v420);
															v474 = orr_r(v418, v452);
															(v467, v468, v469) = (v474, v464, v473);
															break 'b69;
														} else {
															(v467, v468, v469) = (v418, v464, v420);
															break 'b69;
														}
													} else {
														(v467, v468, v469) = (v418, v419, v420);
														break 'b69;
													}
												}
												v470 = bic_r(v432, v467);
												v471 = any(&v470);
												if v471 {
													v477 = add_r(v417, splat(1u32 as u32));
													(v416, v417, v418, v419, v420) = (v470, v477, v467, v468, v469);
													continue 'l28;
												} else {
													(v423, v424, v425) = (v467, v468, v469);
													break 'b44;
												}
											} else {
												(v423, v424, v425) = (v418, v419, v420);
												break 'b44;
											}
										} else {
											(v423, v424, v425) = (v418, v419, v420);
											break 'b44;
										}
									}
									v426 = bic_r(v393, v423);
									v427 = bsl_r(v426, v424, v425);
									v428 = orr_r(v423, v426);
									(v397, v398, v399) = (v428, v427, v424);
									break 'b25;
								}
							} else {
								(v397, v398, v399) = (v392, v391, v107);
								break 'b25;
							}
						} else {
							(v397, v398, v399) = (v105, v106, v107);
							break 'b25;
						}
					}
					v400 = bic_r(v108, v397);
					v401 = any(&v400);
					if v401 {
						v480 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v370), &v400, 56);
						v482 = fla((cx.fp as u64).wrapping_add(37416), 56);
						v483 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v484 = cle_r(v483, splat(1u32 as u32));
						v485 = v484;
						v486 = bic_r(v400, v485);
						v487 = fla((cx.fp as u64).wrapping_add(37420), 56);
						v488 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v492 = ceq_r(orr_r(v484, ceq_r(v488, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v493 = and_r(v400, v492);
						v494 = bsl_r(v493, splat(0u32 as u32), v398);
						v495 = orr_r(v397, v493);
						v496 = bic_r(v400, v495);
						v497 = any(&v496);
						if v497 {
							'b53: {
								v500 = lda_u64(v43, v496);
								v501 = mul_r(splat(8u32 as u32), v51);
								v507 = lda_u32(add64(v500, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v501, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v496);
								v508 = lda_u64(v43, v496);
								v514 = lda_u32(add64(v508, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v501, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v496);
								v515 = ceq_r(v507, splat(4294967295u32 as u32));
								v516 = v515;
								v517 = bic_r(v496, v516);
								v518 = any(&v517);
								if v518 {
									'b57: {
										v521 = fla((cx.fp as u64).wrapping_add(43264), 80);
										v522 = (l64(a0)[first(&v517) & 15] as u64);
										v524 = eq64(a0, splat64(v522 as u64));
										v525 = bic_r(v517, v524);
										v526 = any(&v525);
										if v526 {
											if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v517, a0, v507);
											v551 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v517, 80);
											break 'b57;
										} else {
											i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v517, v522, v507);
											v555 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v517, 80);
											break 'b57;
										}
									}
									v559 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v560 = bsl_r(v517, v559, splat(0u32 as u32));
									v529 = v560;
									break 'b53;
								} else {
									v529 = splat(0u32 as u32);
									break 'b53;
								}
							}
							'b65: {
								v530 = lda_u64(v45, v496);
								v532 = lda_u32(add64(v530, v64), v496);
								v536 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v532.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v537 = bic_r(v496, v536);
								v539 = bsl_r(v537, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v540 = i17a5727c39682655(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, a0);
								v541 = v539;
								v542 = iab00ba0c7892cf6c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, v370, v541, v540);
								v543 = sub_r(R([vdupq_n_u32(0); 1]), v541);
								v544 = iab00ba0c7892cf6c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, v370, v543, v540);
								v546 = ceq_r(v514, splat(4294967295u32 as u32));
								v547 = and_r(v496, v546);
								v548 = any(&v547);
								if v548 {
									v564 = orr_r(v515, ceq_r(v544, R([vdupq_n_u32(0); 1])));
									v565 = and_r(v547, v564);
									v566 = bsl_r(v565, splat(0u32 as u32), v494);
									v567 = orr_r(v495, v565);
									v568 = bic_r(v547, v567);
									v569 = any(&v568);
									if v569 {
										'b78: {
											v578 = fla((cx.fp as u64).wrapping_add(12800), 368);
											v579 = fla((cx.fp as u64).wrapping_add(24576), 368);
											v580 = (l64(a0)[first(&v568) & 15] as u64);
											v582 = eq64(a0, splat64(v580 as u64));
											v583 = bic_r(v568, v582);
											v584 = any(&v583);
											if v584 {
												ic4804b76b7f99a98(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, a0, v507);
												v588 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											} else {
												ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, v580, v507);
												v592 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v568, 368);
										v596 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, v578);
										(v598, v599, v600, v601, v602) = (v568, v596, v567, v399, v566);
										'l84: loop {
											'b104: {
												v603 = any(&v598);
												if v603 {
													v613 = cne_r(v599, splat(4294967295u32 as u32));
													v614 = and_r(v598, v613);
													v615 = any(&v614);
													if v615 {
														'b125: {
															v618 = i07d381c06d2d81c1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v614, a0, a1, v51, v507, v599);
															v619 = ceq_r(v618, R([vdupq_n_u32(0); 1]));
															v620 = v619;
															v621 = bic_r(v614, v620);
															v622 = any(&v621);
															if v622 {
																v625 = iff9858970718b676(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v621, a0, a1, v51, v599, (-1i64 as i32));
																v627 = bsl_r(v621, ceq_r(v625, R([vdupq_n_u32(0); 1])), v619);
																v630 = v627;
																break 'b125;
															} else {
																v630 = v619;
																break 'b125;
															}
														}
														'b143: {
															v631 = v630;
															v632 = and_r(v614, v631);
															v633 = bic_r(v614, v632);
															v634 = bic_r(v633, v600);
															v635 = any(&v634);
															if v635 {
																v637 = ib11983535d72b011(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v634, a0, a1, v599, v543, a3, a4, v601);
																v638 = bsl_r(v634, v637, v601);
																if a2 {
																	v647 = bsl_r(v634, v637, v602);
																	v648 = orr_r(v600, v634);
																	(v641, v642, v643) = (v648, v638, v647);
																	break 'b143;
																} else {
																	(v641, v642, v643) = (v600, v638, v602);
																	break 'b143;
																}
															} else {
																(v641, v642, v643) = (v600, v601, v602);
																break 'b143;
															}
														}
														v644 = bic_r(v614, v641);
														v645 = any(&v644);
														if v645 {
															v651 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v644, v578);
															(v598, v599, v600, v601, v602) = (v644, v651, v641, v642, v643);
															continue 'l84;
														} else {
															(v605, v606, v607) = (v641, v642, v643);
															break 'b104;
														}
													} else {
														(v605, v606, v607) = (v600, v601, v602);
														break 'b104;
													}
												} else {
													(v605, v606, v607) = (v600, v601, v602);
													break 'b104;
												}
											}
											v608 = bic_r(v568, v605);
											v609 = bsl_r(v608, v606, v607);
											v610 = orr_r(v605, v608);
											(v572, v573, v574) = (v610, v606, v609);
											break 'b65;
										}
									} else {
										(v572, v573, v574) = (v567, v399, v566);
										break 'b65;
									}
								} else {
									(v572, v573, v574) = (v495, v399, v494);
									break 'b65;
								}
							}
							v575 = bic_r(v496, v572);
							v576 = any(&v575);
							if v576 {
								'b87: {
									v654 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v575, a0);
									v655 = v542;
									v656 = and_r(v575, v655);
									v657 = bic_r(v575, v655);
									v658 = any(&v656);
									if v658 {
										v661 = bic_r(v656, v546);
										v662 = any(&v661);
										if v662 {
											'b105: {
												v668 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v669 = (l64(a0)[first(&v661) & 15] as u64);
												v671 = eq64(a0, splat64(v669 as u64));
												v672 = bic_r(v661, v671);
												v673 = any(&v672);
												if v673 {
													if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v661, a0, v514);
													v677 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v661, 80);
													break 'b105;
												} else {
													i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v661, v669, v514);
													v681 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v661, 80);
													break 'b105;
												}
											}
											v685 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v686 = bsl_r(v661, v685, splat(0u32 as u32));
											v665 = v686;
											break 'b87;
										} else {
											v665 = splat(0u32 as u32);
											break 'b87;
										}
									} else {
										v665 = splat(v14 as u32);
										break 'b87;
									}
								}
								v666 = bsl_r(v657, v529, v665);
								(v688, v689, v690, v691, v692) = (v575, v529, v572, v573, v574);
								'l96: loop {
									'b118: {
										v693 = any(&v688);
										if v693 {
											v702 = clt_r(v689, v666);
											v703 = and_r(v688, v702);
											v704 = any(&v703);
											if v704 {
												'b137: {
													v708 = ne64(v654, splat64(0u64 as u64));
													v709 = and_r(v703, v708);
													v710 = any(&v709);
													if v710 {
														{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v709); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b137;
													} else {
														break 'b137;
													}
												}
												'b153: {
													v717 = i93e3afbe4ca11029(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v703, a0, v514, v689);
													v718 = cne_r(v717, splat(4294967295u32 as u32));
													v719 = v718;
													v720 = and_r(v703, v719);
													v721 = any(&v720);
													if v721 {
														'b158: {
															v723 = fla((cx.fp as u64).wrapping_add(43776), 80);
															v724 = (l64(a0)[first(&v720) & 15] as u64);
															v726 = eq64(a0, splat64(v724 as u64));
															v727 = bic_r(v720, v726);
															v728 = any(&v727);
															if v728 {
																if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, a0, v717);
																v738 = fla((cx.fp as u64).wrapping_add(55808), 80);
																cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															} else {
																i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, v724, v717);
																v742 = fla((cx.fp as u64).wrapping_add(55808), 80);
																cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															}
														}
														v745 = i97d7ada345fe7286(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, a0, v514, v717, v723, v689);
														v746 = bsl_r(v720, v745, v718);
														v731 = v746;
														break 'b153;
													} else {
														v731 = v718;
														break 'b153;
													}
												}
												'b164: {
													v732 = ceq_r(v731, R([vdupq_n_u32(0); 1]));
													v733 = v732;
													v734 = bic_r(v703, v733);
													v735 = any(&v734);
													if v735 {
														v748 = i07d381c06d2d81c1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v734, a0, a1, v51, v514, v689);
														v750 = bsl_r(v734, ceq_r(v748, R([vdupq_n_u32(0); 1])), v732);
														v753 = v750;
														break 'b164;
													} else {
														v753 = v732;
														break 'b164;
													}
												}
												'b174: {
													v754 = v753;
													v755 = bic_r(v703, v754);
													v756 = any(&v755);
													if v756 {
														v758 = iff9858970718b676(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v755, a0, a1, v51, v689, (1i64 as i32));
														v760 = bsl_r(v755, ceq_r(v758, R([vdupq_n_u32(0); 1])), v753);
														v763 = v760;
														break 'b174;
													} else {
														v763 = v753;
														break 'b174;
													}
												}
												'b187: {
													v764 = v763;
													v765 = and_r(v703, v764);
													v766 = bic_r(v703, v765);
													v767 = bic_r(v766, v690);
													v768 = any(&v767);
													if v768 {
														v770 = ib11983535d72b011(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v767, a0, a1, v689, v541, a3, a4, v691);
														v771 = bsl_r(v767, v770, v691);
														if a2 {
															v780 = bsl_r(v767, v770, v692);
															v781 = orr_r(v690, v767);
															(v774, v775, v776) = (v781, v771, v780);
															break 'b187;
														} else {
															(v774, v775, v776) = (v690, v771, v692);
															break 'b187;
														}
													} else {
														(v774, v775, v776) = (v690, v691, v692);
														break 'b187;
													}
												}
												v777 = bic_r(v703, v774);
												v778 = any(&v777);
												if v778 {
													v784 = add_r(v689, splat(1u32 as u32));
													(v688, v689, v690, v691, v692) = (v777, v784, v774, v775, v776);
													continue 'l96;
												} else {
													(v695, v696, v697) = (v774, v775, v776);
													break 'b118;
												}
											} else {
												(v695, v696, v697) = (v690, v691, v692);
												break 'b118;
											}
										} else {
											(v695, v696, v697) = (v690, v691, v692);
											break 'b118;
										}
									}
									v698 = bic_r(v575, v695);
									v699 = any(&v698);
									if v699 {
										v789 = orr_r(v515, ceq_r(v544, R([vdupq_n_u32(0); 1])));
										v790 = and_r(v698, v789);
										v791 = bsl_r(v790, v696, v697);
										v792 = orr_r(v695, v790);
										v793 = bic_r(v698, v792);
										v794 = any(&v793);
										if v794 {
											(v799, v800) = (v793, v514);
											'l146: loop {
												'b163: {
													v801 = any(&v799);
													if v801 {
														v808 = cne_r(v800, splat(4294967295u32 as u32));
														v811 = and_r(v808, cne_r(v800, v507));
														v812 = and_r(v799, v811);
														v813 = any(&v812);
														if v813 {
															'b171: {
																v816 = fla((cx.fp as u64).wrapping_add(13312), 80);
																v817 = (l64(a0)[first(&v812) & 15] as u64);
																v819 = eq64(a0, splat64(v817 as u64));
																v820 = bic_r(v812, v819);
																v821 = any(&v820);
																if v821 {
																	if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v812, a0, v800);
																	v825 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v812, 80);
																	break 'b171;
																} else {
																	i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v812, v817, v800);
																	v829 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v812, 80);
																	break 'b171;
																}
															}
															v833 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v834 = bsl_r(v812, v833, v800);
															v835 = bic_r(v812, v792);
															(v799, v800) = (v835, v834);
															continue 'l146;
														} else {
															break 'b163;
														}
													} else {
														break 'b163;
													}
												}
												'b173: {
													v804 = ceq_r(v800, v507);
													v805 = and_r(v793, v804);
													v806 = any(&v805);
													if v806 {
														v837 = bsl_r(v805, v514, v800);
														(v846, v847, v848, v849, v850, v851) = (v805, v837, splat(v14 as u32), v792, v696, v791);
														'l172: loop {
															'b183: {
																v852 = any(&v846);
																if v852 {
																	v859 = cne_r(v847, v507);
																	v860 = and_r(v846, v859);
																	v861 = any(&v860);
																	if v861 {
																		'b194: {
																			v864 = fla((cx.fp as u64).wrapping_add(13312), 80);
																			v865 = fla((cx.fp as u64).wrapping_add(15872), 80);
																			v866 = (l64(a0)[first(&v860) & 15] as u64);
																			v868 = eq64(a0, splat64(v866 as u64));
																			v869 = bic_r(v860, v868);
																			v870 = any(&v869);
																			if v870 {
																				if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, a0, v847);
																				v874 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			} else {
																				i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, v866, v847);
																				v878 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v860, 80);
																		v883 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v884 = bsl_r(v860, v883, v848);
																		v885 = i38850196adb9f787(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, v864);
																		(v887, v888, v889, v890, v891) = (v860, 0u32, v849, v850, v851);
																		'l198: loop {
																			'b206: {
																				v892 = any(&v887);
																				if v892 {
																					v901 = clt_r(splat(v888 as u32), v885);
																					v902 = and_r(v887, v901);
																					v903 = any(&v902);
																					if v903 {
																						'b214: {
																							v907 = ne64(v654, splat64(0u64 as u64));
																							v908 = and_r(v902, v907);
																							v909 = any(&v908);
																							if v909 {
																								{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v908); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b214;
																							} else {
																								break 'b214;
																							}
																						}
																						'b225: {
																							v916 = i9df9ea108b11ddba(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v902, a0, v864, splat(v888 as u32));
																							v917 = ceq_r(v916, splat(4294967295u32 as u32));
																							v919 = orr_r(v917, cge_r(v916, v529));
																							v920 = v919;
																							v921 = bic_r(v902, v920);
																							v922 = any(&v921);
																							if v922 {
																								'b233: {
																									v924 = i93e3afbe4ca11029(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v921, a0, v884, v916);
																									v925 = cne_r(v924, splat(4294967295u32 as u32));
																									v926 = v925;
																									v927 = and_r(v921, v926);
																									v928 = any(&v927);
																									if v928 {
																										'b238: {
																											v936 = fla((cx.fp as u64).wrapping_add(43776), 80);
																											v937 = (l64(a0)[first(&v927) & 15] as u64);
																											v939 = eq64(a0, splat64(v937 as u64));
																											v940 = bic_r(v927, v939);
																											v941 = any(&v940);
																											if v941 {
																												if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, a0, v924);
																												v949 = fla((cx.fp as u64).wrapping_add(55808), 80);
																												cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											} else {
																												i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, v937, v924);
																												v953 = fla((cx.fp as u64).wrapping_add(55808), 80);
																												cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											}
																										}
																										v956 = i97d7ada345fe7286(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, a0, v884, v924, v936, v916);
																										v957 = bsl_r(v927, v956, v925);
																										v944 = v957;
																										break 'b233;
																									} else {
																										v944 = v925;
																										break 'b233;
																									}
																								}
																								v946 = bsl_r(v921, ceq_r(v944, R([vdupq_n_u32(0); 1])), v919);
																								v931 = v946;
																								break 'b225;
																							} else {
																								v931 = v919;
																								break 'b225;
																							}
																						}
																						'b239: {
																							v932 = v931;
																							v933 = bic_r(v902, v932);
																							v934 = any(&v933);
																							if v934 {
																								v959 = i07d381c06d2d81c1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v933, a0, a1, v51, v507, v916);
																								v961 = bsl_r(v933, ceq_r(v959, R([vdupq_n_u32(0); 1])), v931);
																								v964 = v961;
																								break 'b239;
																							} else {
																								v964 = v931;
																								break 'b239;
																							}
																						}
																						'b245: {
																							v965 = v964;
																							v966 = bic_r(v902, v965);
																							v967 = any(&v966);
																							if v967 {
																								v969 = iff9858970718b676(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v966, a0, a1, v51, v916, (-1i64 as i32));
																								v971 = bsl_r(v966, ceq_r(v969, R([vdupq_n_u32(0); 1])), v964);
																								v974 = v971;
																								break 'b245;
																							} else {
																								v974 = v964;
																								break 'b245;
																							}
																						}
																						'b255: {
																							v975 = v974;
																							v976 = and_r(v902, v975);
																							v977 = bic_r(v902, v976);
																							v978 = bic_r(v977, v889);
																							v979 = any(&v978);
																							if v979 {
																								v981 = ib11983535d72b011(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v978, a0, a1, v916, v543, a3, a4, v890);
																								v982 = bsl_r(v978, v981, v890);
																								if a2 {
																									v991 = bsl_r(v978, v981, v891);
																									v992 = orr_r(v889, v978);
																									(v985, v986, v987) = (v992, v982, v991);
																									break 'b255;
																								} else {
																									(v985, v986, v987) = (v889, v982, v891);
																									break 'b255;
																								}
																							} else {
																								(v985, v986, v987) = (v889, v890, v891);
																								break 'b255;
																							}
																						}
																						v988 = bic_r(v902, v985);
																						v989 = any(&v988);
																						if v989 {
																							v995 = v888.wrapping_add(1u32);
																							(v887, v888, v889, v890, v891) = (v988, v995, v985, v986, v987);
																							continue 'l198;
																						} else {
																							(v894, v895, v896) = (v985, v986, v987);
																							break 'b206;
																						}
																					} else {
																						(v894, v895, v896) = (v889, v890, v891);
																						break 'b206;
																					}
																				} else {
																					(v894, v895, v896) = (v889, v890, v891);
																					break 'b206;
																				}
																			}
																			v897 = bic_r(v860, v894);
																			v898 = bsl_r(v897, v884, v847);
																			(v846, v847, v848, v849, v850, v851) = (v897, v898, v884, v894, v895, v896);
																			continue 'l172;
																		}
																	} else {
																		break 'b183;
																	}
																} else {
																	break 'b183;
																}
															}
															v854 = bic_r(v805, v849);
															v855 = bsl_r(v854, v850, v851);
															v856 = orr_r(v849, v854);
															(v840, v841, v842) = (v856, v850, v855);
															break 'b173;
														}
													} else {
														(v840, v841, v842) = (v792, v696, v791);
														break 'b173;
													}
												}
												v843 = bic_r(v793, v840);
												v844 = any(&v843);
												if v844 {
													(v1000, v1001, v1002, v1003, v1004) = (v843, 0u32, v840, v841, v842);
													'l184: loop {
														'b197: {
															v1005 = any(&v1000);
															if v1005 {
																v1014 = clt_r(splat(v1001 as u32), v529);
																v1015 = and_r(v1000, v1014);
																v1016 = any(&v1015);
																if v1016 {
																	'b203: {
																		v1020 = ne64(v654, splat64(0u64 as u64));
																		v1021 = and_r(v1015, v1020);
																		v1022 = any(&v1021);
																		if v1022 {
																			{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v1021); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b203;
																		} else {
																			break 'b203;
																		}
																	}
																	'b213: {
																		v1029 = i93e3afbe4ca11029(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1015, a0, v507, splat(v1001 as u32));
																		v1030 = cne_r(v1029, splat(4294967295u32 as u32));
																		v1031 = v1030;
																		v1032 = and_r(v1015, v1031);
																		v1033 = any(&v1032);
																		if v1033 {
																			'b215: {
																				v1035 = fla((cx.fp as u64).wrapping_add(43776), 80);
																				v1036 = (l64(a0)[first(&v1032) & 15] as u64);
																				v1038 = eq64(a0, splat64(v1036 as u64));
																				v1039 = bic_r(v1032, v1038);
																				v1040 = any(&v1039);
																				if v1040 {
																					if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, a0, v1029);
																					v1050 = fla((cx.fp as u64).wrapping_add(55808), 80);
																					cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				} else {
																					i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, v1036, v1029);
																					v1054 = fla((cx.fp as u64).wrapping_add(55808), 80);
																					cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				}
																			}
																			v1057 = i97d7ada345fe7286(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, a0, v507, v1029, v1035, splat(v1001 as u32));
																			v1058 = bsl_r(v1032, v1057, v1030);
																			v1043 = v1058;
																			break 'b213;
																		} else {
																			v1043 = v1030;
																			break 'b213;
																		}
																	}
																	'b222: {
																		v1044 = ceq_r(v1043, R([vdupq_n_u32(0); 1]));
																		v1045 = v1044;
																		v1046 = bic_r(v1015, v1045);
																		v1047 = any(&v1046);
																		if v1047 {
																			'b228: {
																				v1060 = i93e3afbe4ca11029(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1046, a0, v514, splat(v1001 as u32));
																				v1061 = cne_r(v1060, splat(4294967295u32 as u32));
																				v1062 = v1061;
																				v1063 = and_r(v1046, v1062);
																				v1064 = any(&v1063);
																				if v1064 {
																					'b236: {
																						v1072 = fla((cx.fp as u64).wrapping_add(43776), 80);
																						v1073 = (l64(a0)[first(&v1063) & 15] as u64);
																						v1075 = eq64(a0, splat64(v1073 as u64));
																						v1076 = bic_r(v1063, v1075);
																						v1077 = any(&v1076);
																						if v1077 {
																							if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, a0, v1060);
																							v1084 = fla((cx.fp as u64).wrapping_add(55808), 80);
																							cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						} else {
																							i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, v1073, v1060);
																							v1088 = fla((cx.fp as u64).wrapping_add(55808), 80);
																							cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						}
																					}
																					v1091 = i97d7ada345fe7286(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, a0, v514, v1060, v1072, splat(v1001 as u32));
																					v1092 = bsl_r(v1063, v1091, v1061);
																					v1080 = v1092;
																					break 'b228;
																				} else {
																					v1080 = v1061;
																					break 'b228;
																				}
																			}
																			v1081 = bsl_r(v1046, v1080, v1044);
																			v1067 = v1081;
																			break 'b222;
																		} else {
																			v1067 = v1044;
																			break 'b222;
																		}
																	}
																	'b237: {
																		v1068 = v1067;
																		v1069 = bic_r(v1015, v1068);
																		v1070 = any(&v1069);
																		if v1070 {
																			v1094 = i07d381c06d2d81c1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1069, a0, a1, v51, v507, splat(v1001 as u32));
																			v1096 = bsl_r(v1069, ceq_r(v1094, R([vdupq_n_u32(0); 1])), v1067);
																			v1099 = v1096;
																			break 'b237;
																		} else {
																			v1099 = v1067;
																			break 'b237;
																		}
																	}
																	'b244: {
																		v1100 = v1099;
																		v1101 = bic_r(v1015, v1100);
																		v1102 = any(&v1101);
																		if v1102 {
																			v1104 = iff9858970718b676(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1101, a0, a1, v51, splat(v1001 as u32), (-1i64 as i32));
																			v1106 = bsl_r(v1101, ceq_r(v1104, R([vdupq_n_u32(0); 1])), v1099);
																			v1109 = v1106;
																			break 'b244;
																		} else {
																			v1109 = v1099;
																			break 'b244;
																		}
																	}
																	'b252: {
																		v1110 = v1109;
																		v1111 = and_r(v1015, v1110);
																		v1112 = bic_r(v1015, v1111);
																		v1113 = bic_r(v1112, v1002);
																		v1114 = any(&v1113);
																		if v1114 {
																			v1116 = ib11983535d72b011(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1113, a0, a1, splat(v1001 as u32), v543, a3, a4, v1003);
																			v1117 = bsl_r(v1113, v1116, v1003);
																			if a2 {
																				v1126 = bsl_r(v1113, v1116, v1004);
																				v1127 = orr_r(v1002, v1113);
																				(v1120, v1121, v1122) = (v1127, v1117, v1126);
																				break 'b252;
																			} else {
																				(v1120, v1121, v1122) = (v1002, v1117, v1004);
																				break 'b252;
																			}
																		} else {
																			(v1120, v1121, v1122) = (v1002, v1003, v1004);
																			break 'b252;
																		}
																	}
																	v1123 = bic_r(v1015, v1120);
																	v1124 = any(&v1123);
																	if v1124 {
																		v1130 = v1001.wrapping_add(1u32);
																		(v1000, v1001, v1002, v1003, v1004) = (v1123, v1130, v1120, v1121, v1122);
																		continue 'l184;
																	} else {
																		(v1007, v1008, v1009) = (v1120, v1121, v1122);
																		break 'b197;
																	}
																} else {
																	(v1007, v1008, v1009) = (v1002, v1003, v1004);
																	break 'b197;
																}
															} else {
																(v1007, v1008, v1009) = (v1002, v1003, v1004);
																break 'b197;
															}
														}
														v1010 = bic_r(v843, v1007);
														v1011 = bsl_r(v1010, v1008, v1009);
														v60 = v1011;
														break 'b5;
													}
												} else {
													v60 = v842;
													break 'b5;
												}
											}
										} else {
											v60 = v791;
											break 'b5;
										}
									} else {
										v60 = v697;
										break 'b5;
									}
								}
							} else {
								v60 = v574;
								break 'b5;
							}
						} else {
							v60 = v494;
							break 'b5;
						}
					} else {
						v60 = v398;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = iaf4991f5bfbc9b05(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib52e7088d72d7730(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		iad23a0119a22a972(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i25a407740b46c3ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v47 > 1u32)) {
					v61 = v47;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v45.wrapping_mul(v61);
			v57 = v62;
			break 'b3;
		}
	}
	return v57;
}

/// `atom_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib55ab3c23b41a08d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: u32;
	let mut v72: bool;
	let mut v122: bool;
	let mut v125: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v84: u8;
	let mut v85: u32;
	let mut v86: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v78: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: u32;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
		v38 = (cx.fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (cx.fp as u64).wrapping_add(2560);
		v41 = i8d5d041ef7c9b27c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v57 = (v41 != 4294967295u32);
			v60 = v57;
			break 'b6;
		} else {
			v60 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v60 {
			(v44, v45, v46, v47) = (v41, v36, v8, v14);
			'l9: loop {
				'b16: {
					if ((0u32 < v44)) {
						(v64, v65, v66, v67) = (v45, 0u32, v46, v47);
						'l15: loop {
							'b27: {
								'b22: {
									if ((v64 >= v37)) {
										break 'b22;
									} else {
										v84 = (((v17.wrapping_add(((v29.wrapping_add(v64) as u64))) as u64)) as *const u8).read_unaligned();
										v85 = (v84 as u32);
										v86 = (((v40 as u64)) as *const u32).read_unaligned();
										if ((v85 != ((v86.wrapping_shr(8u32.wrapping_mul(v65) as u32) & 255u32)))) {
											break 'b22;
										} else {
											(v94, v95) = (v66, v67);
											break 'b27;
										}
									}
								}
								v78 = orr_r(v66, v2);
								(v94, v95) = (v78, false);
								break 'b27;
							}
							v96 = bic_r(v2, v94);
							v97 = any(&v96);
							if v97 {
								v99 = v65.wrapping_add(1u32);
								v101 = if any(&v96) { v64.wrapping_add(1u32) } else { v64 };
								if v97 {
									if ((v99 < v44)) {
										(v64, v65, v66, v67) = (v101, v99, v94, v95);
										continue 'l15;
									} else {
										(v70, v71, v72) = (v94, v101, v95);
										break 'b16;
									}
								} else {
									(v70, v71, v72) = (v94, v101, v95);
									break 'b16;
								}
							} else {
								(v70, v71, v72) = (v94, v64, v95);
								break 'b16;
							}
						}
					} else {
						(v70, v71, v72) = (v46, v45, v47);
						break 'b16;
					}
				}
				v73 = bic_r(v2, v70);
				v74 = any(&v73);
				if v74 {
					'b28: {
						v109 = i8d5d041ef7c9b27c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a2, v38, v40);
						v110 = if any(&v73) { v109 } else { v44 };
						v111 = (v109 != 0u32);
						if v111 {
							v115 = if any(&v73) { ((v110 != 4294967295u32)) } else { v111 };
							v118 = v115;
							break 'b28;
						} else {
							v118 = v111;
							break 'b28;
						}
					}
					if v118 {
						(v44, v45, v46, v47) = (v110, v71, v70, v72);
						continue 'l9;
					} else {
						(v50, v51, v52, v53) = (v70, v110, v71, v72);
						break 'b10;
					}
				} else {
					(v50, v51, v52, v53) = (v70, v44, v71, v72);
					break 'b10;
				}
			}
		} else {
			(v50, v51, v52, v53) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b17: {
		v54 = bic_r(v2, v50);
		v55 = (v51 == 0u32);
		if v55 {
			v122 = (v52 == v37);
			v125 = v122;
			break 'b17;
		} else {
			v125 = v55;
			break 'b17;
		}
	}
	return (if any(&v54) { v125 } else { v53 });
}

/// `wv_present`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib560afd4b0df10d4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: bool;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v104: u64;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v112: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v166: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b3: {
		v3 = k;
		v29 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a2.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32))));
		v47 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, v44), 1);
		v48 = sub_r(v47, splat(1u32 as u32));
		v49 = i85ee23f6d766afb2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, a1, a3, a5, a6, v48);
		v50 = (v29 == 4u32);
		if v50 {
			v52 = (v31 == 1u32);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		if v55 {
			v58 = lt64s(splat64(((v33 as i64)) as u64), v49);
			v61 = v58;
			break 'b6;
		} else {
			v61 = splat(if v55 { u32::MAX } else { 0 });
			break 'b6;
		}
	}
	'b11: {
		v62 = v61;
		v63 = and_r(v3, v62);
		v64 = bic_r(v3, v63);
		v65 = any(&v64);
		if v65 {
			'b12: {
				if v50 {
					v71 = (v31 == 1u32);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v50;
					break 'b12;
				}
			}
			'b15: {
				if v74 {
					v77 = eq64(v49, splat64(((v33 as i64)) as u64));
					v80 = v77;
					break 'b15;
				} else {
					v80 = splat(if v74 { u32::MAX } else { 0 });
					break 'b15;
				}
			}
			(v82, v83) = (v64, 0u32);
			'l16: loop {
				'b21: {
					v84 = any(&v82);
					if v84 {
						v97 = clt_r(splat(v83 as u32), v48);
						v98 = and_r(v82, v97);
						v99 = any(&v98);
						if v99 {
							v102 = fla((cx.fp as u64).wrapping_add(9728), 128);
							v104 = ((v83 as u64)).wrapping_mul(8u64);
							v105 = add64(v102, splat64(v104 as u64));
							v106 = i2a0061f046954fa5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v98, a0, a1, a3, a5, a6, v83);
							{ let i = words1(iota(0)); stj_u64(v98, v106, |j| (((cx.fp as u64).wrapping_add(9728).wrapping_add((v104 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
							v108 = bic_r(v98, v63);
							v109 = any(&v108);
							if v109 {
								v112 = v83.wrapping_add(1u32);
								(v82, v83) = (v108, v112);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v86 = fla((cx.fp as u64).wrapping_add(9728), 128);
				v87 = i31f5658937815285(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v64, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v86, v48);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v92 = orr_r(v63, v90);
				v93 = bic_r(v64, v92);
				v94 = any(&v93);
				if v94 {
					v117 = cne_r(and_r(v87, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v118 = and_r(v93, v117);
					v120 = bsl_r(v118, ceq_r(v80, R([vdupq_n_u32(0); 1])), v91);
					v121 = orr_r(v92, v118);
					v122 = bic_r(v93, v121);
					v123 = any(&v122);
					if v123 {
						'b30: {
							v127 = sub_r(and_r(v87, splat(268435455u32 as u32)), splat(1u32 as u32));
							v128 = a7;
							v129 = and_r(v122, v128);
							v130 = any(&v129);
							if v130 {
								v134 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4));
								v137 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v129, v134), 1);
								v139 = bsl_r(v129, cge_r(v127, v137), a7);
								v142 = v139;
								break 'b30;
							} else {
								v142 = a7;
								break 'b30;
							}
						}
						'b33: {
							v143 = v142;
							v144 = and_r(v122, v143);
							v145 = any(&v144);
							if v145 {
								v149 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32));
								v152 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v144, v149), 1);
								v154 = bsl_r(v144, clt_r(v127, v152), v142);
								v157 = v154;
								break 'b33;
							} else {
								v157 = v142;
								break 'b33;
							}
						}
						'b38: {
							v158 = v157;
							v159 = and_r(v122, v158);
							v160 = any(&v159);
							if v160 {
								'b39: {
									v162 = (v29 == 2u32);
									if v162 {
										v169 = bsl_r(v159, splat(if ((v31 == 1u32)) { u32::MAX } else { 0 }), splat(if v162 { u32::MAX } else { 0 }));
										v172 = v169;
										break 'b39;
									} else {
										v172 = splat(if v162 { u32::MAX } else { 0 });
										break 'b39;
									}
								}
								'b42: {
									v174 = and_r(v172, splat(if ((v37 != 0u32)) { u32::MAX } else { 0 }));
									v175 = v174;
									v176 = bic_r(v159, v175);
									v177 = any(&v176);
									if v177 {
										v179 = add_r(splat(v40 as u32), a4);
										v183 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v176, v179), 4);
										v184 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v176, a0, v183);
										v186 = lda_u64(add64(v184, splat64(600u64 as u64)), v176);
										v192 = lda_u32(add64(v184, add64(v186, cat_w(mul_r(splat(4u32 as u32), v127), R([vdupq_n_u32(0); 1])))), v176);
										v194 = bsl_r(v176, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
										v197 = v194;
										break 'b42;
									} else {
										v197 = v174;
										break 'b42;
									}
								}
								v198 = bsl_r(v159, v197, v157);
								v165 = v198;
								break 'b38;
							} else {
								v165 = v157;
								break 'b38;
							}
						}
						v166 = bsl_r(v122, v165, v120);
						v69 = v166;
						break 'b11;
					} else {
						v69 = v120;
						break 'b11;
					}
				} else {
					v69 = v91;
					break 'b11;
				}
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v69;
}

/// `rx_out`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib56fda9443dbee68(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v50: bool;
	'b3: {
		v3 = k;
		v13 = ceq_r(a1, splat(92u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v13);
		v16 = any(&v14);
		if v16 {
			sta_u32(add64(a0, splat64(40u64 as u64)), v14, splat(1u32 as u32));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v15);
	if v22 {
		'b8: {
			v25 = ceq_r(a1, splat(91u32 as u32));
			v26 = and_r(v15, v25);
			v27 = bic_r(v15, v25);
			v28 = any(&v26);
			if v28 {
				sta_u32(add64(a0, splat64(44u64 as u64)), v26, splat(1u32 as u32));
				sta_u32(add64(a0, splat64(40u64 as u64)), v26, splat(7u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v37 = any(&v27);
		if v37 {
			'b13: {
				v40 = ceq_r(a1, splat(40u32 as u32));
				v41 = and_r(v27, v40);
				v42 = bic_r(v27, v40);
				v43 = any(&v41);
				if v43 {
					sta_u32(add64(a0, splat64(40u64 as u64)), v41, splat(2u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v50 = any(&v42);
			if v50 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v42, splat(0u32 as u32));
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

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5a13548a0bde686(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: i64;
	let mut v80: i64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v83: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u32;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i64;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: i32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v135: i32;
	let mut v132: i32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v153: i64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v160: i64;
	'b3: {
		v1 = k;
		v24 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (a1 & 255u32);
		v35 = (a1.wrapping_shr(16u32 as u32) & 255u32);
		if ((((a1.wrapping_shr(8u32 as u32) & 255u32)) == 253u32)) {
			v40 = 4u32.wrapping_add(v33);
			v42 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v49 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v42.wrapping_mul(v28).wrapping_add(v40))) as u64))) as u64)) as *const u32).read_unaligned();
			v54 = (((v24.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v49)) as u64))) as u64)) as *const u64).read_unaligned();
			v55 = (v54 as i64);
			v80 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = v26.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v65 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v58.wrapping_mul(v28).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v66 = i3a9441b2595e4032(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v30, v65, v33);
				v70 = (((v30.wrapping_add(((v66.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v71 = i0c8e23a0641fea0e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v70);
				v74 = v30.wrapping_add(((v66.wrapping_add(12u32) as u64)));
				v75 = (((v74 as u64)) as *const u32).read_unaligned();
				if ((((v75.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v83 = id56936874f140b8d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, a0.wrapping_add(208u64), v71);
					v86 = v83;
					break 'b6;
				} else {
					v86 = 4294967295u32;
					break 'b6;
				}
			}
			if ((v86 != 4294967295u32)) {
				v89 = a0.wrapping_add(208u64);
				v90 = (cx.fp as u64).wrapping_add(17920);
				core::ptr::copy((v89 as u64) as *const u8, (v90 as u64) as *mut u8, 56);
				v92 = (((v90 as u64)) as *const u64).read_unaligned();
				v93 = (cx.fp as u64).wrapping_add(17952);
				v94 = (((v93 as u64)) as *const u32).read_unaligned();
				v99 = (((v92.wrapping_add((((v94.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v100 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1, a0, v99);
				v101 = 4u32.wrapping_add(v33);
				v102 = (((v57 as u64)) as *const u32).read_unaligned();
				v109 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v28).wrapping_add(v101))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v100, v109, v35);
				v80 = v110;
				break 'b3;
			} else {
				'b13: {
					v112 = (((v57 as u64)) as *const u32).read_unaligned();
					v119 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v112.wrapping_mul(v28).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v119 as i32);
					v121 = (((v74 as u64)) as *const u32).read_unaligned();
					if ((((v121.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v126 = (((v74 as u64)) as *const u32).read_unaligned();
						if ((((v126.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							v132 = v120.wrapping_neg();
							v135 = v132;
							break 'b13;
						} else {
							v135 = v120;
							break 'b13;
						}
					} else {
						v135 = v120;
						break 'b13;
					}
				}
				'b18: {
					v136 = 4u32.wrapping_add(v33);
					v137 = (((v57 as u64)) as *const u32).read_unaligned();
					v144 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v137.wrapping_mul(v28).wrapping_add(v136))) as u64))) as u64)) as *const u32).read_unaligned();
					v145 = a0.wrapping_add(208u64);
					v146 = id7a9121826718ec8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, v32, v145, v71);
					if ((((v144 & 2147483648u32)) != 0u32)) {
						if ((v146 != 4294967295u32)) {
							v153 = i6dda71fcd09fd99d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v145, v146, v144, v35);
							v80 = v153;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v156 = (((v74 as u64)) as *const u32).read_unaligned();
				v159 = ic086ad9f2f739932(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v71, ((v156.wrapping_shr(8u32 as u32) & 255u32)), v135);
				v160 = i6498c4b62caada51(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, v32, v71, v159, v144, v35);
				v80 = v160;
				break 'b3;
			}
		}
	}
	return v80;
}

/// `state_layers`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5b09006e1fd1184(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v67: R<1>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a2)[first(&v1) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28) = (v1, splat(a1 as u32), splat(0u32 as u32));
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v31 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v31, clt_r(v28, splat(65u32 as u32)));
					v35 = and_r(v26, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v40 = bsl_r(v35, add_r(v28, splat(1u32 as u32)), v28);
							v43 = add64(a2, mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
							v44 = fla((cx.fp as u64).wrapping_add(6656), 80);
							v45 = (l64(a0)[first(&v35) & 15] as u64);
							v47 = eq64(a0, splat64(v45 as u64));
							v48 = bic_r(v35, v47);
							v49 = any(&v48);
							if v49 {
								if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, a0, v27);
								v53 = fla((cx.fp as u64).wrapping_add(18432), 80);
								cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v35, 80);
								break 'b11;
							} else {
								i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, v45, v27);
								v57 = fla((cx.fp as u64).wrapping_add(18432), 80);
								cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v35, 80);
								break 'b11;
							}
						}
						cpy(l64(v43), at((cx.fp as u64).wrapping_add(6656), iota(0), 80), &v35, 80);
						if v36 {
							v67 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v40, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(80u64 as u64))), splat64(52u64 as u64)), v35);
							(v26, v27, v28) = (v35, v67, v40);
							continue 'l3;
						} else {
							v24 = v40;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = i0765e53b59047847(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, v14);
			v24 = splat(v22 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5bb5a0ee76e34b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v116: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v158: R<1>;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v154: bool;
	let mut v162: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v210: R<2>;
	let mut v219: R<1>;
	let mut v220: u64;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v225: bool;
	let mut v217: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v193: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v439: R<2>;
	let mut v444: R<1>;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v290: R<1>;
	let mut v291: u64;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v296: bool;
	let mut v288: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v359: R<1>;
	let mut v360: u64;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v340: u64;
	let mut v364: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v272: u64;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v420: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v401: R<2>;
	let mut v405: u64;
	'b5: {
		v8 = k;
		v24 = (l64(a0)[first(&v8) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = (l64(a3)[first(&v8) & 15] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v8, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((cx.fp as u64).wrapping_add(1024), 24);
			{ let i = words1(iota(0)); stj_u64(v8, a0, |j| (((cx.fp as u64).wrapping_add(1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v37 = fla((cx.fp as u64).wrapping_add(1032), 24);
			{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64).wrapping_add(1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v39 = fla((cx.fp as u64).wrapping_add(1036), 24);
			{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64).wrapping_add(1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v41 = fla((cx.fp as u64).wrapping_add(1040), 24);
			{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v43 = i6558c13125d73d35(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v35);
			v46 = cne_r(v43, splat(1u32 as u32));
			v47 = and_r(v8, v46);
			v48 = bic_r(v8, v47);
			v49 = any(&v48);
			if v49 {
				'b9: {
					v55 = i6558c13125d73d35(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
					v56 = v55;
					v57 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
					if v49 {
						(v60, v61, v62) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
						'l8: loop {
							v63 = i6558c13125d73d35(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
							v64 = v63;
							v66 = cgt_r(v64, splat(40u32 as u32));
							v67 = bic_r(v48, v66);
							v72 = add64(v60, bsl_w(v67, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v64), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
							v74 = ceq_r(v64, splat(0u32 as u32));
							v75 = bic_r(v48, v74);
							v77 = add_r(v61, bsl_r(v75, splat(0u32 as u32), splat(1u32 as u32)));
							if v49 {
								v84 = v62.wrapping_add(1u32);
								if v49 {
									if ((v84 < 256u32)) {
										(v60, v61, v62) = (v72, v77, v84);
										continue 'l8;
									} else {
										(v79, v80) = (v72, v77);
										break 'b9;
									}
								} else {
									(v79, v80) = (v72, v77);
									break 'b9;
								}
							} else {
								(v79, v80) = (v72, v77);
								break 'b9;
							}
						}
					} else {
						(v79, v80) = (splat64(0u64 as u64), splat(0u32 as u32));
						break 'b9;
					}
				}
				'b17: {
					if v49 {
						(v92, v93) = (splat64(0u64 as u64), 0u32);
						'l16: loop {
							v94 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
							v96 = shr64(v94, (1u64 as u32) % 64);
							v102 = sx64((lo::<1, 2>(eor_r(v96, sub64(R([vdupq_n_u32(0); 2]), and_r(v94, splat64(1u64 as u64)))))));
							v104 = lt64s(v102, splat64((0i64 as i64) as u64));
							v105 = bic_r(v48, v104);
							v108 = bsl_w(v105, v102, sub64(R([vdupq_n_u32(0); 2]), v102));
							v110 = add64(v92, mul64(v108, v108));
							v112 = lt64(v110, v92);
							v113 = bic_r(v48, v112);
							v114 = bsl_w(v113, v110, splat64(18446744073709551615u64 as u64));
							if v49 {
								v128 = v93.wrapping_add(1u32);
								if v49 {
									if ((v128 < 256u32)) {
										(v92, v93) = (v114, v128);
										continue 'l16;
									} else {
										v116 = v114;
										break 'b17;
									}
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = splat64(0u64 as u64);
						break 'b17;
					}
				}
				v117 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v48, v35);
				v118 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 1]));
				v121 = and_r(v48, v120);
				v122 = orr_r(v47, v121);
				v123 = bic_r(v48, v122);
				v124 = any(&v123);
				if v124 {
					'b32: {
						v137 = ceq_r(v56, splat(0u32 as u32));
						v138 = and_r(v123, v137);
						v139 = bic_r(v123, v137);
						v140 = any(&v138);
						if v140 {
							v144 = lt64(splat64(64u64 as u64), v117);
							v145 = and_r(v138, v144);
							v146 = orr_r(v122, v145);
							v147 = bic_r(v138, v146);
							v148 = any(&v147);
							if v148 {
								(v158, v159, v160, v161) = (v147, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
								'l33: loop {
									v162 = any(&v158);
									if v162 {
										v164 = lt64(splat64(v159 as u64), v117);
										v165 = v164;
										v166 = and_r(v158, v165);
										v167 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v169 = and_r(v164, v167);
										v170 = and_r(v158, v169);
										v171 = any(&v170);
										if v171 {
											v174 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v170, v35);
											v175 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v170, v35);
											v178 = lt64s(splat64((0i64 as i64) as u64), v175);
											v179 = bic_r(v170, v178);
											v181 = cat_w(bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
											v185 = bsl_w(v170, add64(v160, v181), v160);
											v188 = bsl_w(v170, add64(v161, mul64(v175, v175)), v161);
											v189 = bic_r(v170, v146);
											v190 = any(&v189);
											if v190 {
												v193 = v159.wrapping_add(1u64);
												(v158, v159, v160, v161) = (v189, v193, v185, v188);
												continue 'l33;
											} else {
												(v151, v152, v153) = (v146, v188, v185);
												break 'b32;
											}
										} else {
											(v151, v152, v153) = (v146, v161, v160);
											break 'b32;
										}
									} else {
										(v151, v152, v153) = (v146, v161, v160);
										break 'b32;
									}
								}
							} else {
								(v151, v152, v153) = (v146, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
								break 'b32;
							}
						} else {
							(v151, v152, v153) = (v122, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b32;
						}
					}
					'b40: {
						v154 = any(&v139);
						if v154 {
							'b44: {
								v197 = ceq_r(v56, splat(1u32 as u32));
								v198 = and_r(v139, v197);
								v199 = bic_r(v139, v197);
								v200 = any(&v198);
								if v200 {
									v210 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v198, v35);
									(v219, v220, v221, v222, v223, v224) = (v198, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v151, v152);
									'l43: loop {
										'b57: {
											v225 = any(&v219);
											if v225 {
												v234 = lt64(splat64(v220 as u64), v117);
												v235 = v234;
												v236 = and_r(v219, v235);
												v237 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v239 = and_r(v234, v237);
												v240 = and_r(v219, v239);
												v241 = any(&v240);
												if v241 {
													'b64: {
														v244 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v240, v35);
														v246 = bsl_w(v240, add64(v221, v244), v221);
														v247 = (v220 > 0u64);
														if v247 {
															v251 = bsl_r(v240, eq64(v244, splat64(0u64 as u64)), splat(if v247 { u32::MAX } else { 0 }));
															v254 = v251;
															break 'b64;
														} else {
															v254 = splat(if v247 { u32::MAX } else { 0 });
															break 'b64;
														}
													}
													'b76: {
														v257 = orr_r(v254, ge64(v246, splat64(4096u64 as u64)));
														v258 = and_r(v240, v257);
														v259 = bsl_r(v258, splat(if false { u32::MAX } else { 0 }), v222);
														v260 = orr_r(v223, v258);
														v261 = bic_r(v240, v260);
														v262 = any(&v261);
														if v262 {
															v264 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v261, v35);
															v267 = bsl_w(v261, add64(v224, mul64(v264, v264)), v224);
															v270 = v267;
															break 'b76;
														} else {
															v270 = v224;
															break 'b76;
														}
													}
													if v262 {
														v272 = v220.wrapping_add(1u64);
														(v219, v220, v221, v222, v223, v224) = (v261, v272, v246, v259, v260, v270);
														continue 'l43;
													} else {
														(v227, v228, v229) = (v260, v259, v270);
														break 'b57;
													}
												} else {
													(v227, v228, v229) = (v223, v222, v224);
													break 'b57;
												}
											} else {
												(v227, v228, v229) = (v223, v222, v224);
												break 'b57;
											}
										}
										v230 = bic_r(v198, v227);
										v232 = bsl_w(v230, v117, v153);
										(v213, v214, v215, v216) = (v228, v227, v232, v229);
										break 'b44;
									}
								} else {
									(v213, v214, v215, v216) = (splat(if false { u32::MAX } else { 0 }), v151, v153, v152);
									break 'b44;
								}
							}
							v217 = any(&v199);
							if v217 {
								'b63: {
									v276 = ceq_r(v56, splat(2u32 as u32));
									v277 = and_r(v199, v276);
									v278 = bic_r(v199, v276);
									v279 = any(&v277);
									if v279 {
										(v290, v291, v292, v293, v294, v295) = (v277, 0u64, v213, v214, v215, v216);
										'l62: loop {
											'b73: {
												v296 = any(&v290);
												if v296 {
													v309 = lt64(splat64(v291 as u64), v117);
													v310 = v309;
													v311 = and_r(v290, v310);
													v312 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v314 = and_r(v309, v312);
													v315 = and_r(v290, v314);
													v316 = any(&v315);
													if v316 {
														v319 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v315, v35);
														v320 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v315, v35);
														v322 = ge64(v319, splat64(4294967296u64 as u64));
														v323 = and_r(v315, v322);
														v324 = bsl_r(v323, splat(if false { u32::MAX } else { 0 }), v292);
														v325 = orr_r(v293, v323);
														v326 = bic_r(v315, v325);
														v328 = lt64(splat64(0u64 as u64), v320);
														v329 = and_r(v326, v328);
														v333 = bsl_w(v329, add64(v294, splat64(1u64 as u64)), v294);
														v336 = bsl_w(v329, add64(v295, mul64(v320, v320)), v295);
														v337 = any(&v326);
														if v337 {
															v340 = v291.wrapping_add(1u64);
															(v290, v291, v292, v293, v294, v295) = (v326, v340, v324, v325, v333, v336);
															continue 'l62;
														} else {
															(v298, v299, v300, v301) = (v325, v324, v333, v336);
															break 'b73;
														}
													} else {
														(v298, v299, v300, v301) = (v293, v292, v294, v295);
														break 'b73;
													}
												} else {
													(v298, v299, v300, v301) = (v293, v292, v294, v295);
													break 'b73;
												}
											}
											v302 = bic_r(v277, v298);
											v304 = lt64(splat64(1024u64 as u64), v117);
											v305 = and_r(v302, v304);
											v306 = bsl_r(v305, splat(if false { u32::MAX } else { 0 }), v299);
											v307 = orr_r(v298, v305);
											(v284, v285, v286, v287) = (v306, v307, v300, v301);
											break 'b63;
										}
									} else {
										(v284, v285, v286, v287) = (v213, v214, v215, v216);
										break 'b63;
									}
								}
								v288 = any(&v278);
								if v288 {
									'b80: {
										v344 = ceq_r(v56, splat(3u32 as u32));
										v345 = and_r(v278, v344);
										v346 = bic_r(v278, v344);
										v347 = any(&v345);
										if v347 {
											(v359, v360, v361, v362, v363) = (v345, 0u64, splat64(0u64 as u64), v284, v285);
											'l79: loop {
												'b87: {
													v364 = any(&v359);
													if v364 {
														v371 = lt64(splat64(v360 as u64), v117);
														v372 = v371;
														v373 = and_r(v359, v372);
														v374 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
														v376 = and_r(v371, v374);
														v377 = and_r(v359, v376);
														v378 = any(&v377);
														if v378 {
															'b92: {
																v381 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v377, v35);
																v383 = bsl_w(v377, add64(v361, v381), v361);
																v384 = (v360 > 0u64);
																if v384 {
																	v388 = bsl_r(v377, eq64(v381, splat64(0u64 as u64)), splat(if v384 { u32::MAX } else { 0 }));
																	v391 = v388;
																	break 'b92;
																} else {
																	v391 = splat(if v384 { u32::MAX } else { 0 });
																	break 'b92;
																}
															}
															'b95: {
																v394 = orr_r(v391, ge64(v383, splat64(8192u64 as u64)));
																v395 = and_r(v377, v394);
																v396 = bsl_r(v395, splat(if false { u32::MAX } else { 0 }), v362);
																v397 = orr_r(v363, v395);
																v398 = bic_r(v377, v397);
																v399 = any(&v398);
																if v399 {
																	v401 = if20bd8281ab156a8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v398, v35);
																	break 'b95;
																} else {
																	break 'b95;
																}
															}
															if v399 {
																v405 = v360.wrapping_add(1u64);
																(v359, v360, v361, v362, v363) = (v398, v405, v383, v396, v397);
																continue 'l79;
															} else {
																(v366, v367) = (v397, v396);
																break 'b87;
															}
														} else {
															(v366, v367) = (v363, v362);
															break 'b87;
														}
													} else {
														(v366, v367) = (v363, v362);
														break 'b87;
													}
												}
												v368 = bic_r(v345, v366);
												v369 = any(&v368);
												if v369 {
													v408 = i2a22520c3af79eb6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v368, v79, v80, v57);
													v410 = bsl_w(v368, v408, v286);
													v411 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v368, v57, v57);
													v413 = lt64(v116, v57);
													v414 = bic_r(v368, v413);
													v416 = lt64(v411, v116);
													v417 = bic_r(v414, v416);
													v420 = bsl_w(v368, bsl_w(v414, bsl_w(v417, v116, v411), v57), v287);
													(v352, v353, v354, v355) = (v367, v366, v410, v420);
													break 'b80;
												} else {
													(v352, v353, v354, v355) = (v367, v366, v286, v287);
													break 'b80;
												}
											}
										} else {
											(v352, v353, v354, v355) = (v284, v285, v286, v287);
											break 'b80;
										}
									}
									v356 = bsl_r(v346, splat(if false { u32::MAX } else { 0 }), v352);
									v357 = orr_r(v353, v346);
									(v203, v204, v205, v206) = (v357, v356, v354, v355);
									break 'b40;
								} else {
									(v203, v204, v205, v206) = (v285, v284, v286, v287);
									break 'b40;
								}
							} else {
								(v203, v204, v205, v206) = (v214, v213, v215, v216);
								break 'b40;
							}
						} else {
							(v203, v204, v205, v206) = (v151, splat(if false { u32::MAX } else { 0 }), v153, v152);
							break 'b40;
						}
					}
					v207 = bic_r(v123, v203);
					v208 = any(&v207);
					if v208 {
						v423 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v424 = ceq_r(v423, R([vdupq_n_u32(0); 1]));
						v425 = v424;
						v426 = bic_r(v207, v425);
						v427 = ld_u32(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 24);
						v430 = orr_r(v424, cne_r(v427, a2));
						v431 = and_r(v207, v430);
						v432 = bsl_r(v431, splat(if false { u32::MAX } else { 0 }), v204);
						v433 = orr_r(v203, v431);
						v434 = bic_r(v207, v433);
						v435 = any(&v434);
						if v435 {
							sta_u64(a3, v434, v57);
							v439 = add64(a3, splat64(8u64 as u64));
							sta_u64(v439, v434, v205);
							sta_u64(add64(a3, splat64(16u64 as u64)), v434, v206);
							v444 = bsl_r(v434, splat(if true { u32::MAX } else { 0 }), v432);
							v53 = v444;
							break 'b5;
						} else {
							v53 = v432;
							break 'b5;
						}
					} else {
						v53 = v204;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = ic899392e42f4c383(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1, a2, v28);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

