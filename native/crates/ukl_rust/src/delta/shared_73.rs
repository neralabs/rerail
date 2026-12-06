//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
pub(super) unsafe fn ifb34f224ae4da961(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v403: R<4>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v412: R<2>;
	let mut v413: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v400: R<2>;
	let mut v401: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v421: bool;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v500: R<4>;
	let mut v501: R<2>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v189: R<4>;
	let mut v193: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v436: R<4>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v521: R<4>;
	let mut v522: u64;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: bool;
	let mut v529: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v444: R<2>;
	let mut v551: R<4>;
	let mut v555: R<4>;
	let mut v530: R<4>;
	let mut v532: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v227: R<4>;
	let mut v231: R<4>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v456: R<4>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: u64;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v243: bool;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v588: R<4>;
	let mut v592: R<4>;
	let mut v654: R<4>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v477: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v665: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v603: bool;
	let mut v668: R<4>;
	let mut v669: u64;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v666: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v677: R<4>;
	let mut v681: R<4>;
	let mut v693: bool;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v361: R<2>;
	let mut v364: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: bool;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v284: R<4>;
	let mut v285: u64;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v282: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v297: R<4>;
	let mut v301: R<4>;
	let mut v294: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v714: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v351: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v644: R<2>;
	let mut v645: bool;
	let mut v723: R<4>;
	let mut v724: u64;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v731: R<2>;
	let mut v801: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v651: R<2>;
	let mut v738: R<4>;
	let mut v742: R<4>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: bool;
	let mut v808: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v750: R<2>;
	let mut v753: R<2>;
	let mut v816: R<4>;
	let mut v817: u64;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: bool;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v825: R<4>;
	let mut v829: R<4>;
	let mut v837: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v763: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v852: bool;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: bool;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: bool;
	let mut v1000: R<2>;
	let mut v1001: u32;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v864: R<4>;
	let mut v865: R<4>;
	let mut v866: u64;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v1005: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v874: R<4>;
	let mut v878: R<4>;
	let mut v1014: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v784: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v887: R<2>;
	let mut v888: u32;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v892: bool;
	let mut v1026: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v1029: R<2>;
	let mut v1030: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: bool;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v1035: R<4>;
	let mut v1036: u64;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: bool;
	let mut v1043: R<2>;
	let mut v913: R<2>;
	let mut v1050: R<4>;
	let mut v1054: R<4>;
	let mut v1044: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1047: bool;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1060: R<2>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<2>;
	let mut v1064: bool;
	let mut v1067: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v931: R<2>;
	let mut v1072: R<4>;
	let mut v1073: u64;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: bool;
	let mut v1080: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: bool;
	let mut v936: R<4>;
	let mut v937: u64;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v944: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: bool;
	let mut v1084: R<4>;
	let mut v1088: R<4>;
	let mut v1081: R<2>;
	let mut v1094: R<2>;
	let mut v1096: R<2>;
	let mut v1099: R<2>;
	let mut v949: R<4>;
	let mut v953: R<4>;
	let mut v946: R<2>;
	let mut v959: R<2>;
	let mut v961: R<2>;
	let mut v964: R<2>;
	let mut v1091: R<2>;
	let mut v1092: R<2>;
	let mut v1100: R<2>;
	let mut v1101: R<2>;
	let mut v1102: bool;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v1104: R<2>;
	let mut v1106: R<2>;
	let mut v1109: R<2>;
	let mut v969: R<2>;
	let mut v971: R<2>;
	let mut v974: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: R<2>;
	let mut v1114: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: bool;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1120: R<2>;
	let mut v1121: R<2>;
	let mut v1122: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1123: R<2>;
	let mut v1124: bool;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v988: R<2>;
	let mut v989: bool;
	let mut v1130: u32;
	let mut v995: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v51 = i742e79d5191b0b74(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v71);
							v95 = i38a2966ff947dd69(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = i1a7faab7262821a3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, v96, v97, v51);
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
										v123 = i695965030e4704fb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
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
							v136 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v120);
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
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, a0, v144);
													v189 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, v181, v144);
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
									v169 = i1a7faab7262821a3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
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
									v220 = (l64(a0)[first(&v151) & 7] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										i1990aecabddd54ea(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, a1, v51, v95);
										v227 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										ie814d42679c2cc5a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v220, a1, v51, v95);
										v231 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v151, 368);
								i3a4789bef739ba0a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, v218, v51, v169);
								v236 = ib8f7c614be1dc913(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v218);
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
																	v274 = i32ea1a5870e3dd0c(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v263, a0, v144, v239);
																	v275 = cne_r(v274, splat(4294967295u32 as u32));
																	v276 = v275;
																	v277 = and_r(v263, v276);
																	v278 = any(&v277);
																	if v278 {
																		'b130: {
																			v284 = fla((cx.fp as u64).wrapping_add(43776), 80);
																			v285 = (l64(a0)[first(&v277) & 7] as u64);
																			v287 = eq64(a0, splat64(v285 as u64));
																			v288 = bic_r(v277, v287);
																			v289 = any(&v288);
																			if v289 {
																				i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, a0, v274);
																				v297 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			} else {
																				i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, v285, v274);
																				v301 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			}
																		}
																		v304 = icef39646da4cb17a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, a0, v144, v274, v284, v239);
																		v305 = bsl_r(v277, v304, v275);
																		v292 = v305;
																		break 'b121;
																	} else {
																		v292 = v275;
																		break 'b121;
																	}
																}
																v294 = bsl_r(v263, ceq_r(v292, R([vdupq_n_u32(0); 2])), v261);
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
														v307 = i09e62aac09fe8b2f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v271, a0, a1, v51, v95, v239);
														v309 = ceq_r(v307, R([vdupq_n_u32(0); 2]));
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
																	v330 = i3cdccae2c397fd0d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v325, a0, v329, v97, v51, v169, v95, v239, v217);
																	v332 = bsl_r(v325, ceq_r(v330, R([vdupq_n_u32(0); 2])), v323);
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
																v343 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v340, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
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
													v351 = ib8f7c614be1dc913(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v320, v218);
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
												v361 = i695965030e4704fb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v356, a0, a1, v169, a2, a3, a4, v246);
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
						v371 = i074050e8797e0fb4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v369, v370, v51);
						v373 = cne_r(v371, splat(4294967295u32 as u32));
						v374 = and_r(v108, v373);
						v375 = any(&v374);
						if v375 {
							v378 = fla((cx.fp as u64).wrapping_add(37376), 56);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v370), &v374, 56);
							v380 = fla((cx.fp as u64).wrapping_add(37384), 56);
							v381 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v386 = lda_u32(add64(v381, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v371)), R([vdupq_n_u32(0); 2]))), v374);
							v387 = i2fb49dceb4c0710a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v374, v370, v371);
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
								v412 = lda_u32(add64(v405, mul64(cat_w(add_r(v407, v371), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v393);
								v413 = id4365198484c6ce2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v393, a0, v412);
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
													v436 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v432, a0);
													v438 = ne64(v436, splat64(0u64 as u64));
													v439 = and_r(v432, v438);
													v440 = any(&v439);
													if v440 {
														{ let a = l64(add64(v436, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v439); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v447 = i75ea85a88df5db9f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v432, a0, a1, v413, v417);
													v449 = ceq_r(v447, R([vdupq_n_u32(0); 2]));
													v450 = and_r(v432, v449);
													v451 = bic_r(v432, v450);
													v452 = bic_r(v451, v418);
													v453 = any(&v452);
													if v453 {
														v456 = lda_u64(add64(v413, splat64(600u64 as u64)), v452);
														v462 = lda_u32(add64(v413, add64(v456, cat_w(mul_r(splat(4u32 as u32), v417), R([vdupq_n_u32(0); 2])))), v452);
														v463 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v452, a0, a1, v417, v462, a3, a4, v419);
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
						v492 = ceq_r(orr_r(v484, ceq_r(v488, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
						v493 = and_r(v400, v492);
						v494 = bsl_r(v493, splat(0u32 as u32), v398);
						v495 = orr_r(v397, v493);
						v496 = bic_r(v400, v495);
						v497 = any(&v496);
						if v497 {
							'b53: {
								v500 = lda_u64(v43, v496);
								v501 = mul_r(splat(8u32 as u32), v51);
								v507 = lda_u32(add64(v500, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v501, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v496);
								v508 = lda_u64(v43, v496);
								v514 = lda_u32(add64(v508, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v501, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v496);
								v515 = ceq_r(v507, splat(4294967295u32 as u32));
								v516 = v515;
								v517 = bic_r(v496, v516);
								v518 = any(&v517);
								if v518 {
									'b57: {
										v521 = fla((cx.fp as u64).wrapping_add(43264), 80);
										v522 = (l64(a0)[first(&v517) & 7] as u64);
										v524 = eq64(a0, splat64(v522 as u64));
										v525 = bic_r(v517, v524);
										v526 = any(&v525);
										if v526 {
											i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v517, a0, v507);
											v551 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v517, 80);
											break 'b57;
										} else {
											i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v517, v522, v507);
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
								v536 = cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v532.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v537 = bic_r(v496, v536);
								v539 = bsl_r(v537, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v540 = ie1becb92309bbcd6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, a0);
								v541 = v539;
								v542 = ibc5edaa28a73f358(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, v370, v541, v540);
								v543 = sub_r(R([vdupq_n_u32(0); 2]), v541);
								v544 = ibc5edaa28a73f358(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, v370, v543, v540);
								v546 = ceq_r(v514, splat(4294967295u32 as u32));
								v547 = and_r(v496, v546);
								v548 = any(&v547);
								if v548 {
									v564 = orr_r(v515, ceq_r(v544, R([vdupq_n_u32(0); 2])));
									v565 = and_r(v547, v564);
									v566 = bsl_r(v565, splat(0u32 as u32), v494);
									v567 = orr_r(v495, v565);
									v568 = bic_r(v547, v567);
									v569 = any(&v568);
									if v569 {
										'b78: {
											v578 = fla((cx.fp as u64).wrapping_add(12800), 368);
											v579 = fla((cx.fp as u64).wrapping_add(24576), 368);
											v580 = (l64(a0)[first(&v568) & 7] as u64);
											v582 = eq64(a0, splat64(v580 as u64));
											v583 = bic_r(v568, v582);
											v584 = any(&v583);
											if v584 {
												i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, a0, v507);
												v588 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											} else {
												ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, v580, v507);
												v592 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v568, 368);
										v596 = ib8f7c614be1dc913(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, v578);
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
															v618 = i09e62aac09fe8b2f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v614, a0, a1, v51, v507, v599);
															v619 = ceq_r(v618, R([vdupq_n_u32(0); 2]));
															v620 = v619;
															v621 = bic_r(v614, v620);
															v622 = any(&v621);
															if v622 {
																v625 = i1c1daec298a9f31d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v621, a0, a1, v51, v599, (-1i64 as i32));
																v627 = bsl_r(v621, ceq_r(v625, R([vdupq_n_u32(0); 2])), v619);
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
																v637 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v634, a0, a1, v599, v543, a3, a4, v601);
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
															v651 = ib8f7c614be1dc913(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v644, v578);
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
									v654 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v575, a0);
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
												v669 = (l64(a0)[first(&v661) & 7] as u64);
												v671 = eq64(a0, splat64(v669 as u64));
												v672 = bic_r(v661, v671);
												v673 = any(&v672);
												if v673 {
													i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v661, a0, v514);
													v677 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v661, 80);
													break 'b105;
												} else {
													i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v661, v669, v514);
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
														{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v709); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
														break 'b137;
													} else {
														break 'b137;
													}
												}
												'b153: {
													v717 = i32ea1a5870e3dd0c(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v703, a0, v514, v689);
													v718 = cne_r(v717, splat(4294967295u32 as u32));
													v719 = v718;
													v720 = and_r(v703, v719);
													v721 = any(&v720);
													if v721 {
														'b158: {
															v723 = fla((cx.fp as u64).wrapping_add(43776), 80);
															v724 = (l64(a0)[first(&v720) & 7] as u64);
															v726 = eq64(a0, splat64(v724 as u64));
															v727 = bic_r(v720, v726);
															v728 = any(&v727);
															if v728 {
																i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, a0, v717);
																v738 = fla((cx.fp as u64).wrapping_add(55808), 80);
																cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															} else {
																i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, v724, v717);
																v742 = fla((cx.fp as u64).wrapping_add(55808), 80);
																cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															}
														}
														v745 = icef39646da4cb17a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, a0, v514, v717, v723, v689);
														v746 = bsl_r(v720, v745, v718);
														v731 = v746;
														break 'b153;
													} else {
														v731 = v718;
														break 'b153;
													}
												}
												'b164: {
													v732 = ceq_r(v731, R([vdupq_n_u32(0); 2]));
													v733 = v732;
													v734 = bic_r(v703, v733);
													v735 = any(&v734);
													if v735 {
														v748 = i09e62aac09fe8b2f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v734, a0, a1, v51, v514, v689);
														v750 = bsl_r(v734, ceq_r(v748, R([vdupq_n_u32(0); 2])), v732);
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
														v758 = i1c1daec298a9f31d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v755, a0, a1, v51, v689, (1i64 as i32));
														v760 = bsl_r(v755, ceq_r(v758, R([vdupq_n_u32(0); 2])), v753);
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
														v770 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v767, a0, a1, v689, v541, a3, a4, v691);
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
										v789 = orr_r(v515, ceq_r(v544, R([vdupq_n_u32(0); 2])));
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
																v817 = (l64(a0)[first(&v812) & 7] as u64);
																v819 = eq64(a0, splat64(v817 as u64));
																v820 = bic_r(v812, v819);
																v821 = any(&v820);
																if v821 {
																	i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v812, a0, v800);
																	v825 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v812, 80);
																	break 'b171;
																} else {
																	i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v812, v817, v800);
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
																			v866 = (l64(a0)[first(&v860) & 7] as u64);
																			v868 = eq64(a0, splat64(v866 as u64));
																			v869 = bic_r(v860, v868);
																			v870 = any(&v869);
																			if v870 {
																				i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, a0, v847);
																				v874 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			} else {
																				i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, v866, v847);
																				v878 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v860, 80);
																		v883 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v884 = bsl_r(v860, v883, v848);
																		v885 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, v864);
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
																								{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v908); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																								break 'b214;
																							} else {
																								break 'b214;
																							}
																						}
																						'b225: {
																							v916 = ie4b837a1accff499(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v902, a0, v864, splat(v888 as u32));
																							v917 = ceq_r(v916, splat(4294967295u32 as u32));
																							v919 = orr_r(v917, cge_r(v916, v529));
																							v920 = v919;
																							v921 = bic_r(v902, v920);
																							v922 = any(&v921);
																							if v922 {
																								'b233: {
																									v924 = i32ea1a5870e3dd0c(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v921, a0, v884, v916);
																									v925 = cne_r(v924, splat(4294967295u32 as u32));
																									v926 = v925;
																									v927 = and_r(v921, v926);
																									v928 = any(&v927);
																									if v928 {
																										'b238: {
																											v936 = fla((cx.fp as u64).wrapping_add(43776), 80);
																											v937 = (l64(a0)[first(&v927) & 7] as u64);
																											v939 = eq64(a0, splat64(v937 as u64));
																											v940 = bic_r(v927, v939);
																											v941 = any(&v940);
																											if v941 {
																												i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, a0, v924);
																												v949 = fla((cx.fp as u64).wrapping_add(55808), 80);
																												cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											} else {
																												i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, v937, v924);
																												v953 = fla((cx.fp as u64).wrapping_add(55808), 80);
																												cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											}
																										}
																										v956 = icef39646da4cb17a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, a0, v884, v924, v936, v916);
																										v957 = bsl_r(v927, v956, v925);
																										v944 = v957;
																										break 'b233;
																									} else {
																										v944 = v925;
																										break 'b233;
																									}
																								}
																								v946 = bsl_r(v921, ceq_r(v944, R([vdupq_n_u32(0); 2])), v919);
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
																								v959 = i09e62aac09fe8b2f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v933, a0, a1, v51, v507, v916);
																								v961 = bsl_r(v933, ceq_r(v959, R([vdupq_n_u32(0); 2])), v931);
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
																								v969 = i1c1daec298a9f31d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v966, a0, a1, v51, v916, (-1i64 as i32));
																								v971 = bsl_r(v966, ceq_r(v969, R([vdupq_n_u32(0); 2])), v964);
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
																								v981 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v978, a0, a1, v916, v543, a3, a4, v890);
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
																			{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v1021); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																			break 'b203;
																		} else {
																			break 'b203;
																		}
																	}
																	'b213: {
																		v1029 = i32ea1a5870e3dd0c(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1015, a0, v507, splat(v1001 as u32));
																		v1030 = cne_r(v1029, splat(4294967295u32 as u32));
																		v1031 = v1030;
																		v1032 = and_r(v1015, v1031);
																		v1033 = any(&v1032);
																		if v1033 {
																			'b215: {
																				v1035 = fla((cx.fp as u64).wrapping_add(43776), 80);
																				v1036 = (l64(a0)[first(&v1032) & 7] as u64);
																				v1038 = eq64(a0, splat64(v1036 as u64));
																				v1039 = bic_r(v1032, v1038);
																				v1040 = any(&v1039);
																				if v1040 {
																					i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, a0, v1029);
																					v1050 = fla((cx.fp as u64).wrapping_add(55808), 80);
																					cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				} else {
																					i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, v1036, v1029);
																					v1054 = fla((cx.fp as u64).wrapping_add(55808), 80);
																					cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				}
																			}
																			v1057 = icef39646da4cb17a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, a0, v507, v1029, v1035, splat(v1001 as u32));
																			v1058 = bsl_r(v1032, v1057, v1030);
																			v1043 = v1058;
																			break 'b213;
																		} else {
																			v1043 = v1030;
																			break 'b213;
																		}
																	}
																	'b222: {
																		v1044 = ceq_r(v1043, R([vdupq_n_u32(0); 2]));
																		v1045 = v1044;
																		v1046 = bic_r(v1015, v1045);
																		v1047 = any(&v1046);
																		if v1047 {
																			'b228: {
																				v1060 = i32ea1a5870e3dd0c(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1046, a0, v514, splat(v1001 as u32));
																				v1061 = cne_r(v1060, splat(4294967295u32 as u32));
																				v1062 = v1061;
																				v1063 = and_r(v1046, v1062);
																				v1064 = any(&v1063);
																				if v1064 {
																					'b236: {
																						v1072 = fla((cx.fp as u64).wrapping_add(43776), 80);
																						v1073 = (l64(a0)[first(&v1063) & 7] as u64);
																						v1075 = eq64(a0, splat64(v1073 as u64));
																						v1076 = bic_r(v1063, v1075);
																						v1077 = any(&v1076);
																						if v1077 {
																							i3f01deab6d6ef49a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, a0, v1060);
																							v1084 = fla((cx.fp as u64).wrapping_add(55808), 80);
																							cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						} else {
																							i68272e0bf3cc47f4(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, v1073, v1060);
																							v1088 = fla((cx.fp as u64).wrapping_add(55808), 80);
																							cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						}
																					}
																					v1091 = icef39646da4cb17a(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, a0, v514, v1060, v1072, splat(v1001 as u32));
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
																			v1094 = i09e62aac09fe8b2f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1069, a0, a1, v51, v507, splat(v1001 as u32));
																			v1096 = bsl_r(v1069, ceq_r(v1094, R([vdupq_n_u32(0); 2])), v1067);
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
																			v1104 = i1c1daec298a9f31d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1101, a0, a1, v51, splat(v1001 as u32), (-1i64 as i32));
																			v1106 = bsl_r(v1101, ceq_r(v1104, R([vdupq_n_u32(0); 2])), v1099);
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
																			v1116 = i2289715f9a7a8642(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1113, a0, a1, splat(v1001 as u32), v543, a3, a4, v1003);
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
			v58 = id60efb7a94d1e6e0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `semi_change_clear_items_n`, called.
pub(super) unsafe fn ifb76c0ca8293a693(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `text_len`, called.
pub(super) unsafe fn ifb9b3843eead2438(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (cx.fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (cx.fp as u64).wrapping_add(1024);
		v10 = i6c2de6dd20960d11(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (v10 != 4294967295u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v23 {
			(v13, v14) = (v10, 0u32);
			'l6: loop {
				v15 = v14.wrapping_add(v13);
				v16 = any(&v0);
				if v16 {
					'b12: {
						v27 = i6c2de6dd20960d11(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
						v28 = (v27 != 0u32);
						if v28 {
							v31 = (v27 != 4294967295u32);
							v34 = v31;
							break 'b12;
						} else {
							v34 = v28;
							break 'b12;
						}
					}
					if v34 {
						(v13, v14) = (v27, v15);
						continue 'l6;
					} else {
						v18 = v15;
						break 'b7;
					}
				} else {
					v18 = v15;
					break 'b7;
				}
			}
		} else {
			v18 = 0u32;
			break 'b7;
		}
	}
	return v18;
}

/// `pl_init`, called.
pub(super) unsafe fn ifba4bf7b49acecd5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v2: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	{ let i = words2(v23); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v27); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(408u32 as u32));
	{ let i = words2(v31); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v35 = add_r(a1, splat(16u32 as u32));
	{ let i = words2(v35); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v39); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(416u32 as u32));
	{ let i = words2(v43); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(a1, splat(420u32 as u32));
	{ let i = words2(v47); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words2(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words2(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words2(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words2(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words2(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words2(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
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

/// `layer_end`, called.
pub(super) unsafe fn ifbd28d874d0349d0(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `phase_encruns`, called.
pub(super) unsafe fn ifbdb9a0342d09b26(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v89: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v171: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v186: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v29 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(v27); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v30 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v36 = (l64(v31)[first(&v1) & 7] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			if2eef1d41fa99a17(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			i24327641c089232b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v36, v34, splat(0u32 as u32), 0u32);
			v47 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((cx.fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((cx.fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 2])));
			v94 = lda_u32(v54, v67);
			sta_u32(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((cx.fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((cx.fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = if2ae65f3b6798593(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v132, a0, v30, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = if2ae65f3b6798593(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v152, a0, v30, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v186 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v183, v186, v182, v181);
						continue 'l12;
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

/// `cache_find`, called.
pub(super) unsafe fn ifbe6ac1acf264180(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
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
			v32 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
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
						v55 = ie349f052558cd4b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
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
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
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

/// `enc_raw`, called.
pub(super) unsafe fn ifc049fe03765d303(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = lda_u32(a1, v0);
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u32(add64(a1, splat64(16u64 as u64)), v25);
			v30 = add_r(v29, a2);
			v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v25);
			v33 = iccacaa5464100f00(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v25, a0, v30, v32);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u32(a1, v38);
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(a1, splat64(12u64 as u64));
					v51 = lda_u32(v50, v44);
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 2]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words2(v67); let w1 = words2(v68); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = lda_u32(v50, v44);
					v73 = i43a050d0d47108d0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, v71, v72);
					v74 = iccacaa5464100f00(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, a0, v69, v73);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = lda_u32(a1, v81);
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = lda_u32(add64(a1, splat64(12u64 as u64)), v87);
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 2]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words2(v108); let w1 = words2(v109); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = lda_u32(a1, v118);
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = lda_u32(add64(a1, splat64(12u64 as u64)), v124);
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 2]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = lda_u32(add64(a1, splat64(12u64 as u64)), v149);
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

/// `probe_cmp`, called.
pub(super) unsafe fn ifc223f8a49416a69(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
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
					v27 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v17);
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

/// `k0_put`, called.
pub(super) unsafe fn ifc27126d1fd26956(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64).wrapping_add(3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i0b22cd33d5a386ae(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

/// `delta_runs_shape_of`, called.
pub(super) unsafe fn ifc2f35ed6fb87714(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `wave_gate_gate_items`'s chunk of every lane.
pub(super) unsafe fn ifc792b36c966d331(cx: Cx) {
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
	ic95b5fd81bb40592(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_free`, called.
pub(super) unsafe fn ifc7b29b995c31072(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = i52a0d111a1c9419b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let o = ld64n((cx.fp as u64).wrapping_add(9984) as u64); st64n((cx.fp as u64).wrapping_add(9984) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = ib40455bec05b9398(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, a0, a1, a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `sk_rank_put`, called.
pub(super) unsafe fn ifc8785e48fa36c0b(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `intern_scan_items_inner`, called.
pub(super) unsafe fn ifd01578104b43ba3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_bloom_hash`, called.
pub(super) unsafe fn ifd460f606b59149b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v34: R<4>;
	let mut v41: bool;
	let mut v36: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<4>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v65: u32;
	'b4: {
		v2 = k;
		v15 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v19 = lda_u32(add64(a1, cat_w(add_r(v15, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v20 = add_r(v15, splat(8u32 as u32));
		v24 = lda_u8(add64(a1, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v26 = iccacaa5464100f00(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v24);
		v28 = cgt_r(v19, splat(1u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			(v38, v39, v40) = (v29, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v38);
					if v41 {
						v49 = clt_r(splat(v39 as u32), v19);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							v57 = lda_u8(add64(a1, cat_w(add_r(v20, splat(v39 as u32)), R([vdupq_n_u32(0); 2]))), v50);
							v59 = iccacaa5464100f00(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a3, v57);
							v61 = i6718aa50523b671b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, 0u64, 0u32, v40, v59);
							v62 = bsl_w(v50, v61, v40);
							if v51 {
								v65 = v39.wrapping_add(1u32);
								(v38, v39, v40) = (v50, v65, v62);
								continue 'l3;
							} else {
								v43 = v62;
								break 'b9;
							}
						} else {
							v43 = v40;
							break 'b9;
						}
					} else {
						v43 = v40;
						break 'b9;
					}
				}
				v44 = i27ee31bcc8580aac(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, 0u64, 0u32, v43, 24301u64);
				v46 = bsl_w(v29, v44, v26);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = v26;
			break 'b4;
		}
	}
	v36 = ief47194ba37f02d6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v34);
	return v36;
}

