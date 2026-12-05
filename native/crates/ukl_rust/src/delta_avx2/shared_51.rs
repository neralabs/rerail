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
pub(super) unsafe fn id70e5820d1563517(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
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
		v39 = i48f87df6c69c9240(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v32, v38);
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
						v81 = i90241c69bd8f7ac8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, a0, v39, v65, v79);
						v82 = lda_u64(v31, v55);
						v83 = add64(a0, splat64(208u64 as u64));
						v84 = i614155fcfbe2e5b0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v55, v82, v83, v39);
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
									v109 = ic269adc266531fcb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v99, a0, a1, v84, a2, a3, a4, splat(0u32 as u32));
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
											v167 = (l64(a0)[first(&v148) & 7] as u64);
											v169 = eq64(a0, splat64(v167 as u64));
											v170 = bic_r(v148, v169);
											v171 = any(&v170);
											if v171 {
												if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, a0, v130);
												v175 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v148, 80);
												break 'b45;
											} else {
												ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v148, v167, v130);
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
								v155 = i614155fcfbe2e5b0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v154, v83, v39);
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
								v206 = (l64(a0)[first(&v137) & 7] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v137, v208);
								v210 = any(&v209);
								if v210 {
									if179d8be0504dd87(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, a0, a1, v39, v81);
									v213 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								} else {
									ibbc5a92cd427e061(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v206, a1, v39, v81);
									v217 = fla((cx.fp as u64).wrapping_add(68096), 352);
									cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v137, 352);
									break 'b60;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v137, 352);
							v221 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v137, v204);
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
																v259 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v248, a0, v130, v224);
																v260 = cne_r(v259, splat(4294967295u32 as u32));
																v261 = v260;
																v262 = and_r(v248, v261);
																v263 = any(&v262);
																if v263 {
																	'b125: {
																		v269 = fla((cx.fp as u64).wrapping_add(41728), 80);
																		v270 = (l64(a0)[first(&v262) & 7] as u64);
																		v272 = eq64(a0, splat64(v270 as u64));
																		v273 = bic_r(v262, v272);
																		v274 = any(&v273);
																		if v274 {
																			if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v259);
																			v282 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		} else {
																			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, v270, v259);
																			v286 = fla((cx.fp as u64).wrapping_add(53760), 80);
																			cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v262, 80);
																			break 'b125;
																		}
																	}
																	v289 = i56e9845d67b62922(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v262, a0, v130, v259, v269, v224);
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
													v292 = i2786d964b9a0b641(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v256, a0, a1, v39, v81, v224);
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
																v315 = if6e6426a74a8d5b1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v310, a0, v314, v83, v39, v155, v81, v224, v203);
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
															v328 = i2328dedbd34819a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v325, a0, a1, v224, splat((1i64 as i32) as u32), a3, a4, v226);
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
												v336 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v305, v204);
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
											v346 = ic269adc266531fcb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v341, a0, a1, v155, a2, a3, a4, v231);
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
					v356 = i88190622a4da30e0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v94, v354, v355, v39);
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
							v403 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v383, a0, v402);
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
												v426 = ibb63fa38535957e9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v422, a0, a1, v403, v407);
												v428 = ceq_r(v426, R([vdupq_n_u32(0); 1]));
												v429 = and_r(v422, v428);
												v430 = bic_r(v422, v429);
												v431 = bic_r(v430, v408);
												v432 = any(&v431);
												if v432 {
													v436 = lda_u64(add64(v403, splat64(600u64 as u64)), v431);
													v442 = lda_u32(add64(v403, add64(v436, cat_w(mul_r(splat(4u32 as u32), v407), R([vdupq_n_u32(0); 1])))), v431);
													v443 = i2328dedbd34819a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v431, a0, a1, v407, v442, a3, a4, v409);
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
									v502 = (l64(a0)[first(&v497) & 7] as u64);
									v504 = eq64(a0, splat64(v502 as u64));
									v505 = bic_r(v497, v504);
									v506 = any(&v505);
									if v506 {
										if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, a0, v487);
										v531 = fla((cx.fp as u64).wrapping_add(53248), 80);
										cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v497, 80);
										break 'b57;
									} else {
										ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v497, v502, v487);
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
							v520 = i85c788ce6dff74e6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, a0);
							v521 = v519;
							v522 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v521, v520);
							v523 = sub_r(R([vdupq_n_u32(0); 1]), v521);
							v524 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v476, v355, v523, v520);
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
										v560 = (l64(a0)[first(&v548) & 7] as u64);
										v562 = eq64(a0, splat64(v560 as u64));
										v563 = bic_r(v548, v562);
										v564 = any(&v563);
										if v564 {
											i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, v487);
											v568 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										} else {
											i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v560, v487);
											v572 = fla((cx.fp as u64).wrapping_add(52736), 352);
											cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v548, 352);
											break 'b73;
										}
									}
									cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v548, 352);
									v576 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, v558);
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
														v598 = i2786d964b9a0b641(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v594, a0, a1, v39, v487, v579);
														v599 = ceq_r(v598, R([vdupq_n_u32(0); 1]));
														v600 = v599;
														v601 = bic_r(v594, v600);
														v602 = any(&v601);
														if v602 {
															v605 = i40f13dff5e327d8c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v601, a0, a1, v39, v579, (-1i64 as i32));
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
															v617 = i2328dedbd34819a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v614, a0, a1, v579, v523, a3, a4, v581);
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
														v631 = i1451ef7cbdad1e8a(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v624, v558);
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
											v648 = (l64(a0)[first(&v640) & 7] as u64);
											v650 = eq64(a0, splat64(v648 as u64));
											v651 = bic_r(v640, v650);
											v652 = any(&v651);
											if v652 {
												if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, a0, v494);
												v656 = fla((cx.fp as u64).wrapping_add(53248), 80);
												cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(53248), &v640, 80);
												break 'b100;
											} else {
												ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v640, v648, v494);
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
												v686 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v682, a0, v494, v668);
												v687 = cne_r(v686, splat(4294967295u32 as u32));
												v688 = v687;
												v689 = and_r(v682, v688);
												v690 = any(&v689);
												if v690 {
													'b141: {
														v693 = fla((cx.fp as u64).wrapping_add(41728), 80);
														v694 = (l64(a0)[first(&v689) & 7] as u64);
														v696 = eq64(a0, splat64(v694 as u64));
														v697 = bic_r(v689, v696);
														v698 = any(&v697);
														if v698 {
															if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v686);
															v708 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														} else {
															ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, v694, v686);
															v712 = fla((cx.fp as u64).wrapping_add(53760), 80);
															cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v689, 80);
															break 'b141;
														}
													}
													v715 = i56e9845d67b62922(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v689, a0, v494, v686, v693, v668);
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
													v718 = i2786d964b9a0b641(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v704, a0, a1, v39, v494, v668);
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
													v728 = i40f13dff5e327d8c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v725, a0, a1, v39, v668, (1i64 as i32));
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
													v740 = i2328dedbd34819a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v737, a0, a1, v668, v521, a3, a4, v670);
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
															v787 = (l64(a0)[first(&v782) & 7] as u64);
															v789 = eq64(a0, splat64(v787 as u64));
															v790 = bic_r(v782, v789);
															v791 = any(&v790);
															if v791 {
																if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, a0, v770);
																v795 = fla((cx.fp as u64).wrapping_add(44032), 80);
																cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v782, 80);
																break 'b166;
															} else {
																ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v782, v787, v770);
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
																		v835 = (l64(a0)[first(&v829) & 7] as u64);
																		v837 = eq64(a0, splat64(v835 as u64));
																		v838 = bic_r(v829, v837);
																		v839 = any(&v838);
																		if v839 {
																			if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, a0, v817);
																			v843 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		} else {
																			ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v835, v817);
																			v847 = fla((cx.fp as u64).wrapping_add(44032), 80);
																			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v829, 80);
																			break 'b186;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v829, 80);
																	v851 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v829, v833);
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
																						v874 = i6a21eb8e2235b1d3(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v870, a0, v833, splat(v854 as u32));
																						v875 = ceq_r(v874, splat(4294967295u32 as u32));
																						v877 = orr_r(v875, cge_r(v874, v509));
																						v878 = v877;
																						v879 = bic_r(v870, v878);
																						v880 = any(&v879);
																						if v880 {
																							'b219: {
																								v883 = fla((cx.fp as u64).wrapping_add(12084), 80);
																								v884 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																								v885 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v879, a0, v884, v874);
																								v886 = cne_r(v885, splat(4294967295u32 as u32));
																								v887 = v886;
																								v888 = and_r(v879, v887);
																								v889 = any(&v888);
																								if v889 {
																									'b224: {
																										v897 = fla((cx.fp as u64).wrapping_add(41728), 80);
																										v898 = (l64(a0)[first(&v888) & 7] as u64);
																										v900 = eq64(a0, splat64(v898 as u64));
																										v901 = bic_r(v888, v900);
																										v902 = any(&v901);
																										if v902 {
																											if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v885);
																											v910 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										} else {
																											ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, v898, v885);
																											v914 = fla((cx.fp as u64).wrapping_add(53760), 80);
																											cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v888, 80);
																											break 'b224;
																										}
																									}
																									v917 = i56e9845d67b62922(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v888, a0, v884, v885, v897, v874);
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
																							v920 = i2786d964b9a0b641(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v894, a0, a1, v39, v487, v874);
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
																							v930 = i40f13dff5e327d8c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v927, a0, a1, v39, v874, (-1i64 as i32));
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
																							v942 = i2328dedbd34819a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v939, a0, a1, v874, v523, a3, a4, v856);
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
																	v980 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v976, a0, v487, splat(v962 as u32));
																	v981 = cne_r(v980, splat(4294967295u32 as u32));
																	v982 = v981;
																	v983 = and_r(v976, v982);
																	v984 = any(&v983);
																	if v984 {
																		'b201: {
																			v987 = fla((cx.fp as u64).wrapping_add(41728), 80);
																			v988 = (l64(a0)[first(&v983) & 7] as u64);
																			v990 = eq64(a0, splat64(v988 as u64));
																			v991 = bic_r(v983, v990);
																			v992 = any(&v991);
																			if v992 {
																				if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v980);
																				v1002 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			} else {
																				ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, v988, v980);
																				v1006 = fla((cx.fp as u64).wrapping_add(53760), 80);
																				cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v983, 80);
																				break 'b201;
																			}
																		}
																		v1009 = i56e9845d67b62922(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v983, a0, v487, v980, v987, splat(v962 as u32));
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
																			v1012 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v998, a0, v494, splat(v962 as u32));
																			v1013 = cne_r(v1012, splat(4294967295u32 as u32));
																			v1014 = v1013;
																			v1015 = and_r(v998, v1014);
																			v1016 = any(&v1015);
																			if v1016 {
																				'b222: {
																					v1024 = fla((cx.fp as u64).wrapping_add(41728), 80);
																					v1025 = (l64(a0)[first(&v1015) & 7] as u64);
																					v1027 = eq64(a0, splat64(v1025 as u64));
																					v1028 = bic_r(v1015, v1027);
																					v1029 = any(&v1028);
																					if v1029 {
																						if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v1012);
																						v1036 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					} else {
																						ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, v1025, v1012);
																						v1040 = fla((cx.fp as u64).wrapping_add(53760), 80);
																						cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(53760), &v1015, 80);
																						break 'b222;
																					}
																				}
																				v1043 = i56e9845d67b62922(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v1015, a0, v494, v1012, v1024, splat(v962 as u32));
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
																		v1046 = i2786d964b9a0b641(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1021, a0, a1, v39, v487, splat(v962 as u32));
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
																		v1056 = i40f13dff5e327d8c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1053, a0, a1, v39, splat(v962 as u32), (-1i64 as i32));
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
																		v1068 = i2328dedbd34819a0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v1065, a0, a1, splat(v962 as u32), v523, a3, a4, v964);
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

