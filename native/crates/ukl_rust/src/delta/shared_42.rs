//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i8584888044eaf71c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v17: u32;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v351: R<4>;
	let mut v353: R<4>;
	let mut v354: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v376: R<4>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v394: bool;
	let mut v453: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: bool;
	let mut v178: R<4>;
	let mut v179: u64;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: bool;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v473: R<4>;
	let mut v474: R<2>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v187: R<4>;
	let mut v191: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v409: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v494: R<4>;
	let mut v495: u64;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: u64;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v417: R<2>;
	let mut v524: R<4>;
	let mut v528: R<4>;
	let mut v503: R<4>;
	let mut v505: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v225: R<4>;
	let mut v229: R<4>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v429: R<4>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v553: u64;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v241: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v561: R<4>;
	let mut v565: R<4>;
	let mut v633: R<4>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v450: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v644: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v576: bool;
	let mut v647: R<4>;
	let mut v648: u64;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: bool;
	let mut v645: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v656: R<4>;
	let mut v660: R<4>;
	let mut v672: bool;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v598: R<2>;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: bool;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: bool;
	let mut v693: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v324: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v617: R<2>;
	let mut v618: bool;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v707: R<2>;
	let mut v761: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v768: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v717: R<2>;
	let mut v776: R<4>;
	let mut v777: u64;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: bool;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: bool;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v785: R<4>;
	let mut v789: R<4>;
	let mut v797: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v812: bool;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v735: R<2>;
	let mut v738: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: bool;
	let mut v941: R<2>;
	let mut v942: u32;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v744: R<2>;
	let mut v824: R<4>;
	let mut v825: R<4>;
	let mut v826: u64;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: bool;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v946: bool;
	let mut v834: R<4>;
	let mut v838: R<4>;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v957: bool;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v847: R<2>;
	let mut v848: u32;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: bool;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v852: bool;
	let mut v967: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v980: R<2>;
	let mut v873: R<2>;
	let mut v981: R<2>;
	let mut v982: R<2>;
	let mut v983: bool;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: bool;
	let mut v985: R<2>;
	let mut v987: R<2>;
	let mut v990: R<2>;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v889: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: bool;
	let mut v995: R<2>;
	let mut v997: R<2>;
	let mut v1000: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v899: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: bool;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v909: R<2>;
	let mut v1018: R<2>;
	let mut v1021: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v910: R<2>;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: bool;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1027: u32;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v920: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v927: R<2>;
	let mut v930: R<2>;
	let mut v923: R<2>;
	let mut v924: bool;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v936: u32;
	'b3: {
		v3 = k;
		v17 = 0u32;
		v33 = add64(a0, splat64(184u64 as u64));
		v34 = lda_u64(v33, v3);
		v35 = add64(a0, splat64(176u64 as u64));
		v36 = lda_u64(v35, v3);
		v40 = lda_u32_o(add64(v36, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v41 = id283bf94ed8b0df3(cx, fp.wrapping_add(38400), v3[0], v3[1], v34[0], v34[1], v34[2], v34[3], v40[0], v40[1]);
		if a5 {
			v43 = lda_u64(v35, v3);
			v47 = lda_u32_o(add64(v43, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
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
				v60 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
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
						v91 = lda_u32_o(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v67);
						v93 = ieb861b6f2c3b5e26(cx, fp.wrapping_add(38400), v67[0], v67[1], a0[0], a0[1], a0[2], a0[3], v41[0], v41[1], v77[0], v77[1], v91[0], v91[1]);
						v94 = lda_u64(v33, v67);
						v95 = add64(a0, splat64(208u64 as u64));
						v96 = if2e5b3f654d161ee(cx, fp.wrapping_add(38400), v67[0], v67[1], v94[0], v94[1], v94[2], v94[3], v95[0], v95[1], v95[2], v95[3], v41[0], v41[1]);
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
									v121 = { let c0: R<2> = splat(0u32 as u32); i501cab073b46ae17(cx, fp.wrapping_add(38400), v111[0], v111[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v96[0], v96[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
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
						v142 = lda_u32_o(add64(v135, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v118);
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
											v179 = (l64(a0)[first(&v160) & 7] as u64);
											v181 = eq64(a0, splat64(v179 as u64));
											v182 = bic_r(v160, v181);
											v183 = any(&v182);
											if v183 {
												i12cad7b607542d85(cx, fp.wrapping_add(47616), v160[0], v160[1], a0[0], a0[1], a0[2], a0[3], v142[0], v142[1]);
												v187 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v160, 80);
												break 'b48;
											} else {
												i4ef657b8f2763438(cx, fp.wrapping_add(47616), v160[0], v160[1], v179, v142[0], v142[1]);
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
								v167 = if2e5b3f654d161ee(cx, fp.wrapping_add(38400), v149[0], v149[1], v166[0], v166[1], v166[2], v166[3], v95[0], v95[1], v95[2], v95[3], v41[0], v41[1]);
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
									v209 = lda_u32_o(add64(v198, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v202, v200), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v175);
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
								v218 = (l64(a0)[first(&v149) & 7] as u64);
								v220 = eq64(a0, splat64(v218 as u64));
								v221 = bic_r(v149, v220);
								v222 = any(&v221);
								if v222 {
									ia965d7a0f2850f6a(cx, fp.wrapping_add(38400), v149[0], v149[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v93[0], v93[1]);
									v225 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								} else {
									i4f46b80edbe67763(cx, fp.wrapping_add(38400), v149[0], v149[1], v218, a1[0], a1[1], v41[0], v41[1], v93[0], v93[1]);
									v229 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25088), &v149, 376);
							ida349a12e392499b(cx, fp.wrapping_add(38400), v149[0], v149[1], a0[0], a0[1], a0[2], a0[3], v216[0], v216[1], v216[2], v216[3], a1[0], a1[1], v41[0], v41[1], v167[0], v167[1]);
							v234 = i5b400807727de9ec(cx, fp.wrapping_add(38400), v149[0], v149[1], v216[0], v216[1], v216[2], v216[3]);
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
															v272 = i489f8189dbc11729(cx, fp.wrapping_add(38400), v261[0], v261[1], a0[0], a0[1], a0[2], a0[3], v142[0], v142[1], v237[0], v237[1]);
															v274 = bsl_r(v261, ceq_r(v272, R([vdupq_n_u32(0); 2])), v259);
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
													v280 = { let c0: R<2> = splat(4294967295u32 as u32); i506d20c0dc3eea09(cx, fp.wrapping_add(49152), v269[0], v269[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v93[0], v93[1], v237[0], v237[1], c0[0], c0[1]) };
													v282 = ceq_r(v280, R([vdupq_n_u32(0); 2]));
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
																v303 = ia986f4903045e569(cx, fp.wrapping_add(38400), v298[0], v298[1], a0[0], a0[1], a0[2], a0[3], v302[0], v302[1], v302[2], v302[3], v95[0], v95[1], v95[2], v95[3], v41[0], v41[1], v167[0], v167[1], v93[0], v93[1], v237[0], v237[1], v215[0], v215[1]);
																v305 = bsl_r(v298, ceq_r(v303, R([vdupq_n_u32(0); 2])), v296);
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
															v316 = { let c0: R<2> = splat((1i64 as i32) as u32); i9d8e740170d946dc(cx, fp.wrapping_add(38400), v313[0], v313[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v237[0], v237[1], c0[0], c0[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v239[0], v239[1]) };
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
												v324 = i5b400807727de9ec(cx, fp.wrapping_add(38400), v293[0], v293[1], v216[0], v216[1], v216[2], v216[3]);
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
											v334 = i501cab073b46ae17(cx, fp.wrapping_add(38400), v329[0], v329[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v167[0], v167[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v244[0], v244[1]);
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
					v344 = ie18e90173722f3c3(cx, fp.wrapping_add(38400), v106[0], v106[1], v342[0], v342[1], v342[2], v342[3], v343[0], v343[1], v343[2], v343[3], v41[0], v41[1]);
					v346 = cne_r(v344, splat(4294967295u32 as u32));
					v347 = and_r(v106, v346);
					v348 = any(&v347);
					if v348 {
						v351 = fla((fp as u64).wrapping_add(38400), 56);
						cpy(at((fp as u64).wrapping_add(38400), iota(0), 56), l64(v343), &v347, 56);
						v353 = fla((fp as u64).wrapping_add(38408), 56);
						v354 = ld_u64(((fp as u64).wrapping_add(38408)) as *const u8, iota(0), 56);
						v359 = lda_u32_o(add64(v354, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v344)), R([vdupq_n_u32(0); 2]))), v347);
						v360 = iee0cb381d1ce18d7(cx, fp.wrapping_add(38400), v347[0], v347[1], v343[0], v343[1], v343[2], v343[3], v344[0], v344[1]);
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
							v385 = lda_u32_o(add64(v378, mul64(cat_w(add_r(v380, v344), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v366);
							v386 = i7dded5eff5cf47b4(cx, fp.wrapping_add(46592), v366[0], v366[1], a0[0], a0[1], a0[2], a0[3], v385[0], v385[1]);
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
												v409 = i0946998f55ddd083(cx, fp.wrapping_add(38400), v405[0], v405[1], a0[0], a0[1], a0[2], a0[3]);
												v411 = ne64(v409, splat64(0u64 as u64));
												v412 = and_r(v405, v411);
												v413 = any(&v412);
												if v413 {
													{ let a = l64(add64(v409, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v412); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v420 = ib46b6b583e9e48fc(cx, fp.wrapping_add(38400), v405[0], v405[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v386[0], v386[1], v386[2], v386[3], v390[0], v390[1]);
												v422 = ceq_r(v420, R([vdupq_n_u32(0); 2]));
												v423 = and_r(v405, v422);
												v424 = bic_r(v405, v423);
												v425 = bic_r(v424, v391);
												v426 = any(&v425);
												if v426 {
													v429 = lda_u64(add64(v386, splat64(600u64 as u64)), v425);
													v435 = lda_u32(add64(v386, add64(v429, cat_w(mul_r(splat(4u32 as u32), v390), R([vdupq_n_u32(0); 2])))), v425);
													v436 = i9d8e740170d946dc(cx, fp.wrapping_add(38400), v425[0], v425[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v390[0], v390[1], v435[0], v435[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v392[0], v392[1]);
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
					v465 = ceq_r(orr_r(v457, ceq_r(v461, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v466 = and_r(v373, v465);
					v467 = bsl_r(v466, splat(0u32 as u32), v371);
					v468 = orr_r(v370, v466);
					v469 = bic_r(v373, v468);
					v470 = any(&v469);
					if v470 {
						'b54: {
							v473 = lda_u64(v33, v469);
							v474 = mul_r(splat(8u32 as u32), v41);
							v480 = lda_u32_o(add64(v473, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v474, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v469);
							v481 = lda_u64(v33, v469);
							v487 = lda_u32_o(add64(v481, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v474, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v469);
							v488 = ceq_r(v480, splat(4294967295u32 as u32));
							v489 = v488;
							v490 = bic_r(v469, v489);
							v491 = any(&v490);
							if v491 {
								'b58: {
									v494 = fla((fp as u64).wrapping_add(44288), 80);
									v495 = (l64(a0)[first(&v490) & 7] as u64);
									v497 = eq64(a0, splat64(v495 as u64));
									v498 = bic_r(v490, v497);
									v499 = any(&v498);
									if v499 {
										i12cad7b607542d85(cx, fp.wrapping_add(47616), v490[0], v490[1], a0[0], a0[1], a0[2], a0[3], v480[0], v480[1]);
										v524 = fla((fp as u64).wrapping_add(56320), 80);
										cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v490, 80);
										break 'b58;
									} else {
										i4ef657b8f2763438(cx, fp.wrapping_add(47616), v490[0], v490[1], v495, v480[0], v480[1]);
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
							v513 = i820fc498e1beb883(cx, fp.wrapping_add(38400), v469[0], v469[1], a0[0], a0[1], a0[2], a0[3]);
							v514 = v512;
							v515 = ibd6de69e69861f10(cx, fp.wrapping_add(38400), v469[0], v469[1], v343[0], v343[1], v343[2], v343[3], v514[0], v514[1], v513[0], v513[1]);
							v516 = sub_r(R([vdupq_n_u32(0); 2]), v514);
							v517 = ibd6de69e69861f10(cx, fp.wrapping_add(38400), v469[0], v469[1], v343[0], v343[1], v343[2], v343[3], v516[0], v516[1], v513[0], v513[1]);
							v519 = ceq_r(v487, splat(4294967295u32 as u32));
							v520 = and_r(v469, v519);
							v521 = any(&v520);
							if v521 {
								v537 = orr_r(v488, ceq_r(v517, R([vdupq_n_u32(0); 2])));
								v538 = and_r(v520, v537);
								v539 = bsl_r(v538, splat(0u32 as u32), v467);
								v540 = orr_r(v468, v538);
								v541 = bic_r(v520, v540);
								v542 = any(&v541);
								if v542 {
									'b79: {
										v551 = fla((fp as u64).wrapping_add(13312), 376);
										v552 = fla((fp as u64).wrapping_add(25344), 376);
										v553 = (l64(a0)[first(&v541) & 7] as u64);
										v555 = eq64(a0, splat64(v553 as u64));
										v556 = bic_r(v541, v555);
										v557 = any(&v556);
										if v557 {
											i16b847ef2c7bed2c(cx, fp.wrapping_add(38400), v541[0], v541[1], a0[0], a0[1], a0[2], a0[3], v480[0], v480[1]);
											v561 = fla((fp as u64).wrapping_add(56320), 376);
											cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(56320), &v541, 376);
											break 'b79;
										} else {
											i907f945bd575aafa(cx, fp.wrapping_add(38400), v541[0], v541[1], v553, v480[0], v480[1]);
											v565 = fla((fp as u64).wrapping_add(56320), 376);
											cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(56320), &v541, 376);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25344), &v541, 376);
									v569 = i5b400807727de9ec(cx, fp.wrapping_add(38400), v541[0], v541[1], v551[0], v551[1], v551[2], v551[3]);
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
														v591 = i506d20c0dc3eea09(cx, fp.wrapping_add(38400), v587[0], v587[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v480[0], v480[1], v572[0], v572[1], v51[0], v51[1]);
														v592 = ceq_r(v591, R([vdupq_n_u32(0); 2]));
														v593 = v592;
														v594 = bic_r(v587, v593);
														v595 = any(&v594);
														if v595 {
															v598 = i8c790efdd31736b8(cx, fp.wrapping_add(38400), v594[0], v594[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v572[0], v572[1], (-1i64 as i32));
															v600 = bsl_r(v594, ceq_r(v598, R([vdupq_n_u32(0); 2])), v592);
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
																v610 = iccc152291f126603(cx, fp.wrapping_add(38400), v607[0], v607[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, v572[0], v572[1], v516[0], v516[1], v480[0], v480[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v574[0], v574[1]);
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
														v630 = i5b400807727de9ec(cx, fp.wrapping_add(38400), v617[0], v617[1], v551[0], v551[1], v551[2], v551[3]);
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
								v633 = i0946998f55ddd083(cx, fp.wrapping_add(38400), v548[0], v548[1], a0[0], a0[1], a0[2], a0[3]);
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
											v648 = (l64(a0)[first(&v640) & 7] as u64);
											v650 = eq64(a0, splat64(v648 as u64));
											v651 = bic_r(v640, v650);
											v652 = any(&v651);
											if v652 {
												i12cad7b607542d85(cx, fp.wrapping_add(47616), v640[0], v640[1], a0[0], a0[1], a0[2], a0[3], v487[0], v487[1]);
												v656 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v640, 80);
												break 'b106;
											} else {
												i4ef657b8f2763438(cx, fp.wrapping_add(47616), v640[0], v640[1], v648, v487[0], v487[1]);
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
													{ let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v688); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v696 = i489f8189dbc11729(cx, fp.wrapping_add(38400), v682[0], v682[1], a0[0], a0[1], a0[2], a0[3], v487[0], v487[1], v668[0], v668[1]);
												v697 = ceq_r(v696, R([vdupq_n_u32(0); 2]));
												v698 = v697;
												v699 = bic_r(v682, v698);
												v700 = any(&v699);
												if v700 {
													v702 = i506d20c0dc3eea09(cx, fp.wrapping_add(38400), v699[0], v699[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v487[0], v487[1], v668[0], v668[1], v51[0], v51[1]);
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 2])), v697);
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
													v712 = i8c790efdd31736b8(cx, fp.wrapping_add(38400), v709[0], v709[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v668[0], v668[1], (1i64 as i32));
													v714 = bsl_r(v709, ceq_r(v712, R([vdupq_n_u32(0); 2])), v707);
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
														v724 = iccc152291f126603(cx, fp.wrapping_add(38400), v721[0], v721[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, v668[0], v668[1], v514[0], v514[1], v487[0], v487[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v670[0], v670[1]);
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
									v749 = orr_r(v488, ceq_r(v517, R([vdupq_n_u32(0); 2])));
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
															v777 = (l64(a0)[first(&v772) & 7] as u64);
															v779 = eq64(a0, splat64(v777 as u64));
															v780 = bic_r(v772, v779);
															v781 = any(&v780);
															if v781 {
																i12cad7b607542d85(cx, fp.wrapping_add(38400), v772[0], v772[1], a0[0], a0[1], a0[2], a0[3], v760[0], v760[1]);
																v785 = fla((fp as u64).wrapping_add(47104), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47104), &v772, 80);
																break 'b164;
															} else {
																i4ef657b8f2763438(cx, fp.wrapping_add(38400), v772[0], v772[1], v777, v760[0], v760[1]);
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
																		v826 = (l64(a0)[first(&v820) & 7] as u64);
																		v828 = eq64(a0, splat64(v826 as u64));
																		v829 = bic_r(v820, v828);
																		v830 = any(&v829);
																		if v830 {
																			i12cad7b607542d85(cx, fp.wrapping_add(38400), v820[0], v820[1], a0[0], a0[1], a0[2], a0[3], v807[0], v807[1]);
																			v834 = fla((fp as u64).wrapping_add(47104), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47104), &v820, 80);
																			break 'b185;
																		} else {
																			i4ef657b8f2763438(cx, fp.wrapping_add(38400), v820[0], v820[1], v826, v807[0], v807[1]);
																			v838 = fla((fp as u64).wrapping_add(47104), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47104), &v820, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v820, 80);
																	v843 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v844 = bsl_r(v820, v843, v808);
																	v845 = ibdef143e38c1715e(cx, fp.wrapping_add(38400), v820[0], v820[1], v824[0], v824[1], v824[2], v824[3]);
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
																							{ let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v868); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v876 = { let c0: R<2> = splat(v848 as u32); i60d128c0c4d46a20(cx, fp.wrapping_add(38400), v862[0], v862[1], a0[0], a0[1], a0[2], a0[3], v824[0], v824[1], v824[2], v824[3], c0[0], c0[1]) };
																						v877 = ceq_r(v876, splat(4294967295u32 as u32));
																						v879 = orr_r(v877, cge_r(v876, v502));
																						v880 = v879;
																						v881 = bic_r(v862, v880);
																						v882 = any(&v881);
																						if v882 {
																							v884 = i489f8189dbc11729(cx, fp.wrapping_add(38400), v881[0], v881[1], a0[0], a0[1], a0[2], a0[3], v844[0], v844[1], v876[0], v876[1]);
																							v886 = bsl_r(v881, ceq_r(v884, R([vdupq_n_u32(0); 2])), v879);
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
																							v894 = i506d20c0dc3eea09(cx, fp.wrapping_add(38400), v891[0], v891[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v480[0], v480[1], v876[0], v876[1], v51[0], v51[1]);
																							v896 = bsl_r(v891, ceq_r(v894, R([vdupq_n_u32(0); 2])), v889);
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
																							v904 = i8c790efdd31736b8(cx, fp.wrapping_add(38400), v901[0], v901[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v876[0], v876[1], (-1i64 as i32));
																							v906 = bsl_r(v901, ceq_r(v904, R([vdupq_n_u32(0); 2])), v899);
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
																								v916 = iccc152291f126603(cx, fp.wrapping_add(38400), v913[0], v913[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, v876[0], v876[1], v516[0], v516[1], v480[0], v480[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v850[0], v850[1]);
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
																		{ let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v962); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v970 = { let c0: R<2> = splat(v942 as u32); i489f8189dbc11729(cx, fp.wrapping_add(38400), v956[0], v956[1], a0[0], a0[1], a0[2], a0[3], v480[0], v480[1], c0[0], c0[1]) };
																	v971 = ceq_r(v970, R([vdupq_n_u32(0); 2]));
																	v972 = v971;
																	v973 = bic_r(v956, v972);
																	v974 = any(&v973);
																	if v974 {
																		v976 = { let c0: R<2> = splat(v942 as u32); i489f8189dbc11729(cx, fp.wrapping_add(38400), v973[0], v973[1], a0[0], a0[1], a0[2], a0[3], v487[0], v487[1], c0[0], c0[1]) };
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
																		v985 = { let c0: R<2> = splat(v942 as u32); i506d20c0dc3eea09(cx, fp.wrapping_add(38400), v982[0], v982[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v480[0], v480[1], c0[0], c0[1], v51[0], v51[1]) };
																		v987 = bsl_r(v982, ceq_r(v985, R([vdupq_n_u32(0); 2])), v980);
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
																		v995 = { let c0: R<2> = splat(v942 as u32); i8c790efdd31736b8(cx, fp.wrapping_add(38400), v992[0], v992[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], c0[0], c0[1], (-1i64 as i32)) };
																		v997 = bsl_r(v992, ceq_r(v995, R([vdupq_n_u32(0); 2])), v990);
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
																			v1007 = { let c0: R<2> = splat(v942 as u32); iccc152291f126603(cx, fp.wrapping_add(38400), v1004[0], v1004[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, c0[0], c0[1], v516[0], v516[1], v480[0], v480[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v944[0], v944[1]) };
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

/// `sk_end_few`, called.
pub(super) unsafe extern "C" fn i85864cad5636d661(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v8: R<2>;
	let mut v29: R<4>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: i64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<2>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<2>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<2, 4>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words2(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
									} else {
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i44a4bba6207acdb5(cx, fp.wrapping_add(2560), v65[0], v65[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					i87aa60ef1b81029b(cx, fp.wrapping_add(2560), v176[0], v176[1], a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								if8f66ef7334bead1(cx, fp.wrapping_add(2560), v176[0], v176[1], a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = i97a40d995376545e(cx, fp.wrapping_add(2560), v176[0], v176[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i3688bb905b0d290d(cx, fp.wrapping_add(2560), v177[0], v177[1], a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i20357df6b3448f14(cx, fp.wrapping_add(2560), v177[0], v177[1], a0, a1[0], a1[1], a1[2], a1[3], a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = i5f81e13174595c68(cx, fp.wrapping_add(3584), v177[0], v177[1], v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f17_size`, called.
pub(super) unsafe extern "C" fn i8599eb3062ef839b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i87d1d70fc91f41ac(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v26 = lo::<2, 4>(shr64(v24, (32u64 as u32) % 64));
			v28 = { let c0: R<2> = (lo::<2, 4>(v24)); i0f343ca460e8a3fe(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v26[0], v26[1], c0[0], c0[1], 0u32, 1u32, a3[0], a3[1]) };
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = icdb0cc4ffde56a23(cx, fp.wrapping_add(0), v1[0], v1[1], v8, v12, v17, a3[0], a3[1]);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `span_set`, called.
pub(super) unsafe extern "C" fn i85c58283cec5dc46(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, a1, 1, v0, v29);
	v31 = add_r(a1, splat(4u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v31, 1, v0, a3);
	return ;
}

