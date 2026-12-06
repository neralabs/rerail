//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67d4eb4b0f0fd2c8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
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
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = i48f87df6c69c9240(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = i9d04edb9b0aeec17(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = icd2233aab4dfa3d0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, v96, v97, v51);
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
										v123 = i2743c72a5bff3911(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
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
							v136 = ceq_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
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
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, a0, v144);
													v189 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, v181, v144);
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
									v169 = icd2233aab4dfa3d0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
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
										i530b81a84c75a56c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, a1, v51, v95);
										v227 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										i57cb098d71a341b7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v220, a1, v51, v95);
										v231 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v151, 368);
								iea935e9e94cf5ffc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, v218, v51, v169);
								v236 = i81516715428ca5e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v218);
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
																	v274 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v263, a0, v144, v239);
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
																				i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, a0, v274);
																				v297 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			} else {
																				i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, v285, v274);
																				v301 = fla((cx.fp as u64).wrapping_add(55808), 80);
																				cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v277, 80);
																				break 'b130;
																			}
																		}
																		v304 = if8de7fb2dfe643d9(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v277, a0, v144, v274, v284, v239);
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
														v307 = i0da0c57daee139ef(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v271, a0, a1, v51, v95, v239);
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
																	v330 = i62c1158204f0b76d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v325, a0, v329, v97, v51, v169, v95, v239, v217);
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
																v343 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v340, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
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
													v351 = i81516715428ca5e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v320, v218);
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
												v361 = i2743c72a5bff3911(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v356, a0, a1, v169, a2, a3, a4, v246);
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
						v371 = iba97195e5c00d2b0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v369, v370, v51);
						v373 = cne_r(v371, splat(4294967295u32 as u32));
						v374 = and_r(v108, v373);
						v375 = any(&v374);
						if v375 {
							v378 = fla((cx.fp as u64).wrapping_add(37376), 56);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v370), &v374, 56);
							v380 = fla((cx.fp as u64).wrapping_add(37384), 56);
							v381 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v386 = lda_u32(add64(v381, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v371)), R([vdupq_n_u32(0); 1]))), v374);
							v387 = i9c72a284999934f5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v374, v370, v371);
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
								v413 = i7cb11c82cca49967(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v393, a0, v412);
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
													v436 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v432, a0);
													v438 = ne64(v436, splat64(0u64 as u64));
													v439 = and_r(v432, v438);
													v440 = any(&v439);
													if v440 {
														{ let a = l64(add64(v436, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v439); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v447 = i9667d768e1c3d7ff(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v432, a0, a1, v413, v417);
													v449 = ceq_r(v447, R([vdupq_n_u32(0); 1]));
													v450 = and_r(v432, v449);
													v451 = bic_r(v432, v450);
													v452 = bic_r(v451, v418);
													v453 = any(&v452);
													if v453 {
														v456 = lda_u64(add64(v413, splat64(600u64 as u64)), v452);
														v462 = lda_u32(add64(v413, add64(v456, cat_w(mul_r(splat(4u32 as u32), v417), R([vdupq_n_u32(0); 1])))), v452);
														v463 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v452, a0, a1, v417, v462, a3, a4, v419);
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
										v522 = (l64(a0)[first(&v517) & 7] as u64);
										v524 = eq64(a0, splat64(v522 as u64));
										v525 = bic_r(v517, v524);
										v526 = any(&v525);
										if v526 {
											i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v517, a0, v507);
											v551 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v517, 80);
											break 'b57;
										} else {
											i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v517, v522, v507);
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
								v536 = cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v532.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v537 = bic_r(v496, v536);
								v539 = bsl_r(v537, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v540 = i7f798ab172a2584f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, a0);
								v541 = v539;
								v542 = i6f4655b33902086a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, v370, v541, v540);
								v543 = sub_r(R([vdupq_n_u32(0); 1]), v541);
								v544 = i6f4655b33902086a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v496, v370, v543, v540);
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
											v580 = (l64(a0)[first(&v568) & 7] as u64);
											v582 = eq64(a0, splat64(v580 as u64));
											v583 = bic_r(v568, v582);
											v584 = any(&v583);
											if v584 {
												i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, a0, v507);
												v588 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											} else {
												i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, v580, v507);
												v592 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v568, 368);
												break 'b78;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v568, 368);
										v596 = i81516715428ca5e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, v578);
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
															v618 = i0da0c57daee139ef(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v614, a0, a1, v51, v507, v599);
															v619 = ceq_r(v618, R([vdupq_n_u32(0); 1]));
															v620 = v619;
															v621 = bic_r(v614, v620);
															v622 = any(&v621);
															if v622 {
																v625 = ia736a1065cf9d55b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v621, a0, a1, v51, v599, (-1i64 as i32));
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
																v637 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v634, a0, a1, v599, v543, a3, a4, v601);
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
															v651 = i81516715428ca5e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v644, v578);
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
									v654 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v575, a0);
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
													i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v661, a0, v514);
													v677 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v661, 80);
													break 'b105;
												} else {
													i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v661, v669, v514);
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
														{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v709); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b137;
													} else {
														break 'b137;
													}
												}
												'b153: {
													v717 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v703, a0, v514, v689);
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
																i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, a0, v717);
																v738 = fla((cx.fp as u64).wrapping_add(55808), 80);
																cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															} else {
																i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, v724, v717);
																v742 = fla((cx.fp as u64).wrapping_add(55808), 80);
																cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v720, 80);
																break 'b158;
															}
														}
														v745 = if8de7fb2dfe643d9(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v720, a0, v514, v717, v723, v689);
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
														v748 = i0da0c57daee139ef(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v734, a0, a1, v51, v514, v689);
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
														v758 = ia736a1065cf9d55b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v755, a0, a1, v51, v689, (1i64 as i32));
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
														v770 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v767, a0, a1, v689, v541, a3, a4, v691);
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
																v817 = (l64(a0)[first(&v812) & 7] as u64);
																v819 = eq64(a0, splat64(v817 as u64));
																v820 = bic_r(v812, v819);
																v821 = any(&v820);
																if v821 {
																	i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v812, a0, v800);
																	v825 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v812, 80);
																	break 'b171;
																} else {
																	i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v812, v817, v800);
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
																				i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, a0, v847);
																				v874 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			} else {
																				i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, v866, v847);
																				v878 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v860, 80);
																				break 'b194;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v860, 80);
																		v883 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v884 = bsl_r(v860, v883, v848);
																		v885 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v860, v864);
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
																								{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v908); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b214;
																							} else {
																								break 'b214;
																							}
																						}
																						'b225: {
																							v916 = i306a6d991ee23869(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v902, a0, v864, splat(v888 as u32));
																							v917 = ceq_r(v916, splat(4294967295u32 as u32));
																							v919 = orr_r(v917, cge_r(v916, v529));
																							v920 = v919;
																							v921 = bic_r(v902, v920);
																							v922 = any(&v921);
																							if v922 {
																								'b233: {
																									v924 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v921, a0, v884, v916);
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
																												i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, a0, v924);
																												v949 = fla((cx.fp as u64).wrapping_add(55808), 80);
																												cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											} else {
																												i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, v937, v924);
																												v953 = fla((cx.fp as u64).wrapping_add(55808), 80);
																												cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v927, 80);
																												break 'b238;
																											}
																										}
																										v956 = if8de7fb2dfe643d9(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v927, a0, v884, v924, v936, v916);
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
																								v959 = i0da0c57daee139ef(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v933, a0, a1, v51, v507, v916);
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
																								v969 = ia736a1065cf9d55b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v966, a0, a1, v51, v916, (-1i64 as i32));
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
																								v981 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v978, a0, a1, v916, v543, a3, a4, v890);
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
																			{ let a = l64(add64(v654, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v1021); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b203;
																		} else {
																			break 'b203;
																		}
																	}
																	'b213: {
																		v1029 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1015, a0, v507, splat(v1001 as u32));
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
																					i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, a0, v1029);
																					v1050 = fla((cx.fp as u64).wrapping_add(55808), 80);
																					cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				} else {
																					i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, v1036, v1029);
																					v1054 = fla((cx.fp as u64).wrapping_add(55808), 80);
																					cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1032, 80);
																					break 'b215;
																				}
																			}
																			v1057 = if8de7fb2dfe643d9(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1032, a0, v507, v1029, v1035, splat(v1001 as u32));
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
																				v1060 = i774b6e44d7743f00(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1046, a0, v514, splat(v1001 as u32));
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
																							i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, a0, v1060);
																							v1084 = fla((cx.fp as u64).wrapping_add(55808), 80);
																							cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						} else {
																							i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, v1073, v1060);
																							v1088 = fla((cx.fp as u64).wrapping_add(55808), 80);
																							cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(55808), &v1063, 80);
																							break 'b236;
																						}
																					}
																					v1091 = if8de7fb2dfe643d9(Cx { fp: cx.fp.wrapping_add(47104), ..cx }, v1063, a0, v514, v1060, v1072, splat(v1001 as u32));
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
																			v1094 = i0da0c57daee139ef(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1069, a0, a1, v51, v507, splat(v1001 as u32));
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
																			v1104 = ia736a1065cf9d55b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1101, a0, a1, v51, splat(v1001 as u32), (-1i64 as i32));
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
																			v1116 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v1113, a0, a1, splat(v1001 as u32), v543, a3, a4, v1003);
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
			v58 = i9b92f9d015ae19f0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `rx_group_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67f471221091530a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v56: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v8 = fla((cx.fp as u64).wrapping_add(1536), 64);
	v9 = fla((cx.fp as u64).wrapping_add(8960), 40);
	cpy(at((cx.fp as u64).wrapping_add(8960), iota(0), 40), l64(a1), &v0, 24);
	v11 = fla((cx.fp as u64).wrapping_add(8984), 40);
	v13 = lda_u32(add64(a1, splat64(8u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v13, |j| (((cx.fp as u64).wrapping_add(8984)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(8988), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8988)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8992), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8992)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8996), 40);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8996)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(10240), 40);
	cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(8960), &v0, 40);
	v23 = fla((cx.fp as u64).wrapping_add(3584), 40);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(10240), &v0, 40);
	cpy(at((cx.fp as u64).wrapping_add(1536), iota(0), 64), at((cx.fp as u64).wrapping_add(3584), iota(0), 40), &v0, 40);
	v26 = fla((cx.fp as u64).wrapping_add(1576), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1576)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(1580), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1580)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(1584), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1584)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(1588), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1588)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(1596), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(1596)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1592), 64);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1592)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(4864), 40);
	cpy(at((cx.fp as u64).wrapping_add(8960), iota(0), 40), l64(a0), &v0, 24);
	v41 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64).wrapping_add(8984)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8988)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8992)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8996)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(8960), &v0, 40);
	v47 = fla((cx.fp as u64).wrapping_add(6144), 40);
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(10240), &v0, 40);
	cpyb((cx.fp as u64).wrapping_add(4864), (cx.fp as u64).wrapping_add(6144), &v0, 40);
	v50 = ieef947afae888aba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, v38);
	(v52, v53) = (v0, v50);
	'l1: loop {
		'b6: {
			v54 = any(&v52);
			if v54 {
				v59 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v53.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v60 = and_r(v52, v59);
				v61 = any(&v60);
				if v61 {
					ic14bf34027242db4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v60, v8, v53, a1);
					if v61 {
						v68 = ieef947afae888aba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v60, v38);
						(v52, v53) = (v60, v68);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v56 = ld_u32(((cx.fp as u64).wrapping_add(1588)) as *const u8, iota(0), 64);
		return v56;
	}
}

/// `k0_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6826a8b390d71c38(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) {
	let mut v6: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words1(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										ic3c9c5b1021de3fe(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `state_layers`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i687639289443c65c(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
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
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a2)[first(&v1) & 7] as u64);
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
							v45 = (l64(a0)[first(&v35) & 7] as u64);
							v47 = eq64(a0, splat64(v45 as u64));
							v48 = bic_r(v35, v47);
							v49 = any(&v48);
							if v49 {
								i247395ee77e04c5d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, a0, v27);
								v53 = fla((cx.fp as u64).wrapping_add(18432), 80);
								cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v35, 80);
								break 'b11;
							} else {
								i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v35, v45, v27);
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
			v22 = ib9e689b742ac8574(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, v14);
			v24 = splat(v22 as u32);
			break 'b4;
		}
	}
	return v24;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b40675e9aa9406(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v4: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v43: bool;
	let mut v35: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v41: bool;
	'b3: {
		v4 = k;
		v13 = (cx.fp as u64).wrapping_add(14336);
		i06384c6d80f73bdf(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v21, v18);
		v24 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v27 = (((v22.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v28 = (((v19 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v28);
		v30 = v27.wrapping_add(12u64);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		if ((v31 >= v18)) {
			v43 = false;
			break 'b3;
		} else {
			v35 = 16u32.wrapping_mul(v31);
			(((v30 as u64)) as *mut u32).write_unaligned(v35);
			v37 = v27.wrapping_add(16u64);
			v38 = (((v37 as u64)) as *const u32).read_unaligned();
			(((v37 as u64)) as *mut u32).write_unaligned(((v38 ^ 1u32)));
			v41 = (v35 < v18);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68c7729e9e6f6c14(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v15: i64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: u64;
	let mut v105: u64;
	let mut v107: i64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v159: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v232: R<1>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v26); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v28 = lda_u32(v25, v3);
		v30 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v28); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
		v34 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v35 = add64(a0, splat64(248u64 as u64));
		v36 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v37 = (l64(v35)[first(&v3) & 7] as u64);
		v39 = eq64(v35, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			ia87caa339fd1ec17(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v35, v33, v30);
			v44 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			i5775a9328d50cf16(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v37, v33, v30);
			v48 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v3, 32);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = i9dcf62a1f2566915(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v63, a0, v34, splat(0u32 as u32));
			v68 = i9dcf62a1f2566915(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v63, a0, v34, sub_r(v53, splat(1u32 as u32)));
			v69 = i9711bf3ab9c04d1a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i9dcf62a1f2566915(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v73, a0, v34, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = fla((cx.fp as u64).wrapping_add(16384), 16);
		v85 = (!0u64);
		v86 = (cx.fp as u64).wrapping_add(22528);
		v87 = v86.wrapping_add(0u64);
		(((v87 as u64)) as *mut u64).write_unaligned(v85);
		v89 = v86.wrapping_add(8u64);
		(((v89 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v91 = (cx.fp as u64).wrapping_add(16896);
		core::ptr::copy((v86 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16384), iota(0), 16), [(v91 as u64); 8], &v63, 16);
		v95 = (((v91.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v97 = (((v91.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v98 = fla((cx.fp as u64).wrapping_add(17408), 16);
		(((v87 as u64)) as *mut u64).write_unaligned(0u64);
		(((v89 as u64)) as *mut i64).write_unaligned(v70);
		v101 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v86 as u64) as *const u8, (v101 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 16), [(v101 as u64); 8], &v63, 16);
		v105 = (((v101.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v107 = (((v101.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), splat64(v95 as u64), splat64(v97 as u64), splat64(v105 as u64), splat64(v107 as u64));
		'l9: loop {
			'b14: {
				v119 = any(&v109);
				if v119 {
					v176 = clt_r(v110, v59);
					v177 = and_r(v109, v176);
					v178 = any(&v177);
					if v178 {
						v181 = i9dcf62a1f2566915(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v177, a0, v34, v110);
						v183 = lt64s(v181, v111);
						v184 = bic_r(v177, v183);
						v186 = bsl_w(v177, bsl_w(v184, v111, v181), v111);
						v188 = lt64s(v112, v181);
						v189 = bic_r(v177, v188);
						v191 = bsl_w(v177, bsl_w(v189, v112, v181), v112);
						v192 = ceq_r(v110, splat(0u32 as u32));
						v195 = orr_r(v192, ne64(v181, v113));
						v196 = bic_r(v177, v195);
						v199 = bsl_r(v177, add_r(v114, bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32))), v114);
						v200 = bsl_w(v177, v181, v113);
						v201 = fla((cx.fp as u64).wrapping_add(19200), 16);
						v202 = fla((cx.fp as u64).wrapping_add(19712), 16);
						i56a74e98ed02d5bd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v177, v181, v66, v110, v69);
						v204 = fla((cx.fp as u64).wrapping_add(26624), 16);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(26624), &v177, 16);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(19712), &v177, 16);
						v207 = fla((cx.fp as u64).wrapping_add(20224), 16);
						iba3d60b0924ffdbe(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v177, v84, v201);
						v209 = fla((cx.fp as u64).wrapping_add(23552), 16);
						cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(20224), &v177, 16);
						v213 = ld_u64(((cx.fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((cx.fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v177, v213, v115);
						v217 = bsl_w(v177, v215, v116);
						v218 = fla((cx.fp as u64).wrapping_add(20736), 16);
						i667ee7253273075a(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v177, v98, v201);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(20736), &v177, 16);
						v223 = ld_u64(((cx.fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v225 = ld_u64(((cx.fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v226 = bsl_w(v177, v223, v117);
						v227 = bsl_w(v177, v225, v118);
						v228 = bic_r(v177, v62);
						v229 = any(&v228);
						if v229 {
							v232 = add_r(v110, splat(1u32 as u32));
							(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v228, v232, v186, v191, v200, v199, v216, v217, v226, v227);
							continue 'l9;
						} else {
							(v121, v122, v123, v124, v125, v126, v127) = (v186, v191, v216, v217, v226, v227, v199);
							break 'b14;
						}
					} else {
						(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
						break 'b14;
					}
				} else {
					(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
					break 'b14;
				}
			}
			v128 = fla((cx.fp as u64).wrapping_add(22016), 104);
			cpy(at((cx.fp as u64).wrapping_add(22016), iota(0), 104), l64(v35), &v63, 104);
			v130 = fla((cx.fp as u64).wrapping_add(22060), 104);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v133 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v134 = fla((cx.fp as u64).wrapping_add(22108), 104);
			v135 = ld_u32(((cx.fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v139 = add_r(v131, mul_r(add_r(mul_r(v133, v135), v27), splat(64u32 as u32)));
			v140 = lda_u64(v35, v63);
			sta_u64(add64(v140, cat_w(v139, R([vdupq_n_u32(0); 1]))), v63, v121);
			v144 = lda_u64(v35, v63);
			sta_u64(add64(v144, cat_w(add_r(v139, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v122);
			v149 = lda_u64(v35, v63);
			sta_u64(add64(v149, cat_w(add_r(v139, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v123);
			v154 = lda_u64(v35, v63);
			sta_u64(add64(v154, cat_w(add_r(v139, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v124);
			v159 = lda_u64(v35, v63);
			sta_u64(add64(v159, cat_w(add_r(v139, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v125);
			v164 = lda_u64(v35, v63);
			sta_u64(add64(v164, cat_w(add_r(v139, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v126);
			v169 = lda_u64(v35, v63);
			sta_u32(add64(v169, cat_w(add_r(v139, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v127);
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68daf5913e2a9a3c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = i1c8d8313a4aa36b7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v39); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i692c48c5a292939b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v24: R<1>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = lda_u64(add64(a0, splat64(280u64 as u64)), v29);
					v36 = (4u32.wrapping_mul(v17) as u64);
					v40 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a1, a2, and_r((lo::<1, 2>(shr64(v34, (v36 as u32) % 64))), splat(15u32 as u32)));
					v41 = i64b6e3dc4727f8fc(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a0, v17);
					v43 = ne64(v40, v41);
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, v41);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i694cac7f7ccb444b(cx: Cx) {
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
	i8999221ef6415bf3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6951f81a3737cc38(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 368);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6196), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6200), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6204), 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6192), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6208), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6212), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6216), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6220), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6224), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6228), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6240), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6248), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6064), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6184), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6188), 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6152), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6160), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6168), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla((cx.fp as u64).wrapping_add(6176), 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla((cx.fp as u64).wrapping_add(17920), 368);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(5888), &v3, 368);
	return ;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6974d22e90a004b7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29) = (v0, 0u32, splat(v10 as u32), v4);
			'l3: loop {
				'b7: {
					v31 = 1200u32.wrapping_add(16u32.wrapping_mul(v27));
					v35 = lda_u32(add64(a0, splat64(((v31.wrapping_add(0u32) as u64)) as u64)), v26);
					v36 = cne_r(v35, splat(0u32 as u32));
					v39 = and_r(v36, eq64(cat_w(v35, R([vdupq_n_u32(0); 1])), a1));
					v40 = v39;
					v41 = and_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, splat64(((v31.wrapping_add(4u32) as u64)) as u64)), v41);
						v54 = bsl_r(v41, ceq_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), a2), v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				'b12: {
					v58 = v57;
					v59 = and_r(v26, v58);
					v60 = bsl_r(v59, splat(v27 as u32), v28);
					v61 = orr_r(v29, v59);
					v62 = bic_r(v26, v61);
					v63 = any(&v62);
					if v63 {
						v65 = v27.wrapping_add(1u32);
						if v63 {
							if ((v65 < 99u32)) {
								(v26, v27, v28, v29) = (v62, v65, v60, v61);
								continue 'l3;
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
				v44 = bic_r(v0, v61);
				v45 = bsl_r(v44, splat(4294967295u32 as u32), v60);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = ibc16e714f0e02262(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

