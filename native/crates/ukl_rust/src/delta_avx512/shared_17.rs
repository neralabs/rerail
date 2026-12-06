//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i395d625e10774169(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>, a5: bool) -> R<1> {
	let mut v3: R<1>;
	let mut v17: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v394: bool;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v178: R<2>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v494: R<2>;
	let mut v495: u64;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v417: R<1>;
	let mut v524: R<2>;
	let mut v528: R<2>;
	let mut v503: R<2>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v429: R<2>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: u64;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v241: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v561: R<2>;
	let mut v565: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v450: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v644: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v576: bool;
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
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v656: R<2>;
	let mut v660: R<2>;
	let mut v672: bool;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v693: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v324: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v707: R<1>;
	let mut v761: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v768: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v717: R<1>;
	let mut v776: R<2>;
	let mut v777: u64;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v785: R<2>;
	let mut v789: R<2>;
	let mut v797: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v812: bool;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v941: R<1>;
	let mut v942: u32;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: u64;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v946: bool;
	let mut v834: R<2>;
	let mut v838: R<2>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: u32;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: bool;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v852: bool;
	let mut v967: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v980: R<1>;
	let mut v873: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v985: R<1>;
	let mut v987: R<1>;
	let mut v990: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v1018: R<1>;
	let mut v1021: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1027: u32;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v936: u32;
	'b3: {
		v3 = k;
		v17 = 0u32;
		v33 = add64(a0, splat64(184u64 as u64));
		v34 = lda_u64(v33, v3);
		v35 = add64(a0, splat64(176u64 as u64));
		v36 = lda_u64(v35, v3);
		v40 = lda_u32_o(add64(v36, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v41 = ic9a7e615e60473cf(cx, fp.wrapping_add(38400), v3, v34, v40);
		if a5 {
			v43 = lda_u64(v35, v3);
			v47 = lda_u32_o(add64(v43, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v48 = sub_r(v47, splat(1u32 as u32));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v53 = ceq_r(v41, splat(4294967295u32 as u32));
		v54 = and_r(v3, v53);
		v55 = bic_r(v3, v54);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v58 = lda_u64(v35, v55);
				v60 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v62 = lda_u32_o(add64(v58, v60), v55);
				v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v55, v66);
				v68 = any(&v67);
				if v68 {
					'b14: {
						v73 = lda_u64(v35, v67);
						v75 = lda_u32_o(add64(v73, v60), v67);
						v77 = and_r(R(core::array::from_fn(|r| vshlq_u32(v75.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v78 = add64(a0, splat64(192u64 as u64));
						v79 = lda_u64(v78, v67);
						v80 = lda_u64(v78, v67);
						v81 = add64(a0, splat64(200u64 as u64));
						v82 = lda_u32(v81, v67);
						v84 = lda_u32_o(add64(v80, splat64(324u64 as u64)), v67);
						v91 = lda_u32_o(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
						v93 = ifd8ff27bce550bc4(cx, fp.wrapping_add(38400), v67, a0, v41, v77, v91);
						v94 = lda_u64(v33, v67);
						v95 = add64(a0, splat64(208u64 as u64));
						v96 = ic3d4ab2f8bf1ab61(cx, fp.wrapping_add(38400), v67, v94, v95, v41);
						v98 = ceq_r(v93, splat(4294967295u32 as u32));
						v99 = and_r(v67, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v110 = cne_r(v96, splat(4294967295u32 as u32));
								v111 = and_r(v99, v110);
								v112 = bic_r(v99, v110);
								v113 = any(&v111);
								if v113 {
									v121 = i1cd717ba207324ab(cx, fp.wrapping_add(38400), v111, a0, a1, v96, a2, a3, a4, splat(0u32 as u32));
									v124 = v121;
									break 'b17;
								} else {
									v124 = splat(v17 as u32);
									break 'b17;
								}
							}
							v126 = bsl_r(v99, bsl_r(v112, splat(0u32 as u32), v124), splat(0u32 as u32));
							v127 = orr_r(v54, v99);
							(v116, v117) = (v127, v126);
							break 'b14;
						} else {
							(v116, v117) = (v54, splat(0u32 as u32));
							break 'b14;
						}
					}
					v118 = bic_r(v67, v116);
					v119 = any(&v118);
					if v119 {
						v129 = lda_u64(v35, v118);
						v131 = lda_u32_o(add64(v129, v60), v118);
						v134 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v131.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v135 = lda_u64(v33, v118);
						v142 = lda_u32_o(add64(v135, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v118);
						v143 = ceq_r(v142, splat(4294967295u32 as u32));
						v145 = and_r(v134, v143);
						v146 = and_r(v118, v145);
						v147 = bsl_r(v146, splat(0u32 as u32), v117);
						v148 = orr_r(v116, v146);
						v149 = bic_r(v118, v148);
						v150 = any(&v149);
						if v150 {
							'b34: {
								v153 = v134;
								v154 = and_r(v149, v153);
								v155 = bic_r(v149, v153);
								v156 = any(&v154);
								if v156 {
									v159 = v143;
									v160 = bic_r(v154, v159);
									v161 = any(&v160);
									if v161 {
										'b48: {
											v178 = fla((fp as u64).wrapping_add(44288), 80);
											v179 = (l64(a0)[first(&v160) & 15] as u64);
											v181 = eq64(a0, splat64(v179 as u64));
											v182 = bic_r(v160, v181);
											v183 = any(&v182);
											if v183 {
												i9ed97bdfbfe94ba1(cx, fp.wrapping_add(47616), v160, a0, v142);
												v187 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v160, 80);
												break 'b48;
											} else {
												ic8c7ad680ec71fcd(cx, fp.wrapping_add(47616), v160, v179, v142);
												v191 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v160, 80);
												break 'b48;
											}
										}
										v195 = ld_u32(((fp as u64).wrapping_add(44288).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v196 = bsl_r(v160, v195, splat(0u32 as u32));
										v164 = v196;
										break 'b34;
									} else {
										v164 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v164 = splat(v17 as u32);
									break 'b34;
								}
							}
							'b49: {
								v165 = bsl_r(v155, splat(0u32 as u32), v164);
								v166 = lda_u64(v33, v149);
								v167 = ic3d4ab2f8bf1ab61(cx, fp.wrapping_add(38400), v149, v166, v95, v41);
								v168 = lda_u64(v35, v149);
								v170 = lda_u32_o(add64(v168, v60), v149);
								v173 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v174 = v173;
								v175 = and_r(v149, v174);
								v176 = any(&v175);
								if v176 {
									v198 = lda_u64(v78, v175);
									v199 = lda_u64(v78, v175);
									v200 = lda_u32(v81, v175);
									v202 = lda_u32_o(add64(v199, splat64(324u64 as u64)), v175);
									v209 = lda_u32_o(add64(v198, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v202, v200), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v175);
									v212 = bsl_r(v175, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v173);
									v215 = v212;
									break 'b49;
								} else {
									v215 = v173;
									break 'b49;
								}
							}
							'b61: {
								v216 = fla((fp as u64).wrapping_add(13056), 376);
								v217 = fla((fp as u64).wrapping_add(25088), 376);
								v218 = (l64(a0)[first(&v149) & 15] as u64);
								v220 = eq64(a0, splat64(v218 as u64));
								v221 = bic_r(v149, v220);
								v222 = any(&v221);
								if v222 {
									ie6c8959090dc75bd(cx, fp.wrapping_add(38400), v149, a0, a1, v41, v93);
									v225 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								} else {
									ica7ac92981196e99(cx, fp.wrapping_add(38400), v149, v218, a1, v41, v93);
									v229 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25088), &v149, 376);
							i63752bf659601ee8(cx, fp.wrapping_add(38400), v149, a0, v216, a1, v41, v167);
							v234 = i60afb53d0346c994(cx, fp.wrapping_add(38400), v149, v216);
							(v236, v237, v238, v239, v240) = (v149, v234, v148, splat(0u32 as u32), v147);
							'l67: loop {
								'b84: {
									v241 = any(&v236);
									if v241 {
										v250 = cne_r(v237, splat(4294967295u32 as u32));
										v251 = and_r(v236, v250);
										v252 = any(&v251);
										if v252 {
											'b100: {
												v255 = and_r(v251, v153);
												v256 = any(&v255);
												if v256 {
													'b109: {
														v259 = cge_r(v237, v165);
														v260 = v259;
														v261 = bic_r(v255, v260);
														v262 = any(&v261);
														if v262 {
															v272 = if39ebb51c2497990(cx, fp.wrapping_add(38400), v261, a0, v142, v237);
															v274 = bsl_r(v261, ceq_r(v272, R([vdupq_n_u32(0); 1])), v259);
															v277 = v274;
															break 'b109;
														} else {
															v277 = v259;
															break 'b109;
														}
													}
													v278 = bsl_r(v255, v277, v134);
													v265 = v278;
													break 'b100;
												} else {
													v265 = v134;
													break 'b100;
												}
											}
											'b120: {
												v266 = v265;
												v267 = and_r(v251, v266);
												v268 = bic_r(v251, v267);
												v269 = bic_r(v268, v238);
												v270 = any(&v269);
												if v270 {
													v280 = i701786b7097aa1f1(cx, fp.wrapping_add(49152), v269, a0, a1, v41, v93, v237, splat(4294967295u32 as u32));
													v282 = ceq_r(v280, R([vdupq_n_u32(0); 1]));
													v283 = and_r(v269, v282);
													v284 = orr_r(v267, v283);
													v285 = bic_r(v269, v284);
													v286 = bic_r(v285, v238);
													v287 = any(&v286);
													if v287 {
														'b135: {
															v296 = cne_r(v167, splat(4294967295u32 as u32));
															v297 = v296;
															v298 = and_r(v286, v297);
															v299 = any(&v298);
															if v299 {
																v302 = lda_u64(v33, v298);
																v303 = icb7a06ec11fbc95b(cx, fp.wrapping_add(38400), v298, a0, v302, v95, v41, v167, v93, v237, v215);
																v305 = bsl_r(v298, ceq_r(v303, R([vdupq_n_u32(0); 1])), v296);
																v308 = v305;
																break 'b135;
															} else {
																v308 = v296;
																break 'b135;
															}
														}
														v309 = v308;
														v310 = and_r(v286, v309);
														v311 = orr_r(v284, v310);
														v312 = bic_r(v286, v311);
														v313 = bic_r(v312, v238);
														v314 = any(&v313);
														if v314 {
															v316 = i36652f760ca8c752(cx, fp.wrapping_add(38400), v313, a0, a1, v237, splat((1i64 as i32) as u32), a3, a4, v239);
															v317 = bsl_r(v313, v316, v239);
															if a2 {
																v320 = bsl_r(v313, v316, v240);
																v321 = orr_r(v238, v313);
																(v290, v291, v292) = (v321, v317, v320);
																break 'b120;
															} else {
																(v290, v291, v292) = (v238, v317, v240);
																break 'b120;
															}
														} else {
															(v290, v291, v292) = (v238, v239, v240);
															break 'b120;
														}
													} else {
														(v290, v291, v292) = (v238, v239, v240);
														break 'b120;
													}
												} else {
													(v290, v291, v292) = (v238, v239, v240);
													break 'b120;
												}
											}
											v293 = bic_r(v251, v290);
											v294 = any(&v293);
											if v294 {
												v324 = i60afb53d0346c994(cx, fp.wrapping_add(38400), v293, v216);
												(v236, v237, v238, v239, v240) = (v293, v324, v290, v291, v292);
												continue 'l67;
											} else {
												(v243, v244, v245) = (v290, v291, v292);
												break 'b84;
											}
										} else {
											(v243, v244, v245) = (v238, v239, v240);
											break 'b84;
										}
									} else {
										(v243, v244, v245) = (v238, v239, v240);
										break 'b84;
									}
								}
								v246 = bic_r(v149, v243);
								v247 = any(&v246);
								if v247 {
									'b112: {
										v328 = cne_r(v167, splat(4294967295u32 as u32));
										v329 = and_r(v246, v328);
										v330 = bic_r(v246, v328);
										v331 = any(&v329);
										if v331 {
											v334 = i1cd717ba207324ab(cx, fp.wrapping_add(38400), v329, a0, a1, v167, a2, a3, a4, v244);
											v337 = v334;
											break 'b112;
										} else {
											v337 = splat(v17 as u32);
											break 'b112;
										}
									}
									v339 = bsl_r(v246, bsl_r(v330, v244, v337), v245);
									v340 = orr_r(v243, v246);
									(v103, v104, v105) = (v340, v339, v244);
									break 'b11;
								} else {
									(v103, v104, v105) = (v243, v245, v244);
									break 'b11;
								}
							}
						} else {
							(v103, v104, v105) = (v148, v147, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v103, v104, v105) = (v116, v117, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v103, v104, v105) = (v54, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v106 = bic_r(v55, v103);
			v107 = any(&v106);
			if v107 {
				'b26: {
					v342 = lda_u64(v33, v106);
					v343 = add64(a0, splat64(208u64 as u64));
					v344 = ie6ad16e2a9370452(cx, fp.wrapping_add(38400), v106, v342, v343, v41);
					v346 = cne_r(v344, splat(4294967295u32 as u32));
					v347 = and_r(v106, v346);
					v348 = any(&v347);
					if v348 {
						v351 = fla((fp as u64).wrapping_add(38400), 56);
						cpy(at((fp as u64).wrapping_add(38400), iota(0), 56), l64(v343), &v347, 56);
						v353 = fla((fp as u64).wrapping_add(38408), 56);
						v354 = ld_u64(((fp as u64).wrapping_add(38408)) as *const u8, iota(0), 56);
						v359 = lda_u32_o(add64(v354, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v344)), R([vdupq_n_u32(0); 1]))), v347);
						v360 = ib5fb9ede14fc3752(cx, fp.wrapping_add(38400), v347, v343, v344);
						v362 = cge_r(v359, v360);
						v363 = and_r(v347, v362);
						v364 = bsl_r(v363, splat(0u32 as u32), v104);
						v365 = orr_r(v103, v363);
						v366 = bic_r(v347, v365);
						v367 = any(&v366);
						if v367 {
							v376 = fla((fp as u64).wrapping_add(44032), 56);
							cpy(at((fp as u64).wrapping_add(44032), iota(0), 56), l64(v343), &v366, 56);
							v378 = ld_u64(((fp as u64).wrapping_add(44032)) as *const u8, iota(0), 56);
							v379 = fla((fp as u64).wrapping_add(44064), 56);
							v380 = ld_u32(((fp as u64).wrapping_add(44064)) as *const u8, iota(0), 56);
							v385 = lda_u32_o(add64(v378, mul64(cat_w(add_r(v380, v344), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v366);
							v386 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(46592), v366, a0, v385);
							(v389, v390, v391, v392, v393) = (v366, v359, v365, v105, v364);
							'l29: loop {
								'b45: {
									v394 = any(&v389);
									if v394 {
										v404 = clt_r(v390, v360);
										v405 = and_r(v389, v404);
										v406 = any(&v405);
										if v406 {
											'b57: {
												v409 = i01e04e347b5ca260(cx, fp.wrapping_add(38400), v405, a0);
												v411 = ne64(v409, splat64(0u64 as u64));
												v412 = and_r(v405, v411);
												v413 = any(&v412);
												if v413 {
													{ let a = l64(add64(v409, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v412); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v420 = i623ee8c6123be6f6(cx, fp.wrapping_add(38400), v405, a0, a1, v386, v390);
												v422 = ceq_r(v420, R([vdupq_n_u32(0); 1]));
												v423 = and_r(v405, v422);
												v424 = bic_r(v405, v423);
												v425 = bic_r(v424, v391);
												v426 = any(&v425);
												if v426 {
													v429 = lda_u64(add64(v386, splat64(600u64 as u64)), v425);
													v435 = lda_u32(add64(v386, add64(v429, cat_w(mul_r(splat(4u32 as u32), v390), R([vdupq_n_u32(0); 1])))), v425);
													v436 = i36652f760ca8c752(cx, fp.wrapping_add(38400), v425, a0, a1, v390, v435, a3, a4, v392);
													v437 = bsl_r(v425, v436, v392);
													if a2 {
														v446 = bsl_r(v425, v436, v393);
														v447 = orr_r(v391, v425);
														(v440, v441, v442) = (v447, v437, v446);
														break 'b70;
													} else {
														(v440, v441, v442) = (v391, v437, v393);
														break 'b70;
													}
												} else {
													(v440, v441, v442) = (v391, v392, v393);
													break 'b70;
												}
											}
											v443 = bic_r(v405, v440);
											v444 = any(&v443);
											if v444 {
												v450 = add_r(v390, splat(1u32 as u32));
												(v389, v390, v391, v392, v393) = (v443, v450, v440, v441, v442);
												continue 'l29;
											} else {
												(v396, v397, v398) = (v440, v441, v442);
												break 'b45;
											}
										} else {
											(v396, v397, v398) = (v391, v392, v393);
											break 'b45;
										}
									} else {
										(v396, v397, v398) = (v391, v392, v393);
										break 'b45;
									}
								}
								v399 = bic_r(v366, v396);
								v400 = bsl_r(v399, v397, v398);
								v401 = orr_r(v396, v399);
								(v370, v371, v372) = (v401, v400, v397);
								break 'b26;
							}
						} else {
							(v370, v371, v372) = (v365, v364, v105);
							break 'b26;
						}
					} else {
						(v370, v371, v372) = (v103, v104, v105);
						break 'b26;
					}
				}
				v373 = bic_r(v106, v370);
				v374 = any(&v373);
				if v374 {
					v453 = fla((fp as u64).wrapping_add(38400), 56);
					cpy(at((fp as u64).wrapping_add(38400), iota(0), 56), l64(v343), &v373, 56);
					v455 = fla((fp as u64).wrapping_add(38440), 56);
					v456 = ld_u32(((fp as u64).wrapping_add(38440)) as *const u8, iota(0), 56);
					v457 = cle_r(v456, splat(1u32 as u32));
					v458 = v457;
					v459 = bic_r(v373, v458);
					v460 = fla((fp as u64).wrapping_add(38444), 56);
					v461 = ld_u32(((fp as u64).wrapping_add(38444)) as *const u8, iota(0), 56);
					v465 = ceq_r(orr_r(v457, ceq_r(v461, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v466 = and_r(v373, v465);
					v467 = bsl_r(v466, splat(0u32 as u32), v371);
					v468 = orr_r(v370, v466);
					v469 = bic_r(v373, v468);
					v470 = any(&v469);
					if v470 {
						'b54: {
							v473 = lda_u64(v33, v469);
							v474 = mul_r(splat(8u32 as u32), v41);
							v480 = lda_u32_o(add64(v473, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v474, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v469);
							v481 = lda_u64(v33, v469);
							v487 = lda_u32_o(add64(v481, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v474, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v469);
							v488 = ceq_r(v480, splat(4294967295u32 as u32));
							v489 = v488;
							v490 = bic_r(v469, v489);
							v491 = any(&v490);
							if v491 {
								'b58: {
									v494 = fla((fp as u64).wrapping_add(44288), 80);
									v495 = (l64(a0)[first(&v490) & 15] as u64);
									v497 = eq64(a0, splat64(v495 as u64));
									v498 = bic_r(v490, v497);
									v499 = any(&v498);
									if v499 {
										i9ed97bdfbfe94ba1(cx, fp.wrapping_add(47616), v490, a0, v480);
										v524 = fla((fp as u64).wrapping_add(56320), 80);
										cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v490, 80);
										break 'b58;
									} else {
										ic8c7ad680ec71fcd(cx, fp.wrapping_add(47616), v490, v495, v480);
										v528 = fla((fp as u64).wrapping_add(56320), 80);
										cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v490, 80);
										break 'b58;
									}
								}
								v532 = ld_u32(((fp as u64).wrapping_add(44288).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v533 = bsl_r(v490, v532, splat(0u32 as u32));
								v502 = v533;
								break 'b54;
							} else {
								v502 = splat(0u32 as u32);
								break 'b54;
							}
						}
						'b66: {
							v503 = lda_u64(v35, v469);
							v505 = lda_u32_o(add64(v503, v60), v469);
							v509 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v505.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v510 = bic_r(v469, v509);
							v512 = bsl_r(v510, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v513 = ie5d9356ac0d7d988(cx, fp.wrapping_add(38400), v469, a0);
							v514 = v512;
							v515 = i9e78ef41f24639a3(cx, fp.wrapping_add(38400), v469, v343, v514, v513);
							v516 = sub_r(R([vdupq_n_u32(0); 1]), v514);
							v517 = i9e78ef41f24639a3(cx, fp.wrapping_add(38400), v469, v343, v516, v513);
							v519 = ceq_r(v487, splat(4294967295u32 as u32));
							v520 = and_r(v469, v519);
							v521 = any(&v520);
							if v521 {
								v537 = orr_r(v488, ceq_r(v517, R([vdupq_n_u32(0); 1])));
								v538 = and_r(v520, v537);
								v539 = bsl_r(v538, splat(0u32 as u32), v467);
								v540 = orr_r(v468, v538);
								v541 = bic_r(v520, v540);
								v542 = any(&v541);
								if v542 {
									'b79: {
										v551 = fla((fp as u64).wrapping_add(13312), 376);
										v552 = fla((fp as u64).wrapping_add(25344), 376);
										v553 = (l64(a0)[first(&v541) & 15] as u64);
										v555 = eq64(a0, splat64(v553 as u64));
										v556 = bic_r(v541, v555);
										v557 = any(&v556);
										if v557 {
											i0a6f6ce25140bde8(cx, fp.wrapping_add(38400), v541, a0, v480);
											v561 = fla((fp as u64).wrapping_add(56320), 376);
											cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(56320), &v541, 376);
											break 'b79;
										} else {
											icb4a6b1717348632(cx, fp.wrapping_add(38400), v541, v553, v480);
											v565 = fla((fp as u64).wrapping_add(56320), 376);
											cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(56320), &v541, 376);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25344), &v541, 376);
									v569 = i60afb53d0346c994(cx, fp.wrapping_add(38400), v541, v551);
									(v571, v572, v573, v574, v575) = (v541, v569, v540, v372, v539);
									'l85: loop {
										'b105: {
											v576 = any(&v571);
											if v576 {
												v586 = cne_r(v572, splat(4294967295u32 as u32));
												v587 = and_r(v571, v586);
												v588 = any(&v587);
												if v588 {
													'b121: {
														v591 = i701786b7097aa1f1(cx, fp.wrapping_add(38400), v587, a0, a1, v41, v480, v572, v51);
														v592 = ceq_r(v591, R([vdupq_n_u32(0); 1]));
														v593 = v592;
														v594 = bic_r(v587, v593);
														v595 = any(&v594);
														if v595 {
															v598 = idd08bcce64eddb2f(cx, fp.wrapping_add(38400), v594, a0, a1, v41, v572, (-1i64 as i32));
															v600 = bsl_r(v594, ceq_r(v598, R([vdupq_n_u32(0); 1])), v592);
															v603 = v600;
															break 'b121;
														} else {
															v603 = v592;
															break 'b121;
														}
													}
													'b138: {
														v604 = v603;
														v605 = and_r(v587, v604);
														v606 = bic_r(v587, v605);
														v607 = bic_r(v606, v573);
														v608 = any(&v607);
														if v608 {
															'b144: {
																v610 = ifa4aa775d7093f51(cx, fp.wrapping_add(38400), v607, a0, a1, v41, a5, v572, v516, v480, a3, a4, v574);
																v611 = bsl_r(v607, v610, v574);
																if a2 {
																	v621 = bsl_r(v607, cgt_r(v611, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																	v624 = v621;
																	break 'b144;
																} else {
																	v624 = splat(if a2 { u32::MAX } else { 0 });
																	break 'b144;
																}
															}
															v625 = v624;
															v626 = and_r(v607, v625);
															v627 = bsl_r(v626, v611, v575);
															v628 = orr_r(v573, v626);
															(v614, v615, v616) = (v628, v611, v627);
															break 'b138;
														} else {
															(v614, v615, v616) = (v573, v574, v575);
															break 'b138;
														}
													}
													v617 = bic_r(v587, v614);
													v618 = any(&v617);
													if v618 {
														v630 = i60afb53d0346c994(cx, fp.wrapping_add(38400), v617, v551);
														(v571, v572, v573, v574, v575) = (v617, v630, v614, v615, v616);
														continue 'l85;
													} else {
														(v578, v579, v580) = (v614, v615, v616);
														break 'b105;
													}
												} else {
													(v578, v579, v580) = (v573, v574, v575);
													break 'b105;
												}
											} else {
												(v578, v579, v580) = (v573, v574, v575);
												break 'b105;
											}
										}
										v581 = bic_r(v541, v578);
										v582 = bsl_r(v581, v579, v580);
										v583 = orr_r(v578, v581);
										(v545, v546, v547) = (v583, v579, v582);
										break 'b66;
									}
								} else {
									(v545, v546, v547) = (v540, v372, v539);
									break 'b66;
								}
							} else {
								(v545, v546, v547) = (v468, v372, v467);
								break 'b66;
							}
						}
						v548 = bic_r(v469, v545);
						v549 = any(&v548);
						if v549 {
							'b88: {
								v633 = i01e04e347b5ca260(cx, fp.wrapping_add(38400), v548, a0);
								v634 = v515;
								v635 = and_r(v548, v634);
								v636 = bic_r(v548, v634);
								v637 = any(&v635);
								if v637 {
									v640 = bic_r(v635, v519);
									v641 = any(&v640);
									if v641 {
										'b106: {
											v647 = fla((fp as u64).wrapping_add(44288), 80);
											v648 = (l64(a0)[first(&v640) & 15] as u64);
											v650 = eq64(a0, splat64(v648 as u64));
											v651 = bic_r(v640, v650);
											v652 = any(&v651);
											if v652 {
												i9ed97bdfbfe94ba1(cx, fp.wrapping_add(47616), v640, a0, v487);
												v656 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v640, 80);
												break 'b106;
											} else {
												ic8c7ad680ec71fcd(cx, fp.wrapping_add(47616), v640, v648, v487);
												v660 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v640, 80);
												break 'b106;
											}
										}
										v664 = ld_u32(((fp as u64).wrapping_add(44288).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v665 = bsl_r(v640, v664, splat(0u32 as u32));
										v644 = v665;
										break 'b88;
									} else {
										v644 = splat(0u32 as u32);
										break 'b88;
									}
								} else {
									v644 = splat(v17 as u32);
									break 'b88;
								}
							}
							v645 = bsl_r(v636, v502, v644);
							(v667, v668, v669, v670, v671) = (v548, v502, v545, v546, v547);
							'l97: loop {
								'b117: {
									v672 = any(&v667);
									if v672 {
										v681 = clt_r(v668, v645);
										v682 = and_r(v667, v681);
										v683 = any(&v682);
										if v683 {
											'b132: {
												v687 = ne64(v633, splat64(0u64 as u64));
												v688 = and_r(v682, v687);
												v689 = any(&v688);
												if v689 {
													{ let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v688); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v696 = if39ebb51c2497990(cx, fp.wrapping_add(38400), v682, a0, v487, v668);
												v697 = ceq_r(v696, R([vdupq_n_u32(0); 1]));
												v698 = v697;
												v699 = bic_r(v682, v698);
												v700 = any(&v699);
												if v700 {
													v702 = i701786b7097aa1f1(cx, fp.wrapping_add(38400), v699, a0, a1, v41, v487, v668, v51);
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 1])), v697);
													v707 = v704;
													break 'b147;
												} else {
													v707 = v697;
													break 'b147;
												}
											}
											'b157: {
												v708 = v707;
												v709 = bic_r(v682, v708);
												v710 = any(&v709);
												if v710 {
													v712 = idd08bcce64eddb2f(cx, fp.wrapping_add(38400), v709, a0, a1, v41, v668, (1i64 as i32));
													v714 = bsl_r(v709, ceq_r(v712, R([vdupq_n_u32(0); 1])), v707);
													v717 = v714;
													break 'b157;
												} else {
													v717 = v707;
													break 'b157;
												}
											}
											'b169: {
												v718 = v717;
												v719 = and_r(v682, v718);
												v720 = bic_r(v682, v719);
												v721 = bic_r(v720, v669);
												v722 = any(&v721);
												if v722 {
													'b174: {
														v724 = ifa4aa775d7093f51(cx, fp.wrapping_add(38400), v721, a0, a1, v41, a5, v668, v514, v487, a3, a4, v670);
														v725 = bsl_r(v721, v724, v670);
														if a2 {
															v735 = bsl_r(v721, cgt_r(v725, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
															v738 = v735;
															break 'b174;
														} else {
															v738 = splat(if a2 { u32::MAX } else { 0 });
															break 'b174;
														}
													}
													v739 = v738;
													v740 = and_r(v721, v739);
													v741 = bsl_r(v740, v725, v671);
													v742 = orr_r(v669, v740);
													(v728, v729, v730) = (v742, v725, v741);
													break 'b169;
												} else {
													(v728, v729, v730) = (v669, v670, v671);
													break 'b169;
												}
											}
											v731 = bic_r(v682, v728);
											v732 = any(&v731);
											if v732 {
												v744 = add_r(v668, splat(1u32 as u32));
												(v667, v668, v669, v670, v671) = (v731, v744, v728, v729, v730);
												continue 'l97;
											} else {
												(v674, v675, v676) = (v728, v729, v730);
												break 'b117;
											}
										} else {
											(v674, v675, v676) = (v669, v670, v671);
											break 'b117;
										}
									} else {
										(v674, v675, v676) = (v669, v670, v671);
										break 'b117;
									}
								}
								v677 = bic_r(v548, v674);
								v678 = any(&v677);
								if v678 {
									v749 = orr_r(v488, ceq_r(v517, R([vdupq_n_u32(0); 1])));
									v750 = and_r(v677, v749);
									v751 = bsl_r(v750, v675, v676);
									v752 = orr_r(v674, v750);
									v753 = bic_r(v677, v752);
									v754 = any(&v753);
									if v754 {
										(v759, v760) = (v753, v487);
										'l141: loop {
											'b156: {
												v761 = any(&v759);
												if v761 {
													v768 = cne_r(v760, splat(4294967295u32 as u32));
													v771 = and_r(v768, cne_r(v760, v480));
													v772 = and_r(v759, v771);
													v773 = any(&v772);
													if v773 {
														'b164: {
															v776 = fla((fp as u64).wrapping_add(13824), 80);
															v777 = (l64(a0)[first(&v772) & 15] as u64);
															v779 = eq64(a0, splat64(v777 as u64));
															v780 = bic_r(v772, v779);
															v781 = any(&v780);
															if v781 {
																i9ed97bdfbfe94ba1(cx, fp.wrapping_add(38400), v772, a0, v760);
																v785 = fla((fp as u64).wrapping_add(47104), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47104), &v772, 80);
																break 'b164;
															} else {
																ic8c7ad680ec71fcd(cx, fp.wrapping_add(38400), v772, v777, v760);
																v789 = fla((fp as u64).wrapping_add(47104), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47104), &v772, 80);
																break 'b164;
															}
														}
														v793 = ld_u32(((fp as u64).wrapping_add(13824).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v794 = bsl_r(v772, v793, v760);
														v795 = bic_r(v772, v752);
														(v759, v760) = (v795, v794);
														continue 'l141;
													} else {
														break 'b156;
													}
												} else {
													break 'b156;
												}
											}
											'b166: {
												v764 = ceq_r(v760, v480);
												v765 = and_r(v753, v764);
												v766 = any(&v765);
												if v766 {
													v797 = bsl_r(v765, v487, v760);
													(v806, v807, v808, v809, v810, v811) = (v765, v797, splat(v17 as u32), v752, v675, v751);
													'l165: loop {
														'b179: {
															v812 = any(&v806);
															if v812 {
																v819 = cne_r(v807, v480);
																v820 = and_r(v806, v819);
																v821 = any(&v820);
																if v821 {
																	'b185: {
																		v824 = fla((fp as u64).wrapping_add(13824), 80);
																		v825 = fla((fp as u64).wrapping_add(16384), 80);
																		v826 = (l64(a0)[first(&v820) & 15] as u64);
																		v828 = eq64(a0, splat64(v826 as u64));
																		v829 = bic_r(v820, v828);
																		v830 = any(&v829);
																		if v830 {
																			i9ed97bdfbfe94ba1(cx, fp.wrapping_add(38400), v820, a0, v807);
																			v834 = fla((fp as u64).wrapping_add(47104), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47104), &v820, 80);
																			break 'b185;
																		} else {
																			ic8c7ad680ec71fcd(cx, fp.wrapping_add(38400), v820, v826, v807);
																			v838 = fla((fp as u64).wrapping_add(47104), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47104), &v820, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v820, 80);
																	v843 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v844 = bsl_r(v820, v843, v808);
																	v845 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(38400), v820, v824);
																	(v847, v848, v849, v850, v851) = (v820, 0u32, v809, v810, v811);
																	'l189: loop {
																		'b197: {
																			v852 = any(&v847);
																			if v852 {
																				v861 = clt_r(splat(v848 as u32), v845);
																				v862 = and_r(v847, v861);
																				v863 = any(&v862);
																				if v863 {
																					'b203: {
																						v867 = ne64(v633, splat64(0u64 as u64));
																						v868 = and_r(v862, v867);
																						v869 = any(&v868);
																						if v869 {
																							{ let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v868); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v876 = i56efdee853dbda2a(cx, fp.wrapping_add(38400), v862, a0, v824, splat(v848 as u32));
																						v877 = ceq_r(v876, splat(4294967295u32 as u32));
																						v879 = orr_r(v877, cge_r(v876, v502));
																						v880 = v879;
																						v881 = bic_r(v862, v880);
																						v882 = any(&v881);
																						if v882 {
																							v884 = if39ebb51c2497990(cx, fp.wrapping_add(38400), v881, a0, v844, v876);
																							v886 = bsl_r(v881, ceq_r(v884, R([vdupq_n_u32(0); 1])), v879);
																							v889 = v886;
																							break 'b209;
																						} else {
																							v889 = v879;
																							break 'b209;
																						}
																					}
																					'b215: {
																						v890 = v889;
																						v891 = bic_r(v862, v890);
																						v892 = any(&v891);
																						if v892 {
																							v894 = i701786b7097aa1f1(cx, fp.wrapping_add(38400), v891, a0, a1, v41, v480, v876, v51);
																							v896 = bsl_r(v891, ceq_r(v894, R([vdupq_n_u32(0); 1])), v889);
																							v899 = v896;
																							break 'b215;
																						} else {
																							v899 = v889;
																							break 'b215;
																						}
																					}
																					'b223: {
																						v900 = v899;
																						v901 = bic_r(v862, v900);
																						v902 = any(&v901);
																						if v902 {
																							v904 = idd08bcce64eddb2f(cx, fp.wrapping_add(38400), v901, a0, a1, v41, v876, (-1i64 as i32));
																							v906 = bsl_r(v901, ceq_r(v904, R([vdupq_n_u32(0); 1])), v899);
																							v909 = v906;
																							break 'b223;
																						} else {
																							v909 = v899;
																							break 'b223;
																						}
																					}
																					'b231: {
																						v910 = v909;
																						v911 = and_r(v862, v910);
																						v912 = bic_r(v862, v911);
																						v913 = bic_r(v912, v849);
																						v914 = any(&v913);
																						if v914 {
																							'b232: {
																								v916 = ifa4aa775d7093f51(cx, fp.wrapping_add(38400), v913, a0, a1, v41, a5, v876, v516, v480, a3, a4, v850);
																								v917 = bsl_r(v913, v916, v850);
																								if a2 {
																									v927 = bsl_r(v913, cgt_r(v917, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																									v930 = v927;
																									break 'b232;
																								} else {
																									v930 = splat(if a2 { u32::MAX } else { 0 });
																									break 'b232;
																								}
																							}
																							v931 = v930;
																							v932 = and_r(v913, v931);
																							v933 = bsl_r(v932, v917, v851);
																							v934 = orr_r(v849, v932);
																							(v920, v921, v922) = (v934, v917, v933);
																							break 'b231;
																						} else {
																							(v920, v921, v922) = (v849, v850, v851);
																							break 'b231;
																						}
																					}
																					v923 = bic_r(v862, v920);
																					v924 = any(&v923);
																					if v924 {
																						v936 = v848.wrapping_add(1u32);
																						(v847, v848, v849, v850, v851) = (v923, v936, v920, v921, v922);
																						continue 'l189;
																					} else {
																						(v854, v855, v856) = (v920, v921, v922);
																						break 'b197;
																					}
																				} else {
																					(v854, v855, v856) = (v849, v850, v851);
																					break 'b197;
																				}
																			} else {
																				(v854, v855, v856) = (v849, v850, v851);
																				break 'b197;
																			}
																		}
																		v857 = bic_r(v820, v854);
																		v858 = bsl_r(v857, v844, v807);
																		(v806, v807, v808, v809, v810, v811) = (v857, v858, v844, v854, v855, v856);
																		continue 'l165;
																	}
																} else {
																	break 'b179;
																}
															} else {
																break 'b179;
															}
														}
														v814 = bic_r(v765, v809);
														v815 = bsl_r(v814, v810, v811);
														v816 = orr_r(v809, v814);
														(v800, v801, v802) = (v816, v810, v815);
														break 'b166;
													}
												} else {
													(v800, v801, v802) = (v752, v675, v751);
													break 'b166;
												}
											}
											v803 = bic_r(v753, v800);
											v804 = any(&v803);
											if v804 {
												(v941, v942, v943, v944, v945) = (v803, 0u32, v800, v801, v802);
												'l180: loop {
													'b188: {
														v946 = any(&v941);
														if v946 {
															v955 = clt_r(splat(v942 as u32), v502);
															v956 = and_r(v941, v955);
															v957 = any(&v956);
															if v957 {
																'b194: {
																	v961 = ne64(v633, splat64(0u64 as u64));
																	v962 = and_r(v956, v961);
																	v963 = any(&v962);
																	if v963 {
																		{ let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v962); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v970 = if39ebb51c2497990(cx, fp.wrapping_add(38400), v956, a0, v480, splat(v942 as u32));
																	v971 = ceq_r(v970, R([vdupq_n_u32(0); 1]));
																	v972 = v971;
																	v973 = bic_r(v956, v972);
																	v974 = any(&v973);
																	if v974 {
																		v976 = if39ebb51c2497990(cx, fp.wrapping_add(38400), v973, a0, v487, splat(v942 as u32));
																		v977 = bsl_r(v973, v976, v971);
																		v980 = v977;
																		break 'b202;
																	} else {
																		v980 = v971;
																		break 'b202;
																	}
																}
																'b208: {
																	v981 = v980;
																	v982 = bic_r(v956, v981);
																	v983 = any(&v982);
																	if v983 {
																		v985 = i701786b7097aa1f1(cx, fp.wrapping_add(38400), v982, a0, a1, v41, v480, splat(v942 as u32), v51);
																		v987 = bsl_r(v982, ceq_r(v985, R([vdupq_n_u32(0); 1])), v980);
																		v990 = v987;
																		break 'b208;
																	} else {
																		v990 = v980;
																		break 'b208;
																	}
																}
																'b214: {
																	v991 = v990;
																	v992 = bic_r(v956, v991);
																	v993 = any(&v992);
																	if v993 {
																		v995 = idd08bcce64eddb2f(cx, fp.wrapping_add(38400), v992, a0, a1, v41, splat(v942 as u32), (-1i64 as i32));
																		v997 = bsl_r(v992, ceq_r(v995, R([vdupq_n_u32(0); 1])), v990);
																		v1000 = v997;
																		break 'b214;
																	} else {
																		v1000 = v990;
																		break 'b214;
																	}
																}
																'b222: {
																	v1001 = v1000;
																	v1002 = and_r(v956, v1001);
																	v1003 = bic_r(v956, v1002);
																	v1004 = bic_r(v1003, v943);
																	v1005 = any(&v1004);
																	if v1005 {
																		'b224: {
																			v1007 = ifa4aa775d7093f51(cx, fp.wrapping_add(38400), v1004, a0, a1, v41, a5, splat(v942 as u32), v516, v480, a3, a4, v944);
																			v1008 = bsl_r(v1004, v1007, v944);
																			if a2 {
																				v1018 = bsl_r(v1004, cgt_r(v1008, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																				v1021 = v1018;
																				break 'b224;
																			} else {
																				v1021 = splat(if a2 { u32::MAX } else { 0 });
																				break 'b224;
																			}
																		}
																		v1022 = v1021;
																		v1023 = and_r(v1004, v1022);
																		v1024 = bsl_r(v1023, v1008, v945);
																		v1025 = orr_r(v943, v1023);
																		(v1011, v1012, v1013) = (v1025, v1008, v1024);
																		break 'b222;
																	} else {
																		(v1011, v1012, v1013) = (v943, v944, v945);
																		break 'b222;
																	}
																}
																v1014 = bic_r(v956, v1011);
																v1015 = any(&v1014);
																if v1015 {
																	v1027 = v942.wrapping_add(1u32);
																	(v941, v942, v943, v944, v945) = (v1014, v1027, v1011, v1012, v1013);
																	continue 'l180;
																} else {
																	(v948, v949, v950) = (v1011, v1012, v1013);
																	break 'b188;
																}
															} else {
																(v948, v949, v950) = (v943, v944, v945);
																break 'b188;
															}
														} else {
															(v948, v949, v950) = (v943, v944, v945);
															break 'b188;
														}
													}
													v951 = bic_r(v803, v948);
													v952 = bsl_r(v951, v949, v950);
													v71 = v952;
													break 'b8;
												}
											} else {
												v71 = v802;
												break 'b8;
											}
										}
									} else {
										v71 = v751;
										break 'b8;
									}
								} else {
									v71 = v676;
									break 'b8;
								}
							}
						} else {
							v71 = v547;
							break 'b8;
						}
					} else {
						v71 = v467;
						break 'b8;
					}
				} else {
					v71 = v371;
					break 'b8;
				}
			} else {
				v71 = v104;
				break 'b8;
			}
		} else {
			v71 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v71;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39b383c31fc857a4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ie959e17982a32708(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39d6aae5bdb6e912(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i922f5364bad5fde4(cx, fp.wrapping_add(2048), v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `wv_room_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a925865dee8cfad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u64, a5: u64) -> bool {
	let mut v3: R<1>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v50: bool;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	'b3: {
		v3 = k;
		v19 = a1.wrapping_add(324u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v27.wrapping_shr(28u32 as u32) != 9u32)) {
			v50 = false;
			break 'b3;
		} else {
			if ((((v27 & 268435455u32)) == 0u32)) {
				v50 = false;
				break 'b3;
			} else {
				v36 = (((v19 as u64)) as *const u32).read_unaligned();
				v43 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v44 = i4445c39fcefbe17c(cx, fp.wrapping_add(2560), v3, a0, v43, a3);
				v47 = (((a0.wrapping_add(((v44 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 != 9u32)) {
					v50 = false;
					break 'b3;
				} else {
					v55 = a0.wrapping_add(((v44.wrapping_add(24u32) as u64)));
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					if ((v56 == 4294967295u32)) {
						v50 = false;
						break 'b3;
					} else {
						v60 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v60);
						v62 = (((a4 as u64)) as *const u32).read_unaligned();
						v63 = 4u32.wrapping_add(v62);
						v64 = (((v19 as u64)) as *const u32).read_unaligned();
						v71 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_mul(a2).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a5 as u64)) as *mut u32).write_unaligned(v71);
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

/// `po_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ab1ec58b5e05c2f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64, a4: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v35: R<1>;
	let mut v40: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v42: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v78: u32;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	'b4: {
		v1 = k;
		v101 = fla((fp as u64).wrapping_add(0), 4);
		v102 = (fp as u64).wrapping_add(0);
		v103 = a3.wrapping_sub(v102);
		v104 = add64(v101, splat64(v103 as u64));
		v105 = fla((fp as u64).wrapping_add(0), 4);
		v106 = (fp as u64).wrapping_add(0);
		v107 = a4.wrapping_sub(v106);
		v108 = add64(v105, splat64(v107 as u64));
		v16 = ic9192db0635ee854(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v19 = lda_u64(a1, v1);
		v20 = i67cec88005b74816(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v21 = ifeb2060a6f9b1ea1(cx, fp.wrapping_add(13824), v1, v19, v16, v20);
		v23 = cne_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lo::<1, 2>(v16);
			v29 = add64(a1, splat64(8u64 as u64));
			v30 = lda_u64(v29, v25);
			v32 = lda_u32_o(add64(v30, splat64(320u64 as u64)), v25);
			(v37, v38, v39) = (v25, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v40 = any(&v37);
					if v40 {
						v50 = clt_r(splat(v38 as u32), v32);
						v53 = and_r(v50, ceq_r(v39, splat(4294967295u32 as u32)));
						v54 = and_r(v37, v53);
						v55 = any(&v54);
						if v55 {
							v58 = cne_r(v28, splat(0u32 as u32));
							v59 = v58;
							v60 = and_r(v54, v59);
							v61 = lda_u64(v29, v60);
							v68 = lda_u32(add64(v61, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v38).wrapping_add(0u32))) as u64)) as u64)), v60);
							v71 = and_r(v58, ceq_r(v68, v28));
							v72 = and_r(v54, v71);
							v73 = bsl_r(v72, splat(v38 as u32), v39);
							v74 = bic_r(v54, v24);
							v75 = any(&v74);
							if v75 {
								v78 = v38.wrapping_add(1u32);
								(v37, v38, v39) = (v74, v78, v73);
								continue 'l3;
							} else {
								v42 = v73;
								break 'b9;
							}
						} else {
							v42 = v39;
							break 'b9;
						}
					} else {
						v42 = v39;
						break 'b9;
					}
				}
				v44 = ceq_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v25, v44);
				v46 = orr_r(v24, v45);
				v47 = bic_r(v25, v46);
				v48 = any(&v47);
				if v48 {
					v81 = lda_u64(v29, v47);
					v82 = mul_r(splat(8u32 as u32), v42);
					v88 = lda_u32_o(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v47);
					{ let v = v88; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v47, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v90 = lda_u64(v29, v47);
					v96 = lda_u32_o(add64(v90, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v47);
					{ let v = v96; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v47, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v98 = bsl_r(v47, v42, splat(4294967295u32 as u32));
					v35 = v98;
					break 'b4;
				} else {
					v35 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `ch_parts_chains`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ad06b31975a4b4f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v27: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v31: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				v14 = a1.wrapping_add(168u32.wrapping_mul(v11));
				v18 = (((a0.wrapping_add(((v14.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
				v22 = (((a0.wrapping_add(((v14.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
				v24 = v12.wrapping_add(v18.wrapping_add(v22));
				v25 = any(&v0);
				if v25 {
					v31 = v11.wrapping_add(1u32);
					if v25 {
						if ((v31 < a2)) {
							(v11, v12) = (v31, v24);
							continue 'l3;
						} else {
							v27 = v24;
							break 'b4;
						}
					} else {
						v27 = v24;
						break 'b4;
					}
				} else {
					v27 = v24;
					break 'b4;
				}
			}
		} else {
			v27 = 0u32;
			break 'b4;
		}
	}
	return v27;
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ad6d3f8e4f0e04c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32) -> u32 {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v51: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v59: u32;
	let mut v61: bool;
	let mut v64: bool;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v29 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29.wrapping_shr(28u32 as u32) != 6u32)) {
			v51 = 4294967295u32;
			break 'b3;
		} else {
			v34 = i5c6de5ab27931bf4(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9);
			if ((v34 == 4294967295u32)) {
				v51 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v38 = (((v21 as u64)) as *const u32).read_unaligned();
					v45 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v38.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v46 = i4445c39fcefbe17c(cx, fp.wrapping_add(10752), v1, a1, v45, a9);
					v47 = ifd76fcdc950e1153(cx, fp.wrapping_add(10752), v1, a1, a4, a6, a8, a9, a10);
					v48 = i6c9bb612be7be712(cx, fp.wrapping_add(10752), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v46, v47, a9, a10);
					v49 = (v48 != 4294967295u32);
					if v49 {
						v59 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v48).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v61 = (v59 == a8.wrapping_add(1u32));
						v64 = v61;
						break 'b8;
					} else {
						v64 = v49;
						break 'b8;
					}
				}
				if v64 {
					v51 = v48;
					break 'b3;
				} else {
					v51 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v51;
}

/// `wv_writer`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ae591dbcfe87405(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v25: u32;
	let mut v40: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v51: bool;
	let mut v54: bool;
	let mut v56: bool;
	let mut v59: bool;
	'b3: {
		v2 = k;
		v17 = a2.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v18.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v25 != 1610612737u32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v29 = (((v17 as u64)) as *const u32).read_unaligned();
			v36 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = i4445c39fcefbe17c(cx, fp.wrapping_add(2560), v2, a0, v36, a4);
			v38 = i657c796f325f6613(cx, fp.wrapping_add(2560), v2, a0, v37);
			if v38 {
				v40 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v43 = i19f7717ab5a26b32(cx, fp.wrapping_add(2560), v2, a0, a1, a2, a3, a4, a5);
					v44 = (v43 != 4294967295u32);
					if v44 {
						v46 = (v43 != 4294967294u32);
						v49 = v46;
						break 'b8;
					} else {
						v49 = v44;
						break 'b8;
					}
				}
				'b11: {
					if v49 {
						v51 = (v43 != 4294967293u32);
						v54 = v51;
						break 'b11;
					} else {
						v54 = v49;
						break 'b11;
					}
				}
				'b14: {
					if v54 {
						v56 = (v43 != 4294967292u32);
						v59 = v56;
						break 'b14;
					} else {
						v59 = v54;
						break 'b14;
					}
				}
				if v59 {
					v40 = v43;
					break 'b3;
				} else {
					v40 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `i128_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3af76263a9372fd1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64) {
	let mut v0: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v41 = fla((fp as u64).wrapping_add(0), 4);
	v42 = (fp as u64).wrapping_add(0);
	v43 = a1.wrapping_sub(v42);
	v44 = add64(v41, splat64(v43 as u64));
	v5 = add64(v44, splat64(256u64 as u64));
	v6 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v18 = lda_u64(a0, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v29 = lda_u64(v7, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v27, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v30, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(1024), 16);
	cpyb((fp as u64).wrapping_add(1024), (fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `phase_pscan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b14d1072eca9ad6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: u32, a4: u64, a5: u64) {
	let mut v3: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v25: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v107: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v96: u32;
	v3 = k;
	v16 = lda_u64(a0, v3);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v3);
	(v20, v21, v22) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v33 = clt_r(splat(v21 as u32), v18);
				v34 = and_r(v20, v33);
				v35 = any(&v34);
				if v35 {
					'b13: {
						v38 = add_r(splat(v21 as u32), a2);
						v40 = clt_r(v38, v18);
						v41 = and_r(v34, v40);
						v42 = bic_r(v34, v40);
						v43 = lda_u64(a0, v41);
						v45 = lda_u32(add64(a0, splat64(52u64 as u64)), v41);
						v46 = mul_r(splat(4u32 as u32), v38);
						v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 1]))), v41);
						v51 = bsl_r(v42, splat(0u32 as u32), v50);
						v52 = fla((fp as u64).wrapping_add(4608), 8);
						v53 = fla((fp as u64).wrapping_add(4864), 8);
						ic347739698bbe823(cx, fp.wrapping_add(5632), v34, v51, a2, a3, a4);
						v55 = fla((fp as u64).wrapping_add(8704), 8);
						cpyb((fp as u64).wrapping_add(4864), (fp as u64).wrapping_add(8704), &v34, 8);
						cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(4864), &v34, 8);
						v58 = any(&v41);
						if v58 {
							'b14: {
								v62 = cne_r(v51, splat(0u32 as u32));
								v63 = and_r(v41, v62);
								v64 = any(&v63);
								if v64 {
									v72 = lda_u64(a0, v63);
									v74 = lda_u32(add64(a0, splat64(56u64 as u64)), v63);
									v75 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v72, cat_w(add_r(v74, mul_r(splat(4u32 as u32), add_r(v22, v75))), R([vdupq_n_u32(0); 1]))), v63, v38);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v84 = lda_u64(a0, v41);
							v86 = lda_u32(add64(a0, splat64(24u64 as u64)), v41);
							v89 = add64(v84, cat_w(add_r(v86, v46), R([vdupq_n_u32(0); 1])));
							v90 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v89, v41, sub_r(add_r(add_r(v22, v90), v51), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v67 = fla((fp as u64).wrapping_add(4612), 8);
					v68 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v70 = bsl_r(v34, add_r(v22, v68), v22);
					if v35 {
						v96 = v21.wrapping_add(a3);
						(v20, v21, v22) = (v34, v96, v70);
						continue 'l1;
					} else {
						v25 = v70;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v27 = cne_r(a2, splat(0u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v99 = lda_u64(a0, v29);
			v101 = lda_u32(add64(a0, splat64(56u64 as u64)), v29);
			sta_u32_o(add64(v99, cat_w(add_r(v101, mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 1]))), v29, v18);
			v107 = lda_u64(a0, v29);
			sta_u32_o(add64(v107, splat64(20u64 as u64)), v29, v25);
			v111 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v112 = (v111 as u32);
			v113 = (words1(v25)[first(&v29) & 15] as u32);
			v114 = i0f5386d9ae62238e(cx, fp.wrapping_add(5632), v29, a1, a5, 1u32, v112, v113);
			return ;
		} else {
			return ;
		}
	}
}

/// `ch_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b34bab3bc7dfe7d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v15: bool;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<1>;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(7936), 376);
			v22 = fla((fp as u64).wrapping_add(40192), 376);
			v23 = (fp as u64).wrapping_add(52224);
			i81813b3c17175077(cx, fp.wrapping_add(76800), v3, a0, v17);
			v25 = (fp as u64).wrapping_add(94720);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(40192), iota(0), 376), [(v23 as u64); 16], &v3, 376);
			v28 = fla((fp as u64).wrapping_add(40496), 376);
			stj_u32(v3, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(40472), 376);
			stj_u64(v3, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(40456), 376);
			stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(40464), 376);
			stj_u64(v3, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(64512), 376);
			cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(40192), &v3, 376);
			v38 = fla((fp as u64).wrapping_add(19968), 376);
			cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(64512), &v3, 376);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19968), &v3, 376);
			v41 = i60afb53d0346c994(cx, fp.wrapping_add(33280), v3, v21);
			(v45, v46, v47, v48) = (v3, v41, splat(if v15 { u32::MAX } else { 0 }), v11);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = ib970d53ed4c37558(cx, fp.wrapping_add(33280), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = ne64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = ib970d53ed4c37558(cx, fp.wrapping_add(33280), v65, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v70 = fla((fp as u64).wrapping_add(32256), 8);
									v71 = i1998f04f6a9d941d(cx, fp.wrapping_add(33280), v65, splat64(a0 as u64), a1, v69, v70);
									v73 = bsl_r(v65, ceq_r(v71, splat(1u32 as u32)), v63);
									v76 = v73;
									break 'b12;
								} else {
									v76 = v63;
									break 'b12;
								}
							}
							v77 = v76;
							v78 = and_r(v58, v77);
							v79 = fla((fp as u64).wrapping_add(32256), 8);
							v80 = ld64n((fp as u64).wrapping_add(32256) as u64);
							v83 = and_r(v76, eq64(v80, a4));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(if true { u32::MAX } else { 0 }), v47);
							v86 = orr_r(v48, v84);
							v87 = bic_r(v58, v86);
							v88 = any(&v87);
							if v88 {
								v90 = i60afb53d0346c994(cx, fp.wrapping_add(33280), v87, v21);
								(v45, v46, v47, v48) = (v87, v90, v85, v86);
								continue 'l4;
							} else {
								(v51, v52) = (v86, v85);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v3, v51);
				v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `ow_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b47cfb433ee1c32(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v15: R<2>;
	let mut v23: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v18 = clt_r(splat(v11 as u32), a3);
				v19 = and_r(v10, v18);
				v20 = any(&v19);
				if v20 {
					v23 = lda_u64(a0, v19);
					v27 = lda_u32(add64(a2, splat64((((v11 as u64)).wrapping_mul(4u64)) as u64)), v19);
					v28 = ife3218ea1fbb6602(cx, fp.wrapping_add(9728), v19, a0, a1, v27);
					v30 = i799332520f463e16(cx, fp.wrapping_add(9728), v19, v23, 0u32, v12, v28);
					v31 = bsl_w(v19, v30, v12);
					if v20 {
						v34 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v19, v34, v31);
						continue 'l1;
					} else {
						v15 = v31;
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
		return v15;
	}
}

/// `wave_map_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ba90cc94e90a298(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ide0c63bf2c7632d0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c03e8d844d4874d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: i64;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a1)[first(&v1) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = add64(a0, splat64(180u64 as u64));
				v26 = lda_u32(v25, v1);
				v27 = i9713e780f8a96329(cx, fp.wrapping_add(17408), v1, a0, v26, a4, splat(2u32 as u32));
				v28 = lda_u32(v25, v1);
				v29 = i9713e780f8a96329(cx, fp.wrapping_add(17408), v1, a0, v28, a4, splat(3u32 as u32));
				v30 = add_r(a5, splat(1u32 as u32));
				v31 = if800e9ff894f0387(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v27, v29);
				v32 = ceq_r(v30, v31);
				v33 = v32;
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u32(v25, v34);
					v42 = i9713e780f8a96329(cx, fp.wrapping_add(9728), v34, a0, v41, a4, splat(4u32 as u32));
					v44 = lda_u32_o(add64(a1, splat64(428u64 as u64)), v34);
					v47 = bsl_r(v34, eq64(v42, cat_w(v44, R([vdupq_n_u32(0); 1]))), v32);
					v50 = v47;
					break 'b6;
				} else {
					v50 = v32;
					break 'b6;
				}
			}
			v51 = v50;
			v52 = bic_r(v1, v51);
			v53 = ((-1i64 as i32) as i64);
			v56 = i8bf6c0a85da039b0(cx, fp.wrapping_add(9728), v1, a0, a2, a3, v27, v29, bsl_w(v52, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v53 as u64)));
			v39 = v56;
			break 'b5;
		} else {
			v37 = ib336d527930ff1e1(cx, fp.wrapping_add(0), v1, v14, v18, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_reaches`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c10df942ad3b6e9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: bool;
	let mut v16: bool;
	let mut v18: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v28: bool;
	let mut v32: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v52: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v53: bool;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: bool;
	let mut v57: bool;
	let mut v73: u64;
	let mut v74: u32;
	let mut v170: bool;
	let mut v58: bool;
	let mut v81: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v156: u32;
	let mut v92: u32;
	let mut v172: u32;
	let mut v173: bool;
	let mut v94: u32;
	let mut v98: u32;
	let mut v99: bool;
	let mut v175: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: bool;
	let mut v189: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v204: bool;
	let mut v205: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v210: u32;
	let mut v103: bool;
	let mut v136: u32;
	let mut v148: u32;
	let mut v105: bool;
	let mut v144: u32;
	'b4: {
		v2 = k;
		v15 = false;
		v16 = (0u32 < a1);
		if v16 {
			v18 = 0u32;
			'l3: loop {
				v23 = a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v18)).wrapping_add(8u32) as u64)));
				v24 = (((v23 as u64)) as *const u32).read_unaligned();
				(((v23 as u64)) as *mut u32).write_unaligned(((v24 & ((!4u32)))));
				v28 = any(&v2);
				if v28 {
					v32 = v18.wrapping_add(1u32);
					if v28 {
						if ((v32 < a1)) {
							v18 = v32;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			if v16 {
				(v42, v43) = (0u32, false);
				'l11: loop {
					'b19: {
						v45 = 2560u32.wrapping_add(24u32.wrapping_mul(v42));
						v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						v50 = (v49 == 0u32);
						if v50 {
							v63 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = (v63 > 0u32);
							v67 = v64;
							break 'b19;
						} else {
							v67 = v50;
							break 'b19;
						}
					}
					'b27: {
						if ((!v67)) {
							v57 = v43;
							break 'b27;
						} else {
							v73 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
							v74 = (((v73 as u64)) as *const u32).read_unaligned();
							if ((((v74 & 4u32)) != 0u32)) {
								v57 = v43;
								break 'b27;
							} else {
								v81 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v86 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v81)) as u64))) as u64)) as *const u32).read_unaligned();
								v90 = (((a0.wrapping_add(((v86.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if v16 {
									v92 = 0u32;
									'l41: loop {
										'b49: {
											v94 = 2560u32.wrapping_add(24u32.wrapping_mul(v92));
											v98 = (((a0.wrapping_add(((v94.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v99 = (v98 == 0u32);
											if v99 {
												v111 = (((a0.wrapping_add(((v94.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v112 = (v111 > 0u32);
												v115 = v112;
												break 'b49;
											} else {
												v115 = v99;
												break 'b49;
											}
										}
										'b57: {
											if ((!v115)) {
												break 'b57;
											} else {
												'b66: {
													v121 = (((a0.wrapping_add(((v94 as u64))) as u64)) as *const u32).read_unaligned();
													v126 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v121)) as u64))) as u64)) as *const u32).read_unaligned();
													v130 = (((a0.wrapping_add(((v126.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v130 != a3)) {
														v136 = (((a0.wrapping_add(((v94.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((((v136 & 4u32)) == 0u32)) {
															break 'b57;
														} else {
															break 'b66;
														}
													} else {
														break 'b66;
													}
												}
												v105 = i5e6fd178d3f984ea(cx, fp.wrapping_add(3072), v2, a0, a2, v92, v90);
												if ((!v105)) {
													break 'b57;
												} else {
													v144 = (((v73 as u64)) as *const u32).read_unaligned();
													(((v73 as u64)) as *mut u32).write_unaligned(((v144 | 4u32)));
													v57 = true;
													break 'b27;
												}
											}
										}
										v103 = any(&v2);
										if v103 {
											v148 = v92.wrapping_add(1u32);
											if v103 {
												if ((v148 < a1)) {
													v92 = v148;
													continue 'l41;
												} else {
													v57 = v43;
													break 'b27;
												}
											} else {
												v57 = v43;
												break 'b27;
											}
										} else {
											v57 = v43;
											break 'b27;
										}
									}
								} else {
									v57 = v43;
									break 'b27;
								}
							}
						}
					}
					v58 = any(&v2);
					if v58 {
						v156 = v42.wrapping_add(1u32);
						if v58 {
							if ((v156 < a1)) {
								(v42, v43) = (v156, v57);
								continue 'l11;
							} else {
								v52 = v57;
								break 'b12;
							}
						} else {
							v52 = v57;
							break 'b12;
						}
					} else {
						v52 = v57;
						break 'b12;
					}
				}
			} else {
				v52 = false;
				break 'b12;
			}
		}
		'b22: {
			v53 = any(&v2);
			if v53 {
				if v52 {
					continue 'l4;
				} else {
					break 'b22;
				}
			} else {
				break 'b22;
			}
		}
		'b32: {
			if v53 {
				if v53 {
					if v16 {
						(v172, v173) = (0u32, false);
						'l42: loop {
							'b52: {
								v175 = 2560u32.wrapping_add(24u32.wrapping_mul(v172));
								v178 = a0.wrapping_add(((v175.wrapping_add(8u32) as u64)));
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								if ((((v179 & 4u32)) != 0u32)) {
									v189 = (((a0.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v189)) as u64))) as u64)) as *const u32).read_unaligned();
									v198 = (((a0.wrapping_add(((v194.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v198 == a4)) {
										v204 = true;
										break 'b52;
									} else {
										v204 = v173;
										break 'b52;
									}
								} else {
									v204 = v173;
									break 'b52;
								}
							}
							v205 = (((v178 as u64)) as *const u32).read_unaligned();
							(((v178 as u64)) as *mut u32).write_unaligned(((v205 & ((!4u32)))));
							if v53 {
								v210 = v172.wrapping_add(1u32);
								if v53 {
									if ((v210 < a1)) {
										(v172, v173) = (v210, v204);
										continue 'l42;
									} else {
										v170 = v204;
										break 'b32;
									}
								} else {
									v170 = v204;
									break 'b32;
								}
							} else {
								v170 = v204;
								break 'b32;
							}
						}
					} else {
						v170 = false;
						break 'b32;
					}
				} else {
					v170 = false;
					break 'b32;
				}
			} else {
				v170 = v15;
				break 'b32;
			}
		}
		return v170;
	}
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ce4a89b6b874285(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i6c29ee3b49c0a604(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cf87b8dc0b2d9c8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v112: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v140: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v180: R<1>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					i93253d7ae2b0bdf4(cx, fp.wrapping_add(9728), v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							v77 = i0897d5631ca9f083(cx, fp.wrapping_add(11264), v73, a3, splat(v30 as u32), v62, splat(1u32 as u32));
							v80 = i13b7b439943db71b(cx, fp.wrapping_add(9728), v73, a1, a2, (lo::<1, 2>(v77)), a5);
							v84 = i9adbae628bffef8b(cx, fp.wrapping_add(10752), v73, 0u64, 0u32, v80);
							v85 = a0.wrapping_add(336u64);
							v87 = v84;
							v90 = lo::<1, 2>(and_r(shr64(v87, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v93 = add64(splat64(v85 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v96 = eq64(and_r(v87, splat64(1u64 as u64)), splat64(0u64 as u64));
							v97 = bic_r(v73, v96);
							{ let a = at(0u64.wrapping_add((v85 as u64)), v90, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v97, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 16]; let b = bits(&v73); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v102 = a0.wrapping_add(51536u64);
							v104 = lo::<1, 2>(shr64(v87, (56u64 as u32) % 64));
							v106 = orr_r(shl64(v87, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v109, v110, v111) = (v73, v106, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v112 = any(&v109);
									if v112 {
										v129 = eq64(and_r(v110, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v130 = and_r(v109, v129);
										v131 = any(&v130);
										if v131 {
											v135 = bsl_w(v130, shl64(v110, (1u64 as u32) % 64), v110);
											v137 = bsl_r(v130, add_r(v111, splat(1u32 as u32)), v111);
											(v109, v110, v111) = (v130, v135, v137);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v114 = add_r(v111, splat(1u32 as u32));
								v115 = mul_r(v104, splat(32u32 as u32));
								v117 = clt_r(v114, splat(32u32 as u32));
								v118 = bic_r(v73, v117);
								iee87e46bdc67ce59(cx, fp.wrapping_add(9728), v73, add64(splat64(v102 as u64), mul64(cat_w(sub_r(add_r(v115, bsl_r(v118, splat(32u32 as u32), v114)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
								if v74 {
									v140 = add_r(v62, splat(a7 as u32));
									(v61, v62) = (v73, v140);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v59 != 0u32)) {
						(v154, v155) = (v8, a6);
						'l30: loop {
							v156 = any(&v154);
							if v156 {
								v159 = clt_r(v155, splat(256u32 as u32));
								v160 = and_r(v154, v159);
								v161 = any(&v160);
								if v161 {
									'b38: {
										v164 = a0.wrapping_add(80u64);
										v166 = add64(splat64(v164 as u64), cat_w(v155, R([vdupq_n_u32(0); 1])));
										v167 = ld_u8((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v160, v155), 1);
										v170 = cle_r(v167, splat(32u32 as u32));
										v171 = and_r(v160, v170);
										v172 = any(&v171);
										if v172 {
											v175 = i8445819991f0af2a(cx, fp.wrapping_add(9728), v171, a0, v155);
											{ let i = words1(v155); stj_u8(v171, v175, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v161 {
										v180 = add_r(v155, splat(a7 as u32));
										(v154, v155) = (v160, v180);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

