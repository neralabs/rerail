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
pub(super) unsafe fn i4ea2d9a1d54701d2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v373: R<2>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v393: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<1>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v411: bool;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v426: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v501: R<2>;
	let mut v502: u64;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v509: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v436: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v531: R<2>;
	let mut v535: R<2>;
	let mut v510: R<2>;
	let mut v512: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v457: R<1>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v228: bool;
	let mut v568: R<2>;
	let mut v572: R<2>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v644: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v583: bool;
	let mut v647: R<2>;
	let mut v648: u64;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v645: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v656: R<2>;
	let mut v660: R<2>;
	let mut v672: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v266: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v267: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v282: R<2>;
	let mut v286: R<2>;
	let mut v279: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v693: R<2>;
	let mut v694: u64;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v701: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v336: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v708: R<2>;
	let mut v712: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v718: R<1>;
	let mut v720: R<1>;
	let mut v723: R<1>;
	let mut v771: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v631: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: bool;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v733: R<1>;
	let mut v786: R<2>;
	let mut v787: u64;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: bool;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v795: R<2>;
	let mut v799: R<2>;
	let mut v807: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v821: bool;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v961: R<1>;
	let mut v962: u32;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v754: R<1>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: u64;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: bool;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v966: bool;
	let mut v843: R<2>;
	let mut v847: R<2>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v851: R<1>;
	let mut v853: R<1>;
	let mut v854: u32;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v858: bool;
	let mut v987: R<2>;
	let mut v988: u64;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v995: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v1002: R<2>;
	let mut v1006: R<2>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v863: R<1>;
	let mut v864: R<2>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v1019: R<1>;
	let mut v883: R<2>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: bool;
	let mut v892: R<1>;
	let mut v1024: R<2>;
	let mut v1025: u64;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: bool;
	let mut v1032: R<1>;
	let mut v1020: R<1>;
	let mut v1021: R<1>;
	let mut v1022: bool;
	let mut v897: R<2>;
	let mut v898: u64;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v905: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v1036: R<2>;
	let mut v1040: R<2>;
	let mut v1033: R<1>;
	let mut v1046: R<1>;
	let mut v1048: R<1>;
	let mut v1051: R<1>;
	let mut v910: R<2>;
	let mut v914: R<2>;
	let mut v907: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v925: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: bool;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v1056: R<1>;
	let mut v1058: R<1>;
	let mut v1061: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v935: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: bool;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1075: R<1>;
	let mut v1076: bool;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v949: R<1>;
	let mut v950: bool;
	let mut v1082: u32;
	let mut v956: u32;
	'b5: {
		v2 = k;
		v13 = 0u32;
		v31 = add64(a0, splat64(184u64 as u64));
		v32 = lda_u64(v31, v2);
		v33 = add64(a0, splat64(176u64 as u64));
		v34 = lda_u64(v33, v2);
		v38 = lda_u32(add64(v34, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = i66332c11ea42863d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			'b8: {
				v46 = lda_u64(v33, v43);
				v48 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v50 = lda_u32(add64(v46, v48), v43);
				v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v55 = and_r(v43, v54);
				v56 = any(&v55);
				if v56 {
					'b11: {
						v61 = lda_u64(v33, v55);
						v63 = lda_u32(add64(v61, v48), v55);
						v65 = and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v66 = add64(a0, splat64(192u64 as u64));
						v67 = lda_u64(v66, v55);
						v68 = lda_u64(v66, v55);
						v69 = add64(a0, splat64(200u64 as u64));
						v70 = lda_u32(v69, v55);
						v72 = lda_u32(add64(v68, splat64(324u64 as u64)), v55);
						v79 = lda_u32(add64(v67, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v72, v70), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v55);
						v81 = i881eafbe9865d010(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = iac0cc7943ccca64b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
						v86 = ceq_r(v81, splat(4294967295u32 as u32));
						v87 = and_r(v55, v86);
						v88 = any(&v87);
						if v88 {
							'b14: {
								v98 = cne_r(v84, splat(4294967295u32 as u32));
								v99 = and_r(v87, v98);
								v100 = bic_r(v87, v98);
								v101 = any(&v99);
								if v101 {
									v109 = i505b6fa9bad38695(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
									v112 = v109;
									break 'b14;
								} else {
									v112 = splat(v13 as u32);
									break 'b14;
								}
							}
							v114 = bsl_r(v87, bsl_r(v100, splat(0u32 as u32), v112), splat(0u32 as u32));
							v115 = orr_r(v42, v87);
							(v104, v105) = (v115, v114);
							break 'b11;
						} else {
							(v104, v105) = (v42, splat(0u32 as u32));
							break 'b11;
						}
					}
					v106 = bic_r(v55, v104);
					v107 = any(&v106);
					if v107 {
						v117 = lda_u64(v33, v106);
						v119 = lda_u32(add64(v117, v48), v106);
						v122 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v119.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v123 = lda_u64(v31, v106);
						v130 = lda_u32(add64(v123, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v39), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
						v131 = ceq_r(v130, splat(4294967295u32 as u32));
						v133 = and_r(v122, v131);
						v134 = and_r(v106, v133);
						v135 = bsl_r(v134, splat(0u32 as u32), v105);
						v136 = orr_r(v104, v134);
						v137 = bic_r(v106, v136);
						v138 = any(&v137);
						if v138 {
							'b31: {
								v141 = v122;
								v142 = and_r(v137, v141);
								v143 = bic_r(v137, v141);
								v144 = any(&v142);
								if v144 {
									v147 = v131;
									v148 = bic_r(v142, v147);
									v149 = any(&v148);
									if v149 {
										'b45: {
											v166 = fla((cx.fp as u64).wrapping_add(41216), 80);
											v167 = (l64(a0)[first(&v148) & 15] as u64);
											v169 = eq64(a0, splat64(v167 as u64));
											v170 = bic_r(v148, v169);
											v171 = any(&v170);
											if v171 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, a0, v130);
												v175 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v148, 80);
												break 'b45;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, v167, v130);
												v179 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v148, 80);
												break 'b45;
											}
										}
										v183 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v184 = bsl_r(v148, v183, splat(0u32 as u32));
										v152 = v184;
										break 'b31;
									} else {
										v152 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v152 = splat(v13 as u32);
									break 'b31;
								}
							}
							'b46: {
								v153 = bsl_r(v143, splat(0u32 as u32), v152);
								v154 = lda_u64(v31, v137);
								v155 = iac0cc7943ccca64b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v154, v83, v39);
								v156 = lda_u64(v33, v137);
								v158 = lda_u32(add64(v156, v48), v137);
								v161 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v158.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v162 = v161;
								v163 = and_r(v137, v162);
								v164 = any(&v163);
								if v164 {
									v186 = lda_u64(v66, v163);
									v187 = lda_u64(v66, v163);
									v188 = lda_u32(v69, v163);
									v190 = lda_u32(add64(v187, splat64(324u64 as u64)), v163);
									v197 = lda_u32(add64(v186, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, v188), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v163);
									v200 = bsl_r(v163, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v161);
									v203 = v200;
									break 'b46;
								} else {
									v203 = v161;
									break 'b46;
								}
							}
							'b60: {
								v204 = fla((cx.fp as u64).wrapping_add(11520), 352);
								v205 = fla((cx.fp as u64).wrapping_add(22784), 352);
								v206 = (l64(a0)[first(&v137) & 15] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v137, v208);
								v210 = any(&v209);
								if v210 {
									i5a95244bfe2cbeda(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
									v213 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								} else {
									ic788a7a28b99f9cd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v206, a1, v39, v81);
									v217 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v221 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v204);
							(v223, v224, v225, v226, v227) = (v137, v221, v136, splat(0u32 as u32), v135);
							'l66: loop {
								'b78: {
									v228 = any(&v223);
									if v228 {
										v237 = cne_r(v224, splat(4294967295u32 as u32));
										v238 = and_r(v223, v237);
										v239 = any(&v238);
										if v239 {
											'b94: {
												v242 = and_r(v238, v141);
												v243 = any(&v242);
												if v243 {
													'b105: {
														v246 = cge_r(v224, v153);
														v247 = v246;
														v248 = bic_r(v242, v247);
														v249 = any(&v248);
														if v249 {
															'b116: {
																v259 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v248, a0, v130, v224);
																v260 = cne_r(v259, splat(4294967295u32 as u32));
																v261 = v260;
																v262 = and_r(v248, v261);
																v263 = any(&v262);
																if v263 {
																	'b125: {
																		v269 = fla((cx.fp as u64).wrapping_add(41728), 80);
																		v270 = (l64(a0)[first(&v262) & 15] as u64);
																		v272 = eq64(a0, splat64(v270 as u64));
																		v273 = bic_r(v262, v272);
																		v274 = any(&v273);
																		if v274 {
																			i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v259);
																			v282 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		} else {
																			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, v270, v259);
																			v286 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		}
																	}
																	v289 = i003825dcff40d609(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v130, v259, v269, v224);
																	v290 = bsl_r(v262, v289, v260);
																	v277 = v290;
																	break 'b116;
																} else {
																	v277 = v260;
																	break 'b116;
																}
															}
															v279 = bsl_r(v248, ceq_r(v277, R([vdupq_n_u32(0); 1])), v246);
															v266 = v279;
															break 'b105;
														} else {
															v266 = v246;
															break 'b105;
														}
													}
													v267 = bsl_r(v242, v266, v122);
													v252 = v267;
													break 'b94;
												} else {
													v252 = v122;
													break 'b94;
												}
											}
											'b119: {
												v253 = v252;
												v254 = and_r(v238, v253);
												v255 = bic_r(v238, v254);
												v256 = bic_r(v255, v225);
												v257 = any(&v256);
												if v257 {
													v292 = ibd857760f55806b0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v256, a0, a1, v39, v81, v224);
													v294 = ceq_r(v292, R([vdupq_n_u32(0); 1]));
													v295 = and_r(v256, v294);
													v296 = orr_r(v254, v295);
													v297 = bic_r(v256, v296);
													v298 = bic_r(v297, v225);
													v299 = any(&v298);
													if v299 {
														'b137: {
															v308 = cne_r(v155, splat(4294967295u32 as u32));
															v309 = v308;
															v310 = and_r(v298, v309);
															v311 = any(&v310);
															if v311 {
																v314 = lda_u64(v31, v310);
																v315 = ia58cbbc2656e403b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v310, a0, v314, v83, v39, v155, v81, v224, v203);
																v317 = bsl_r(v310, ceq_r(v315, R([vdupq_n_u32(0); 1])), v308);
																v320 = v317;
																break 'b137;
															} else {
																v320 = v308;
																break 'b137;
															}
														}
														v321 = v320;
														v322 = and_r(v298, v321);
														v323 = orr_r(v296, v322);
														v324 = bic_r(v298, v323);
														v325 = bic_r(v324, v225);
														v326 = any(&v325);
														if v326 {
															v328 = ib26621d4b9c142d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v325, a0, a1, v224, splat((1i64 as i32) as u32), a3, a4, v226);
															v329 = bsl_r(v325, v328, v226);
															if a2 {
																v332 = bsl_r(v325, v328, v227);
																v333 = orr_r(v225, v325);
																(v302, v303, v304) = (v333, v329, v332);
																break 'b119;
															} else {
																(v302, v303, v304) = (v225, v329, v227);
																break 'b119;
															}
														} else {
															(v302, v303, v304) = (v225, v226, v227);
															break 'b119;
														}
													} else {
														(v302, v303, v304) = (v225, v226, v227);
														break 'b119;
													}
												} else {
													(v302, v303, v304) = (v225, v226, v227);
													break 'b119;
												}
											}
											v305 = bic_r(v238, v302);
											v306 = any(&v305);
											if v306 {
												v336 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v305, v204);
												(v223, v224, v225, v226, v227) = (v305, v336, v302, v303, v304);
												continue 'l66;
											} else {
												(v230, v231, v232) = (v302, v303, v304);
												break 'b78;
											}
										} else {
											(v230, v231, v232) = (v225, v226, v227);
											break 'b78;
										}
									} else {
										(v230, v231, v232) = (v225, v226, v227);
										break 'b78;
									}
								}
								v233 = bic_r(v137, v230);
								v234 = any(&v233);
								if v234 {
									'b108: {
										v340 = cne_r(v155, splat(4294967295u32 as u32));
										v341 = and_r(v233, v340);
										v342 = bic_r(v233, v340);
										v343 = any(&v341);
										if v343 {
											v346 = i505b6fa9bad38695(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v341, a0, a1, v155, a2, a3, a4, v231);
											v349 = v346;
											break 'b108;
										} else {
											v349 = splat(v13 as u32);
											break 'b108;
										}
									}
									v351 = bsl_r(v233, bsl_r(v342, v231, v349), v232);
									v352 = orr_r(v230, v233);
									(v91, v92, v93) = (v352, v351, v231);
									break 'b8;
								} else {
									(v91, v92, v93) = (v230, v232, v231);
									break 'b8;
								}
							}
						} else {
							(v91, v92, v93) = (v136, v135, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v91, v92, v93) = (v104, v105, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v91, v92, v93) = (v42, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v94 = bic_r(v43, v91);
			v95 = any(&v94);
			if v95 {
				'b23: {
					v354 = lda_u64(v31, v94);
					v355 = add64(a0, splat64(208u64 as u64));
					v356 = id44d09c2ee8ed04f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v354, v355, v39);
					v358 = cne_r(v356, splat(4294967295u32 as u32));
					v359 = and_r(v94, v358);
					v360 = any(&v359);
					if v360 {
						v363 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v359, 48);
						v365 = fla((cx.fp as u64).wrapping_add(35336), 48);
						v366 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v368 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v356));
						v371 = lda_u32(add64(v366, cat_w(v368, R([vdupq_n_u32(0); 1]))), v359);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v359, 48);
						v373 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
						v377 = lda_u32(add64(v373, cat_w(add_r(v368, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v359);
						v379 = cge_r(v371, v377);
						v380 = and_r(v359, v379);
						v381 = bsl_r(v380, splat(0u32 as u32), v92);
						v382 = orr_r(v91, v380);
						v383 = bic_r(v359, v382);
						v384 = any(&v383);
						if v384 {
							v393 = fla((cx.fp as u64).wrapping_add(40960), 48);
							cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v355), &v383, 48);
							v395 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
							v396 = fla((cx.fp as u64).wrapping_add(40984), 48);
							v397 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
							v402 = lda_u32(add64(v395, mul64(cat_w(add_r(v397, v356), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v383);
							v403 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v383, a0, v402);
							(v406, v407, v408, v409, v410) = (v383, v371, v382, v93, v381);
							'l26: loop {
								'b42: {
									v411 = any(&v406);
									if v411 {
										v421 = clt_r(v407, v377);
										v422 = and_r(v406, v421);
										v423 = any(&v422);
										if v423 {
											'b56: {
												v426 = i9ee82fee0478fab8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v422, a0, a1, v403, v407);
												v428 = ceq_r(v426, R([vdupq_n_u32(0); 1]));
												v429 = and_r(v422, v428);
												v430 = bic_r(v422, v429);
												v431 = bic_r(v430, v408);
												v432 = any(&v431);
												if v432 {
													v436 = lda_u64(add64(v403, splat64(600u64 as u64)), v431);
													v442 = lda_u32(add64(v403, add64(v436, cat_w(mul_r(splat(4u32 as u32), v407), R([vdupq_n_u32(0); 1])))), v431);
													v443 = ib26621d4b9c142d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v431, a0, a1, v407, v442, a3, a4, v409);
													v444 = bsl_r(v431, v443, v409);
													if a2 {
														v453 = bsl_r(v431, v443, v410);
														v454 = orr_r(v408, v431);
														(v447, v448, v449) = (v454, v444, v453);
														break 'b56;
													} else {
														(v447, v448, v449) = (v408, v444, v410);
														break 'b56;
													}
												} else {
													(v447, v448, v449) = (v408, v409, v410);
													break 'b56;
												}
											}
											v450 = bic_r(v422, v447);
											v451 = any(&v450);
											if v451 {
												v457 = add_r(v407, splat(1u32 as u32));
												(v406, v407, v408, v409, v410) = (v450, v457, v447, v448, v449);
												continue 'l26;
											} else {
												(v413, v414, v415) = (v447, v448, v449);
												break 'b42;
											}
										} else {
											(v413, v414, v415) = (v408, v409, v410);
											break 'b42;
										}
									} else {
										(v413, v414, v415) = (v408, v409, v410);
										break 'b42;
									}
								}
								v416 = bic_r(v383, v413);
								v417 = bsl_r(v416, v414, v415);
								v418 = orr_r(v413, v416);
								(v387, v388, v389) = (v418, v417, v414);
								break 'b23;
							}
						} else {
							(v387, v388, v389) = (v382, v381, v93);
							break 'b23;
						}
					} else {
						(v387, v388, v389) = (v91, v92, v93);
						break 'b23;
					}
				}
				v390 = bic_r(v94, v387);
				v391 = any(&v390);
				if v391 {
					v460 = fla((cx.fp as u64).wrapping_add(35328), 48);
					cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v355), &v390, 48);
					v462 = fla((cx.fp as u64).wrapping_add(35360), 48);
					v463 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
					v464 = cle_r(v463, splat(1u32 as u32));
					v465 = v464;
					v466 = bic_r(v390, v465);
					v467 = fla((cx.fp as u64).wrapping_add(35364), 48);
					v468 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
					v472 = ceq_r(orr_r(v464, ceq_r(v468, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v473 = and_r(v390, v472);
					v474 = bsl_r(v473, splat(0u32 as u32), v388);
					v475 = orr_r(v387, v473);
					v476 = bic_r(v390, v475);
					v477 = any(&v476);
					if v477 {
						'b51: {
							v480 = lda_u64(v31, v476);
							v481 = mul_r(splat(8u32 as u32), v39);
							v487 = lda_u32(add64(v480, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v481, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v476);
							v488 = lda_u64(v31, v476);
							v494 = lda_u32(add64(v488, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v481, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v476);
							v495 = ceq_r(v487, splat(4294967295u32 as u32));
							v496 = v495;
							v497 = bic_r(v476, v496);
							v498 = any(&v497);
							if v498 {
								'b57: {
									v501 = fla((cx.fp as u64).wrapping_add(41216), 80);
									v502 = (l64(a0)[first(&v497) & 15] as u64);
									v504 = eq64(a0, splat64(v502 as u64));
									v505 = bic_r(v497, v504);
									v506 = any(&v505);
									if v506 {
										i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, a0, v487);
										v531 = fla((cx.fp as u64).wrapping_add(53248), 80);
										cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v497, 80);
										break 'b57;
									} else {
										ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, v502, v487);
										v535 = fla((cx.fp as u64).wrapping_add(53248), 80);
										cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v497, 80);
										break 'b57;
									}
								}
								v539 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v540 = bsl_r(v497, v539, splat(0u32 as u32));
								v509 = v540;
								break 'b51;
							} else {
								v509 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b65: {
							v510 = lda_u64(v33, v476);
							v512 = lda_u32(add64(v510, v48), v476);
							v516 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v512.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v517 = bic_r(v476, v516);
							v519 = bsl_r(v517, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v520 = i2f05e6e0ab8204f0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, a0);
							v521 = v519;
							v522 = i323c276acf11c24d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v521, v520);
							v523 = sub_r(R([vdupq_n_u32(0); 1]), v521);
							v524 = i323c276acf11c24d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v523, v520);
							v526 = ceq_r(v494, splat(4294967295u32 as u32));
							v527 = and_r(v476, v526);
							v528 = any(&v527);
							if v528 {
								v544 = orr_r(v495, ceq_r(v524, R([vdupq_n_u32(0); 1])));
								v545 = and_r(v527, v544);
								v546 = bsl_r(v545, splat(0u32 as u32), v474);
								v547 = orr_r(v475, v545);
								v548 = bic_r(v527, v547);
								v549 = any(&v548);
								if v549 {
									'b73: {
										v558 = fla((cx.fp as u64).wrapping_add(11776), 352);
										v559 = fla((cx.fp as u64).wrapping_add(23040), 352);
										v560 = (l64(a0)[first(&v548) & 15] as u64);
										v562 = eq64(a0, splat64(v560 as u64));
										v563 = bic_r(v548, v562);
										v564 = any(&v563);
										if v564 {
											i323494ad6e2f9389(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, v487);
											v568 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										} else {
											i9148c3092aca6e5b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v560, v487);
											v572 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										}
									}
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v548, 352);
									v576 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v558);
									(v578, v579, v580, v581, v582) = (v548, v576, v547, v389, v546);
									'l79: loop {
										'b99: {
											v583 = any(&v578);
											if v583 {
												v593 = cne_r(v579, splat(4294967295u32 as u32));
												v594 = and_r(v578, v593);
												v595 = any(&v594);
												if v595 {
													'b120: {
														v598 = ibd857760f55806b0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v594, a0, a1, v39, v487, v579);
														v599 = ceq_r(v598, R([vdupq_n_u32(0); 1]));
														v600 = v599;
														v601 = bic_r(v594, v600);
														v602 = any(&v601);
														if v602 {
															v605 = id9129144a87983ee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v601, a0, a1, v39, v579, (-1i64 as i32));
															v607 = bsl_r(v601, ceq_r(v605, R([vdupq_n_u32(0); 1])), v599);
															v610 = v607;
															break 'b120;
														} else {
															v610 = v599;
															break 'b120;
														}
													}
													'b140: {
														v611 = v610;
														v612 = and_r(v594, v611);
														v613 = bic_r(v594, v612);
														v614 = bic_r(v613, v580);
														v615 = any(&v614);
														if v615 {
															v617 = ib26621d4b9c142d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v614, a0, a1, v579, v523, a3, a4, v581);
															v618 = bsl_r(v614, v617, v581);
															if a2 {
																v627 = bsl_r(v614, v617, v582);
																v628 = orr_r(v580, v614);
																(v621, v622, v623) = (v628, v618, v627);
																break 'b140;
															} else {
																(v621, v622, v623) = (v580, v618, v582);
																break 'b140;
															}
														} else {
															(v621, v622, v623) = (v580, v581, v582);
															break 'b140;
														}
													}
													v624 = bic_r(v594, v621);
													v625 = any(&v624);
													if v625 {
														v631 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v624, v558);
														(v578, v579, v580, v581, v582) = (v624, v631, v621, v622, v623);
														continue 'l79;
													} else {
														(v585, v586, v587) = (v621, v622, v623);
														break 'b99;
													}
												} else {
													(v585, v586, v587) = (v580, v581, v582);
													break 'b99;
												}
											} else {
												(v585, v586, v587) = (v580, v581, v582);
												break 'b99;
											}
										}
										v588 = bic_r(v548, v585);
										v589 = bsl_r(v588, v586, v587);
										v590 = orr_r(v585, v588);
										(v552, v553, v554) = (v590, v586, v589);
										break 'b65;
									}
								} else {
									(v552, v553, v554) = (v547, v389, v546);
									break 'b65;
								}
							} else {
								(v552, v553, v554) = (v475, v389, v474);
								break 'b65;
							}
						}
						v555 = bic_r(v476, v552);
						v556 = any(&v555);
						if v556 {
							'b82: {
								v634 = v522;
								v635 = and_r(v555, v634);
								v636 = bic_r(v555, v634);
								v637 = any(&v635);
								if v637 {
									v640 = bic_r(v635, v526);
									v641 = any(&v640);
									if v641 {
										'b100: {
											v647 = fla((cx.fp as u64).wrapping_add(41216), 80);
											v648 = (l64(a0)[first(&v640) & 15] as u64);
											v650 = eq64(a0, splat64(v648 as u64));
											v651 = bic_r(v640, v650);
											v652 = any(&v651);
											if v652 {
												i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, a0, v494);
												v656 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v640, 80);
												break 'b100;
											} else {
												ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, v648, v494);
												v660 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v640, 80);
												break 'b100;
											}
										}
										v664 = ld_u32(((cx.fp as u64).wrapping_add(41216).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v665 = bsl_r(v640, v664, splat(0u32 as u32));
										v644 = v665;
										break 'b82;
									} else {
										v644 = splat(0u32 as u32);
										break 'b82;
									}
								} else {
									v644 = splat(v13 as u32);
									break 'b82;
								}
							}
							v645 = bsl_r(v636, v509, v644);
							(v667, v668, v669, v670, v671) = (v555, v509, v552, v553, v554);
							'l91: loop {
								'b113: {
									v672 = any(&v667);
									if v672 {
										v681 = clt_r(v668, v645);
										v682 = and_r(v667, v681);
										v683 = any(&v682);
										if v683 {
											'b134: {
												v686 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v682, a0, v494, v668);
												v687 = cne_r(v686, splat(4294967295u32 as u32));
												v688 = v687;
												v689 = and_r(v682, v688);
												v690 = any(&v689);
												if v690 {
													'b141: {
														v693 = fla((cx.fp as u64).wrapping_add(41728), 80);
														v694 = (l64(a0)[first(&v689) & 15] as u64);
														v696 = eq64(a0, splat64(v694 as u64));
														v697 = bic_r(v689, v696);
														v698 = any(&v697);
														if v698 {
															i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v686);
															v708 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														} else {
															ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, v694, v686);
															v712 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														}
													}
													v715 = i003825dcff40d609(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v494, v686, v693, v668);
													v716 = bsl_r(v689, v715, v687);
													v701 = v716;
													break 'b134;
												} else {
													v701 = v687;
													break 'b134;
												}
											}
											'b149: {
												v702 = ceq_r(v701, R([vdupq_n_u32(0); 1]));
												v703 = v702;
												v704 = bic_r(v682, v703);
												v705 = any(&v704);
												if v705 {
													v718 = ibd857760f55806b0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v704, a0, a1, v39, v494, v668);
													v720 = bsl_r(v704, ceq_r(v718, R([vdupq_n_u32(0); 1])), v702);
													v723 = v720;
													break 'b149;
												} else {
													v723 = v702;
													break 'b149;
												}
											}
											'b159: {
												v724 = v723;
												v725 = bic_r(v682, v724);
												v726 = any(&v725);
												if v726 {
													v728 = id9129144a87983ee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v725, a0, a1, v39, v668, (1i64 as i32));
													v730 = bsl_r(v725, ceq_r(v728, R([vdupq_n_u32(0); 1])), v723);
													v733 = v730;
													break 'b159;
												} else {
													v733 = v723;
													break 'b159;
												}
											}
											'b171: {
												v734 = v733;
												v735 = and_r(v682, v734);
												v736 = bic_r(v682, v735);
												v737 = bic_r(v736, v669);
												v738 = any(&v737);
												if v738 {
													v740 = ib26621d4b9c142d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v737, a0, a1, v668, v521, a3, a4, v670);
													v741 = bsl_r(v737, v740, v670);
													if a2 {
														v750 = bsl_r(v737, v740, v671);
														v751 = orr_r(v669, v737);
														(v744, v745, v746) = (v751, v741, v750);
														break 'b171;
													} else {
														(v744, v745, v746) = (v669, v741, v671);
														break 'b171;
													}
												} else {
													(v744, v745, v746) = (v669, v670, v671);
													break 'b171;
												}
											}
											v747 = bic_r(v682, v744);
											v748 = any(&v747);
											if v748 {
												v754 = add_r(v668, splat(1u32 as u32));
												(v667, v668, v669, v670, v671) = (v747, v754, v744, v745, v746);
												continue 'l91;
											} else {
												(v674, v675, v676) = (v744, v745, v746);
												break 'b113;
											}
										} else {
											(v674, v675, v676) = (v669, v670, v671);
											break 'b113;
										}
									} else {
										(v674, v675, v676) = (v669, v670, v671);
										break 'b113;
									}
								}
								v677 = bic_r(v555, v674);
								v678 = any(&v677);
								if v678 {
									v759 = orr_r(v495, ceq_r(v524, R([vdupq_n_u32(0); 1])));
									v760 = and_r(v677, v759);
									v761 = bsl_r(v760, v675, v676);
									v762 = orr_r(v674, v760);
									v763 = bic_r(v677, v762);
									v764 = any(&v763);
									if v764 {
										(v769, v770) = (v763, v494);
										'l144: loop {
											'b158: {
												v771 = any(&v769);
												if v771 {
													v778 = cne_r(v770, splat(4294967295u32 as u32));
													v781 = and_r(v778, cne_r(v770, v487));
													v782 = and_r(v769, v781);
													v783 = any(&v782);
													if v783 {
														'b166: {
															v786 = fla((cx.fp as u64).wrapping_add(12032), 80);
															v787 = (l64(a0)[first(&v782) & 15] as u64);
															v789 = eq64(a0, splat64(v787 as u64));
															v790 = bic_r(v782, v789);
															v791 = any(&v790);
															if v791 {
																i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, a0, v770);
																v795 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v782, 80);
																break 'b166;
															} else {
																ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, v787, v770);
																v799 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v782, 80);
																break 'b166;
															}
														}
														v803 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v804 = bsl_r(v782, v803, v770);
														v805 = bic_r(v782, v762);
														(v769, v770) = (v805, v804);
														continue 'l144;
													} else {
														break 'b158;
													}
												} else {
													break 'b158;
												}
											}
											'b168: {
												v774 = ceq_r(v770, v487);
												v775 = and_r(v763, v774);
												v776 = any(&v775);
												if v776 {
													v807 = bsl_r(v775, v494, v770);
													(v816, v817, v818, v819, v820) = (v775, v807, v762, v675, v761);
													'l167: loop {
														'b180: {
															v821 = any(&v816);
															if v821 {
																v828 = cne_r(v817, v487);
																v829 = and_r(v816, v828);
																v830 = any(&v829);
																if v830 {
																	'b186: {
																		v833 = fla((cx.fp as u64).wrapping_add(12032), 80);
																		v834 = fla((cx.fp as u64).wrapping_add(14592), 80);
																		v835 = (l64(a0)[first(&v829) & 15] as u64);
																		v837 = eq64(a0, splat64(v835 as u64));
																		v838 = bic_r(v829, v837);
																		v839 = any(&v838);
																		if v839 {
																			i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, a0, v817);
																			v843 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		} else {
																			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v835, v817);
																			v847 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v829, 80);
																	v851 = i38850196adb9f787(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v833);
																	(v853, v854, v855, v856, v857) = (v829, 0u32, v818, v819, v820);
																	'l190: loop {
																		'b200: {
																			v858 = any(&v853);
																			if v858 {
																				v869 = clt_r(splat(v854 as u32), v851);
																				v870 = and_r(v853, v869);
																				v871 = any(&v870);
																				if v871 {
																					'b211: {
																						v874 = iaa0c0f60dac285a7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v870, a0, v833, splat(v854 as u32));
																						v875 = ceq_r(v874, splat(4294967295u32 as u32));
																						v877 = orr_r(v875, cge_r(v874, v509));
																						v878 = v877;
																						v879 = bic_r(v870, v878);
																						v880 = any(&v879);
																						if v880 {
																							'b219: {
																								v883 = fla((cx.fp as u64).wrapping_add(12084), 80);
																								v884 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																								v885 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v879, a0, v884, v874);
																								v886 = cne_r(v885, splat(4294967295u32 as u32));
																								v887 = v886;
																								v888 = and_r(v879, v887);
																								v889 = any(&v888);
																								if v889 {
																									'b224: {
																										v897 = fla((cx.fp as u64).wrapping_add(41728), 80);
																										v898 = (l64(a0)[first(&v888) & 15] as u64);
																										v900 = eq64(a0, splat64(v898 as u64));
																										v901 = bic_r(v888, v900);
																										v902 = any(&v901);
																										if v902 {
																											i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v885);
																											v910 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										} else {
																											ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, v898, v885);
																											v914 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										}
																									}
																									v917 = i003825dcff40d609(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v884, v885, v897, v874);
																									v918 = bsl_r(v888, v917, v886);
																									v905 = v918;
																									break 'b219;
																								} else {
																									v905 = v886;
																									break 'b219;
																								}
																							}
																							v907 = bsl_r(v879, ceq_r(v905, R([vdupq_n_u32(0); 1])), v877);
																							v892 = v907;
																							break 'b211;
																						} else {
																							v892 = v877;
																							break 'b211;
																						}
																					}
																					'b225: {
																						v893 = v892;
																						v894 = bic_r(v870, v893);
																						v895 = any(&v894);
																						if v895 {
																							v920 = ibd857760f55806b0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v894, a0, a1, v39, v487, v874);
																							v922 = bsl_r(v894, ceq_r(v920, R([vdupq_n_u32(0); 1])), v892);
																							v925 = v922;
																							break 'b225;
																						} else {
																							v925 = v892;
																							break 'b225;
																						}
																					}
																					'b231: {
																						v926 = v925;
																						v927 = bic_r(v870, v926);
																						v928 = any(&v927);
																						if v928 {
																							v930 = id9129144a87983ee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v927, a0, a1, v39, v874, (-1i64 as i32));
																							v932 = bsl_r(v927, ceq_r(v930, R([vdupq_n_u32(0); 1])), v925);
																							v935 = v932;
																							break 'b231;
																						} else {
																							v935 = v925;
																							break 'b231;
																						}
																					}
																					'b241: {
																						v936 = v935;
																						v937 = and_r(v870, v936);
																						v938 = bic_r(v870, v937);
																						v939 = bic_r(v938, v855);
																						v940 = any(&v939);
																						if v940 {
																							v942 = ib26621d4b9c142d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v939, a0, a1, v874, v523, a3, a4, v856);
																							v943 = bsl_r(v939, v942, v856);
																							if a2 {
																								v952 = bsl_r(v939, v942, v857);
																								v953 = orr_r(v855, v939);
																								(v946, v947, v948) = (v953, v943, v952);
																								break 'b241;
																							} else {
																								(v946, v947, v948) = (v855, v943, v857);
																								break 'b241;
																							}
																						} else {
																							(v946, v947, v948) = (v855, v856, v857);
																							break 'b241;
																						}
																					}
																					v949 = bic_r(v870, v946);
																					v950 = any(&v949);
																					if v950 {
																						v956 = v854.wrapping_add(1u32);
																						(v853, v854, v855, v856, v857) = (v949, v956, v946, v947, v948);
																						continue 'l190;
																					} else {
																						(v860, v861, v862) = (v946, v947, v948);
																						break 'b200;
																					}
																				} else {
																					(v860, v861, v862) = (v855, v856, v857);
																					break 'b200;
																				}
																			} else {
																				(v860, v861, v862) = (v855, v856, v857);
																				break 'b200;
																			}
																		}
																		v863 = bic_r(v829, v860);
																		v864 = fla((cx.fp as u64).wrapping_add(12084), 80);
																		v865 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																		v866 = bsl_r(v863, v865, v817);
																		(v816, v817, v818, v819, v820) = (v863, v866, v860, v861, v862);
																		continue 'l167;
																	}
																} else {
																	break 'b180;
																}
															} else {
																break 'b180;
															}
														}
														v823 = bic_r(v775, v818);
														v824 = bsl_r(v823, v819, v820);
														v825 = orr_r(v818, v823);
														(v810, v811, v812) = (v825, v819, v824);
														break 'b168;
													}
												} else {
													(v810, v811, v812) = (v762, v675, v761);
													break 'b168;
												}
											}
											v813 = bic_r(v763, v810);
											v814 = any(&v813);
											if v814 {
												(v961, v962, v963, v964, v965) = (v813, 0u32, v810, v811, v812);
												'l181: loop {
													'b189: {
														v966 = any(&v961);
														if v966 {
															v975 = clt_r(splat(v962 as u32), v509);
															v976 = and_r(v961, v975);
															v977 = any(&v976);
															if v977 {
																'b197: {
																	v980 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v976, a0, v487, splat(v962 as u32));
																	v981 = cne_r(v980, splat(4294967295u32 as u32));
																	v982 = v981;
																	v983 = and_r(v976, v982);
																	v984 = any(&v983);
																	if v984 {
																		'b201: {
																			v987 = fla((cx.fp as u64).wrapping_add(41728), 80);
																			v988 = (l64(a0)[first(&v983) & 15] as u64);
																			v990 = eq64(a0, splat64(v988 as u64));
																			v991 = bic_r(v983, v990);
																			v992 = any(&v991);
																			if v992 {
																				i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v980);
																				v1002 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			} else {
																				ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, v988, v980);
																				v1006 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			}
																		}
																		v1009 = i003825dcff40d609(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v487, v980, v987, splat(v962 as u32));
																		v1010 = bsl_r(v983, v1009, v981);
																		v995 = v1010;
																		break 'b197;
																	} else {
																		v995 = v981;
																		break 'b197;
																	}
																}
																'b208: {
																	v996 = ceq_r(v995, R([vdupq_n_u32(0); 1]));
																	v997 = v996;
																	v998 = bic_r(v976, v997);
																	v999 = any(&v998);
																	if v999 {
																		'b214: {
																			v1012 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v998, a0, v494, splat(v962 as u32));
																			v1013 = cne_r(v1012, splat(4294967295u32 as u32));
																			v1014 = v1013;
																			v1015 = and_r(v998, v1014);
																			v1016 = any(&v1015);
																			if v1016 {
																				'b222: {
																					v1024 = fla((cx.fp as u64).wrapping_add(41728), 80);
																					v1025 = (l64(a0)[first(&v1015) & 15] as u64);
																					v1027 = eq64(a0, splat64(v1025 as u64));
																					v1028 = bic_r(v1015, v1027);
																					v1029 = any(&v1028);
																					if v1029 {
																						i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v1012);
																						v1036 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					} else {
																						ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, v1025, v1012);
																						v1040 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					}
																				}
																				v1043 = i003825dcff40d609(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v494, v1012, v1024, splat(v962 as u32));
																				v1044 = bsl_r(v1015, v1043, v1013);
																				v1032 = v1044;
																				break 'b214;
																			} else {
																				v1032 = v1013;
																				break 'b214;
																			}
																		}
																		v1033 = bsl_r(v998, v1032, v996);
																		v1019 = v1033;
																		break 'b208;
																	} else {
																		v1019 = v996;
																		break 'b208;
																	}
																}
																'b223: {
																	v1020 = v1019;
																	v1021 = bic_r(v976, v1020);
																	v1022 = any(&v1021);
																	if v1022 {
																		v1046 = ibd857760f55806b0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1021, a0, a1, v39, v487, splat(v962 as u32));
																		v1048 = bsl_r(v1021, ceq_r(v1046, R([vdupq_n_u32(0); 1])), v1019);
																		v1051 = v1048;
																		break 'b223;
																	} else {
																		v1051 = v1019;
																		break 'b223;
																	}
																}
																'b230: {
																	v1052 = v1051;
																	v1053 = bic_r(v976, v1052);
																	v1054 = any(&v1053);
																	if v1054 {
																		v1056 = id9129144a87983ee(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1053, a0, a1, v39, splat(v962 as u32), (-1i64 as i32));
																		v1058 = bsl_r(v1053, ceq_r(v1056, R([vdupq_n_u32(0); 1])), v1051);
																		v1061 = v1058;
																		break 'b230;
																	} else {
																		v1061 = v1051;
																		break 'b230;
																	}
																}
																'b238: {
																	v1062 = v1061;
																	v1063 = and_r(v976, v1062);
																	v1064 = bic_r(v976, v1063);
																	v1065 = bic_r(v1064, v963);
																	v1066 = any(&v1065);
																	if v1066 {
																		v1068 = ib26621d4b9c142d6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1065, a0, a1, splat(v962 as u32), v523, a3, a4, v964);
																		v1069 = bsl_r(v1065, v1068, v964);
																		if a2 {
																			v1078 = bsl_r(v1065, v1068, v965);
																			v1079 = orr_r(v963, v1065);
																			(v1072, v1073, v1074) = (v1079, v1069, v1078);
																			break 'b238;
																		} else {
																			(v1072, v1073, v1074) = (v963, v1069, v965);
																			break 'b238;
																		}
																	} else {
																		(v1072, v1073, v1074) = (v963, v964, v965);
																		break 'b238;
																	}
																}
																v1075 = bic_r(v976, v1072);
																v1076 = any(&v1075);
																if v1076 {
																	v1082 = v962.wrapping_add(1u32);
																	(v961, v962, v963, v964, v965) = (v1075, v1082, v1072, v1073, v1074);
																	continue 'l181;
																} else {
																	(v968, v969, v970) = (v1072, v1073, v1074);
																	break 'b189;
																}
															} else {
																(v968, v969, v970) = (v963, v964, v965);
																break 'b189;
															}
														} else {
															(v968, v969, v970) = (v963, v964, v965);
															break 'b189;
														}
													}
													v971 = bic_r(v813, v968);
													v972 = bsl_r(v971, v969, v970);
													v59 = v972;
													break 'b5;
												}
											} else {
												v59 = v812;
												break 'b5;
											}
										}
									} else {
										v59 = v761;
										break 'b5;
									}
								} else {
									v59 = v676;
									break 'b5;
								}
							}
						} else {
							v59 = v554;
							break 'b5;
						}
					} else {
						v59 = v474;
						break 'b5;
					}
				} else {
					v59 = v388;
					break 'b5;
				}
			} else {
				v59 = v92;
				break 'b5;
			}
		} else {
			v59 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v59;
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ebc249f9e66100a(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v201: R<2>;
	let mut v205: u64;
	let mut v73: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v81: R<1>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v109: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v243: R<1>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v262: R<1>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v298: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v172: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v319: R<2>;
	let mut v321: u64;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v341: R<1>;
	let mut v349: R<1>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words1(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words1(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						{ let i = words1(v94); stj_u32(v66, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v98 = add_r(v58, splat(4u32 as u32));
						{ let i = words1(v98); stj_u32(v66, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words1(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words1(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words1(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((cx.fp as u64).wrapping_add(8192), 216);
				v191 = (l64(a0)[first(&v52) & 15] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i44a057913417f65d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a0);
					v201 = fla((cx.fp as u64).wrapping_add(32768), 216);
					cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(32768), &v52, 216);
					break 'b15;
				} else {
					ie790409d668df168(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, v191);
					v205 = (cx.fp as u64).wrapping_add(32768);
					cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 216), [(v205 as u64); 16], &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((cx.fp as u64).wrapping_add(8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = ieb815fd498de775a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v217, 8u32);
			v219 = ceq_r(v214, splat(4294967295u32 as u32));
			v221 = orr_r(v219, ceq_r(v216, splat(4294967295u32 as u32)));
			v224 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v225 = and_r(v52, v224);
			v226 = bsl_r(v225, splat(4294967295u32 as u32), v51);
			v227 = orr_r(v50, v225);
			v228 = bic_r(v52, v227);
			v229 = any(&v228);
			if v229 {
				(v233, v234) = (v228, 0u32);
				'l23: loop {
					'b35: {
						v235 = any(&v233);
						if v235 {
							v238 = splat(if ((v234 < 112u32)) { u32::MAX } else { 0 });
							v239 = and_r(v233, v238);
							v240 = any(&v239);
							if v240 {
								v243 = add_r(v214, splat(v234 as u32));
								{ let i = words1(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v240 {
									v249 = v234.wrapping_add(4u32);
									(v233, v234) = (v239, v249);
									continue 'l23;
								} else {
									(v252, v253) = (v228, 0u32);
									break 'b35;
								}
							} else {
								(v252, v253) = (v228, 0u32);
								break 'b35;
							}
						} else {
							(v252, v253) = (v228, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v254 = any(&v252);
							if v254 {
								v257 = clt_r(splat(v253 as u32), v215);
								v258 = and_r(v252, v257);
								v259 = any(&v258);
								if v259 {
									v262 = add_r(v216, splat(v253 as u32));
									{ let i = words1(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v259 {
										v268 = v253.wrapping_add(4u32);
										(v252, v253) = (v258, v268);
										continue 'l35;
									} else {
										(v271, v272) = (v228, 0u32);
										break 'b47;
									}
								} else {
									(v271, v272) = (v228, 0u32);
									break 'b47;
								}
							} else {
								(v271, v272) = (v228, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v273 = any(&v271);
								if v273 {
									v293 = clt_r(splat(v272 as u32), v217);
									v294 = and_r(v271, v293);
									v295 = any(&v294);
									if v295 {
										v298 = add_r(v218, splat(v272 as u32));
										{ let i = words1(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v295 {
											v304 = v272.wrapping_add(4u32);
											(v271, v272) = (v294, v304);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v276 = clt_r(v31, splat(8u32 as u32));
							v277 = bic_r(v228, v276);
							v278 = bsl_r(v277, splat(8u32 as u32), v31);
							v279 = add_r(v214, splat(0u32 as u32));
							{ let i = words1(v279); stj_u32(v228, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v283 = add_r(v214, splat(4u32 as u32));
							{ let i = words1(v283); stj_u32(v228, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v287 = add_r(v214, splat(8u32 as u32));
							{ let i = words1(v287); stj_u32(v228, v278, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v307, v308) = (v228, 0u32);
							'l66: loop {
								'b78: {
									v309 = any(&v307);
									if v309 {
										v312 = clt_r(splat(v308 as u32), v278);
										v313 = and_r(v307, v312);
										v314 = any(&v313);
										if v314 {
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words1(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v330 = bic_r(v313, v227);
											v331 = any(&v330);
											if v331 {
												v334 = v308.wrapping_add(1u32);
												(v307, v308) = (v330, v334);
												continue 'l66;
											} else {
												(v337, v338) = (v228, 0u32);
												break 'b78;
											}
										} else {
											(v337, v338) = (v228, 0u32);
											break 'b78;
										}
									} else {
										(v337, v338) = (v228, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v339 = any(&v337);
										if v339 {
											v352 = clt_r(splat(v338 as u32), v209);
											v353 = and_r(v337, v352);
											v354 = any(&v353);
											if v354 {
												v357 = v338.wrapping_mul(200u32);
												v359 = add_r(add_r(v218, splat(v357 as u32)), splat(0u32 as u32));
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 1])));
												v362 = lda_u64(v28, v353);
												v363 = i7416af8404aff6dd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v353, v362, splat(v338 as u32));
												{ let i = words1(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v365 = bic_r(v353, v227);
												v366 = any(&v365);
												if v366 {
													v369 = v338.wrapping_add(1u32);
													(v337, v338) = (v365, v369);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v341 = add_r(v214, splat(12u32 as u32));
									{ let i = words1(v341); stj_u32(v228, v209, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
									v349 = bsl_r(v228, v214, v226);
									v198 = v349;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v226;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ec24419a07ec6e9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(12032);
		idf0cb3d3cf0d1705(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v12 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 144);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7552);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(7532);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v23 = v17.wrapping_add(((v19 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v21)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v17.wrapping_add(((v19.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v21);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ef8badc7455032b(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((cx.fp as u64).wrapping_add(6400), 352);
					v22 = fla((cx.fp as u64).wrapping_add(36608), 352);
					v23 = fla((cx.fp as u64).wrapping_add(47872), 352);
					if v12 {
						i323494ad6e2f9389(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v1, a0, splat(a1 as u32));
						v26 = fla((cx.fp as u64).wrapping_add(88064), 352);
						cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v1, 352);
						break 'b8;
					} else {
						i9148c3092aca6e5b(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v1, v8, splat(a1 as u32));
						v30 = fla((cx.fp as u64).wrapping_add(88064), 352);
						cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v1, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(47872), &v1, 352);
				v34 = fla((cx.fp as u64).wrapping_add(36908), 352);
				{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(36908)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v36 = fla((cx.fp as u64).wrapping_add(36888), 352);
				{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(36888)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v38 = fla((cx.fp as u64).wrapping_add(36872), 352);
				{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(36872)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v40 = fla((cx.fp as u64).wrapping_add(36880), 352);
				{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(36880)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(59392), 352);
				cpyb((cx.fp as u64).wrapping_add(59392), (cx.fp as u64).wrapping_add(36608), &v1, 352);
				v44 = fla((cx.fp as u64).wrapping_add(17664), 352);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v1, 352);
				cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v1, 352);
				v47 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, v21);
				v18 = v47;
				break 'b5;
			}
		} else {
			v16 = i6590f16cabc893c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `row_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f29b8c9c46dc903(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v21: R<1>;
	let mut v50: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	(v13, v14, v15, v16) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = lda_u32(add64(a0, splat64(56u64 as u64)), v13);
				v27 = clt_r(splat(v14 as u32), v25);
				v28 = and_r(v13, v27);
				v29 = any(&v28);
				if v29 {
					v33 = lda_u64(add64(a0, splat64(24u64 as u64)), v28);
					v36 = lda_u8(add64(v33, splat64(((v14 as u64)) as u64)), v28);
					v37 = v36;
					v38 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a0, a1, v37);
					v39 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v28, a2, a3, v37);
					v41 = ne64(v38, v39);
					v42 = and_r(v28, v41);
					v44 = bsl_r(v42, lt64s(v38, v39), v15);
					v45 = orr_r(v16, v42);
					v46 = bic_r(v28, v45);
					v47 = any(&v46);
					if v47 {
						v50 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v46, v50, v44, v45);
						continue 'l1;
					} else {
						(v19, v20) = (v45, v44);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v1, v19);
		return bsl_r(v21, splat(if false { u32::MAX } else { 0 }), v20);
	}
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6af414bb63d5f4(cx: Cx) {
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
	ie380afe516aa1ad0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f6bd0a37dac8650(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(9728);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(9760);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(9764);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = if76ff275e43a7095(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v40, v17, a1, a2, a3);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f7f187a5449d1f8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v97: u32;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<1>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, a0, 0u32);
								v119 = a0.wrapping_add(300u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, a0, v134);
													v137 = idb39f4477f1b0bde(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = idb39f4477f1b0bde(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, 0u64, 0u32, ((v126 as u64)));
							v130 = ie968782aa7248a89(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

/// `wv_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fcc7aa0595d7eb0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = icc5d12d46fd22b9b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = i677a35cc0ddb8104(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fe92e828fdc3d22(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i1794b5914ca40e6b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5017e50f8a3f65a2(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v112: R<1>;
	'b5: {
		v1 = k;
		v25 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = and_r(v1, v26);
		v28 = add64(a0, splat64(32u64 as u64));
		v29 = (a1 as u64);
		v30 = v29.wrapping_mul(4u64);
		v31 = add64(v28, splat64(v30 as u64));
		v32 = lda_u32(v31, v27);
		v35 = and_r(v25, cne_r(v32, splat(4294967295u32 as u32)));
		v36 = and_r(v1, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = fla((cx.fp as u64).wrapping_add(3328), 32);
				zrob((cx.fp as u64).wrapping_add(3328), &v36, 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v42 = fla((cx.fp as u64).wrapping_add(3332), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v44 = fla((cx.fp as u64).wrapping_add(3336), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v46 = fla((cx.fp as u64).wrapping_add(3340), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v48 = fla((cx.fp as u64).wrapping_add(3344), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v50 = fla((cx.fp as u64).wrapping_add(3348), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(3u32 as u32), |j| (((cx.fp as u64).wrapping_add(3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v52 = fla((cx.fp as u64).wrapping_add(3352), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v54 = fla((cx.fp as u64).wrapping_add(3356), 32);
				{ let i = words1(iota(0)); stj_u32(v36, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v57 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add((v30 as u64))) as *const u8, iota(0), 32);
				v58 = add64(a0, splat64(64u64 as u64));
				v60 = add64(v58, splat64(v29.wrapping_mul(8u64) as u64));
				v61 = lda_u64(v60, v36);
				v62 = lda_u32(v31, v36);
				iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v61, v62, splat(0u32 as u32), a2);
				v64 = lda_u64(v60, v36);
				v65 = lda_u32(v31, v36);
				iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, v64, v65, splat(1u32 as u32), a3);
				v68 = cgt_r(v57, splat(2u32 as u32));
				v69 = and_r(v36, v68);
				v70 = any(&v69);
				if v70 {
					v78 = lda_u64(v60, v69);
					v79 = lda_u32(v31, v69);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v69, v78, v79, splat(2u32 as u32), a4);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v84 = cgt_r(v57, splat(3u32 as u32));
				v85 = and_r(v36, v84);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v60, v85);
					v89 = lda_u32(v31, v85);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v88, v89, splat(3u32 as u32), splat64(a5 as u64));
					v91 = lda_u64(v60, v85);
					v92 = lda_u32(v31, v85);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v91, v92, splat(4u32 as u32), a6);
					v94 = lda_u64(v60, v85);
					v95 = lda_u32(v31, v85);
					iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v85, v94, v95, splat(5u32 as u32), a7);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			v99 = lda_u64(v60, v36);
			v100 = lda_u32(v31, v36);
			v102 = lda_u32(add64(a0, splat64(132u64 as u64)), v36);
			v104 = lda_u64(add64(v99, splat64(600u64 as u64)), v36);
			sta_u32(add64(v99, add64(v104, cat_w(mul_r(splat(4u32 as u32), v100), R([vdupq_n_u32(0); 1])))), v36, v102);
			i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v36, v99, v100, v102);
			v112 = lda_u32(v31, v36);
			sta_u32(v31, v36, add_r(v112, splat(1u32 as u32)));
			break 'b5;
		} else {
			break 'b5;
		}
	}
	v73 = add64(a0, splat64(v30 as u64));
	v74 = lda_u32(v73, v1);
	sta_u32(v73, v1, add_r(v74, splat(1u32 as u32)));
	return ;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50312ab2a2dc3cbf(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v12 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = lda_u32(add64(a0, cat_w(v13, R([vdupq_n_u32(0); 1]))), v1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i3b0603858af6afd5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

