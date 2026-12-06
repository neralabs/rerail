//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i78098146271bd0ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: bool) -> R<2> {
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
				v66 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v55, v66);
				v68 = any(&v67);
				if v68 {
					'b14: {
						v73 = lda_u64(v35, v67);
						v75 = lda_u32_o(add64(v73, v60), v67);
						v77 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v75.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v78 = add64(a0, splat64(192u64 as u64));
						v79 = lda_u64(v78, v67);
						v80 = lda_u64(v78, v67);
						v81 = add64(a0, splat64(200u64 as u64));
						v82 = lda_u32(v81, v67);
						v84 = lda_u32_o(add64(v80, splat64(324u64 as u64)), v67);
						v91 = lda_u32_o(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v67);
						v93 = i9032bb3b9fc6fb28(cx, fp.wrapping_add(38400), v67[0], v67[1], a0[0], a0[1], a0[2], a0[3], v41[0], v41[1], v77[0], v77[1], v91[0], v91[1]);
						v94 = lda_u64(v33, v67);
						v95 = add64(a0, splat64(208u64 as u64));
						v96 = i1676ee59f066ab98(cx, fp.wrapping_add(38400), v67[0], v67[1], v94[0], v94[1], v94[2], v94[3], v95[0], v95[1], v95[2], v95[3], v41[0], v41[1]);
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
									v121 = { let c0: R<2> = splat(0u32 as u32); i389189090fc0dcc7(cx, fp.wrapping_add(38400), v111[0], v111[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v96[0], v96[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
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
						v134 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v131.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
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
												iad622de0e857b3e1(cx, fp.wrapping_add(47616), v160[0], v160[1], a0[0], a0[1], a0[2], a0[3], v142[0], v142[1]);
												v187 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v160, 80);
												break 'b48;
											} else {
												icca6e903cb52d6e0(cx, fp.wrapping_add(47616), v160[0], v160[1], v179, v142[0], v142[1]);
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
								v167 = i1676ee59f066ab98(cx, fp.wrapping_add(38400), v149[0], v149[1], v166[0], v166[1], v166[2], v166[3], v95[0], v95[1], v95[2], v95[3], v41[0], v41[1]);
								v168 = lda_u64(v35, v149);
								v170 = lda_u32_o(add64(v168, v60), v149);
								v173 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v170.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v174 = v173;
								v175 = and_r(v149, v174);
								v176 = any(&v175);
								if v176 {
									v198 = lda_u64(v78, v175);
									v199 = lda_u64(v78, v175);
									v200 = lda_u32(v81, v175);
									v202 = lda_u32_o(add64(v199, splat64(324u64 as u64)), v175);
									v209 = lda_u32_o(add64(v198, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v202, v200), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v175);
									v212 = bsl_r(v175, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v173);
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
									iec2c060ab2e7b7e3(cx, fp.wrapping_add(38400), v149[0], v149[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v93[0], v93[1]);
									v225 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								} else {
									i6dac4c416ee782f4(cx, fp.wrapping_add(38400), v149[0], v149[1], v218, a1[0], a1[1], v41[0], v41[1], v93[0], v93[1]);
									v229 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25088), &v149, 376);
							id34ed5d80f09b042(cx, fp.wrapping_add(38400), v149[0], v149[1], a0[0], a0[1], a0[2], a0[3], v216[0], v216[1], v216[2], v216[3], a1[0], a1[1], v41[0], v41[1], v167[0], v167[1]);
							v234 = i710c7231335bdb43(cx, fp.wrapping_add(38400), v149[0], v149[1], v216[0], v216[1], v216[2], v216[3]);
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
															v272 = i6a5fe0ea1eb00156(cx, fp.wrapping_add(38400), v261[0], v261[1], a0[0], a0[1], a0[2], a0[3], v142[0], v142[1], v237[0], v237[1]);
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
													v280 = { let c0: R<2> = splat(4294967295u32 as u32); i53ca783841221617(cx, fp.wrapping_add(49152), v269[0], v269[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v93[0], v93[1], v237[0], v237[1], c0[0], c0[1]) };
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
																v303 = i7719877fbbbb1b71(cx, fp.wrapping_add(38400), v298[0], v298[1], a0[0], a0[1], a0[2], a0[3], v302[0], v302[1], v302[2], v302[3], v95[0], v95[1], v95[2], v95[3], v41[0], v41[1], v167[0], v167[1], v93[0], v93[1], v237[0], v237[1], v215[0], v215[1]);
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
												v324 = i710c7231335bdb43(cx, fp.wrapping_add(38400), v293[0], v293[1], v216[0], v216[1], v216[2], v216[3]);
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
											v334 = i389189090fc0dcc7(cx, fp.wrapping_add(38400), v329[0], v329[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v167[0], v167[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v244[0], v244[1]);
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
					v344 = iffb9066a4485eb9e(cx, fp.wrapping_add(38400), v106[0], v106[1], v342[0], v342[1], v342[2], v342[3], v343[0], v343[1], v343[2], v343[3], v41[0], v41[1]);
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
							v386 = iac68457e1027d9d1(cx, fp.wrapping_add(46592), v366[0], v366[1], a0[0], a0[1], a0[2], a0[3], v385[0], v385[1]);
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
													{ let mut b = bits(&v412); if b != 0 { let a = l64(add64(v409, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v420 = i804f76506e182d70(cx, fp.wrapping_add(38400), v405[0], v405[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v386[0], v386[1], v386[2], v386[3], v390[0], v390[1]);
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
										iad622de0e857b3e1(cx, fp.wrapping_add(47616), v490[0], v490[1], a0[0], a0[1], a0[2], a0[3], v480[0], v480[1]);
										v524 = fla((fp as u64).wrapping_add(56320), 80);
										cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v490, 80);
										break 'b58;
									} else {
										icca6e903cb52d6e0(cx, fp.wrapping_add(47616), v490[0], v490[1], v495, v480[0], v480[1]);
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
							v509 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v505.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v510 = bic_r(v469, v509);
							v512 = bsl_r(v510, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v513 = icbe79fd8326126e6(cx, fp.wrapping_add(38400), v469[0], v469[1], a0[0], a0[1], a0[2], a0[3]);
							v514 = v512;
							v515 = i4c945a70f3961464(cx, fp.wrapping_add(38400), v469[0], v469[1], v343[0], v343[1], v343[2], v343[3], v514[0], v514[1], v513[0], v513[1]);
							v516 = sub_r(R([vdupq_n_u32(0); 2]), v514);
							v517 = i4c945a70f3961464(cx, fp.wrapping_add(38400), v469[0], v469[1], v343[0], v343[1], v343[2], v343[3], v516[0], v516[1], v513[0], v513[1]);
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
									v569 = i710c7231335bdb43(cx, fp.wrapping_add(38400), v541[0], v541[1], v551[0], v551[1], v551[2], v551[3]);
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
														v591 = i53ca783841221617(cx, fp.wrapping_add(38400), v587[0], v587[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v480[0], v480[1], v572[0], v572[1], v51[0], v51[1]);
														v592 = ceq_r(v591, R([vdupq_n_u32(0); 2]));
														v593 = v592;
														v594 = bic_r(v587, v593);
														v595 = any(&v594);
														if v595 {
															v598 = if9a0e7dbd71537ee(cx, fp.wrapping_add(38400), v594[0], v594[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v572[0], v572[1], (-1i64 as i32));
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
																v610 = icb84a4dc3ee40e41(cx, fp.wrapping_add(38400), v607[0], v607[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, v572[0], v572[1], v516[0], v516[1], v480[0], v480[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v574[0], v574[1]);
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
														v630 = i710c7231335bdb43(cx, fp.wrapping_add(38400), v617[0], v617[1], v551[0], v551[1], v551[2], v551[3]);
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
												iad622de0e857b3e1(cx, fp.wrapping_add(47616), v640[0], v640[1], a0[0], a0[1], a0[2], a0[3], v487[0], v487[1]);
												v656 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v640, 80);
												break 'b106;
											} else {
												icca6e903cb52d6e0(cx, fp.wrapping_add(47616), v640[0], v640[1], v648, v487[0], v487[1]);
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
													{ let mut b = bits(&v688); if b != 0 { let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v696 = i6a5fe0ea1eb00156(cx, fp.wrapping_add(38400), v682[0], v682[1], a0[0], a0[1], a0[2], a0[3], v487[0], v487[1], v668[0], v668[1]);
												v697 = ceq_r(v696, R([vdupq_n_u32(0); 2]));
												v698 = v697;
												v699 = bic_r(v682, v698);
												v700 = any(&v699);
												if v700 {
													v702 = i53ca783841221617(cx, fp.wrapping_add(38400), v699[0], v699[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v487[0], v487[1], v668[0], v668[1], v51[0], v51[1]);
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
													v712 = if9a0e7dbd71537ee(cx, fp.wrapping_add(38400), v709[0], v709[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v668[0], v668[1], (1i64 as i32));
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
														v724 = icb84a4dc3ee40e41(cx, fp.wrapping_add(38400), v721[0], v721[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, v668[0], v668[1], v514[0], v514[1], v487[0], v487[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v670[0], v670[1]);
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
																iad622de0e857b3e1(cx, fp.wrapping_add(38400), v772[0], v772[1], a0[0], a0[1], a0[2], a0[3], v760[0], v760[1]);
																v785 = fla((fp as u64).wrapping_add(47104), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47104), &v772, 80);
																break 'b164;
															} else {
																icca6e903cb52d6e0(cx, fp.wrapping_add(38400), v772[0], v772[1], v777, v760[0], v760[1]);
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
																			iad622de0e857b3e1(cx, fp.wrapping_add(38400), v820[0], v820[1], a0[0], a0[1], a0[2], a0[3], v807[0], v807[1]);
																			v834 = fla((fp as u64).wrapping_add(47104), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47104), &v820, 80);
																			break 'b185;
																		} else {
																			icca6e903cb52d6e0(cx, fp.wrapping_add(38400), v820[0], v820[1], v826, v807[0], v807[1]);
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
																							{ let mut b = bits(&v868); if b != 0 { let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v876 = { let c0: R<2> = splat(v848 as u32); ief8978450f95b94c(cx, fp.wrapping_add(38400), v862[0], v862[1], a0[0], a0[1], a0[2], a0[3], v824[0], v824[1], v824[2], v824[3], c0[0], c0[1]) };
																						v877 = ceq_r(v876, splat(4294967295u32 as u32));
																						v879 = orr_r(v877, cge_r(v876, v502));
																						v880 = v879;
																						v881 = bic_r(v862, v880);
																						v882 = any(&v881);
																						if v882 {
																							v884 = i6a5fe0ea1eb00156(cx, fp.wrapping_add(38400), v881[0], v881[1], a0[0], a0[1], a0[2], a0[3], v844[0], v844[1], v876[0], v876[1]);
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
																							v894 = i53ca783841221617(cx, fp.wrapping_add(38400), v891[0], v891[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v480[0], v480[1], v876[0], v876[1], v51[0], v51[1]);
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
																							v904 = if9a0e7dbd71537ee(cx, fp.wrapping_add(38400), v901[0], v901[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v876[0], v876[1], (-1i64 as i32));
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
																								v916 = icb84a4dc3ee40e41(cx, fp.wrapping_add(38400), v913[0], v913[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, v876[0], v876[1], v516[0], v516[1], v480[0], v480[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v850[0], v850[1]);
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
																		{ let mut b = bits(&v962); if b != 0 { let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v970 = { let c0: R<2> = splat(v942 as u32); i6a5fe0ea1eb00156(cx, fp.wrapping_add(38400), v956[0], v956[1], a0[0], a0[1], a0[2], a0[3], v480[0], v480[1], c0[0], c0[1]) };
																	v971 = ceq_r(v970, R([vdupq_n_u32(0); 2]));
																	v972 = v971;
																	v973 = bic_r(v956, v972);
																	v974 = any(&v973);
																	if v974 {
																		v976 = { let c0: R<2> = splat(v942 as u32); i6a5fe0ea1eb00156(cx, fp.wrapping_add(38400), v973[0], v973[1], a0[0], a0[1], a0[2], a0[3], v487[0], v487[1], c0[0], c0[1]) };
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
																		v985 = { let c0: R<2> = splat(v942 as u32); i53ca783841221617(cx, fp.wrapping_add(38400), v982[0], v982[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], v480[0], v480[1], c0[0], c0[1], v51[0], v51[1]) };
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
																		v995 = { let c0: R<2> = splat(v942 as u32); if9a0e7dbd71537ee(cx, fp.wrapping_add(38400), v992[0], v992[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], c0[0], c0[1], (-1i64 as i32)) };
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
																			v1007 = { let c0: R<2> = splat(v942 as u32); icb84a4dc3ee40e41(cx, fp.wrapping_add(38400), v1004[0], v1004[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41[0], v41[1], a5, c0[0], c0[1], v516[0], v516[1], v480[0], v480[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v944[0], v944[1]) };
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

/// `po_admitted`, called.
pub(super) unsafe extern "C" fn i783818ad532837c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v5: R<2>;
	let mut v17: i32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: R<4>;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v144: bool;
	let mut v163: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	'b5: {
		v5 = k;
		v17 = 0i32;
		v18 = i616d44548c532020(cx, fp.wrapping_add(38400), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
		v19 = v18;
		v20 = and_r(v5, v19);
		v21 = bic_r(v5, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = add64(a0, splat64(208u64 as u64));
				v25 = lda_u32(v24, v21);
				v26 = ceq_r(v25, splat(4294967295u32 as u32));
				v27 = v26;
				v28 = bic_r(v21, v27);
				v29 = any(&v28);
				if v29 {
					v34 = i6ec12900bec7a7ad(cx, fp.wrapping_add(38400), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
					v36 = bsl_r(v28, ceq_r(v34, R([vdupq_n_u32(0); 2])), v26);
					v39 = v36;
					break 'b6;
				} else {
					v39 = v26;
					break 'b6;
				}
			}
			v40 = v39;
			v41 = and_r(v21, v40);
			v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v43 = orr_r(v20, v41);
			v44 = bic_r(v21, v43);
			v45 = any(&v44);
			if v45 {
				'b11: {
					v47 = i674350c38fb1e204(cx, fp.wrapping_add(38400), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
					v48 = lda_u64(a1, v44);
					v50 = lda_u32_o(add64(v48, splat64(408u64 as u64)), v44);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 2]));
					v52 = lda_u64(a1, v44);
					v54 = lda_u32_o(add64(v52, splat64(412u64 as u64)), v44);
					v55 = cat_w(v54, R([vdupq_n_u32(0); 2]));
					v56 = fla((fp as u64).wrapping_add(12288), 376);
					v57 = lda_u32(v24, v44);
					v59 = lda_u64(add64(a1, splat64(24u64 as u64)), v44);
					v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v44);
					v62 = fla((fp as u64).wrapping_add(45312), 376);
					v63 = fla((fp as u64).wrapping_add(57344), 376);
					v64 = (l64(a0)[first(&v44) & 7] as u64);
					v66 = eq64(a0, splat64(v64 as u64));
					v67 = bic_r(v44, v66);
					v68 = any(&v67);
					if v68 {
						i16b847ef2c7bed2c(cx, fp.wrapping_add(81920), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], v57[0], v57[1]);
						v72 = fla((fp as u64).wrapping_add(99840), 376);
						cpyb((fp as u64).wrapping_add(57344), (fp as u64).wrapping_add(99840), &v44, 376);
						break 'b11;
					} else {
						i907f945bd575aafa(cx, fp.wrapping_add(81920), v44[0], v44[1], v64, v57[0], v57[1]);
						v76 = fla((fp as u64).wrapping_add(99840), 376);
						cpyb((fp as u64).wrapping_add(57344), (fp as u64).wrapping_add(99840), &v44, 376);
						break 'b11;
					}
				}
				cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(57344), &v44, 376);
				v80 = fla((fp as u64).wrapping_add(45616), 376);
				stj_u32(v44, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(45616)).wrapping_add(j as u64 * 376)) as *mut u8);
				v82 = fla((fp as u64).wrapping_add(45592), 376);
				stj_u64(v44, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(45592)).wrapping_add(j as u64 * 376)) as *mut u8);
				v84 = fla((fp as u64).wrapping_add(45576), 376);
				stj_u64(v44, v59, |j| (((fp as u64).wrapping_add(45576)).wrapping_add(j as u64 * 376)) as *mut u8);
				v86 = fla((fp as u64).wrapping_add(45584), 376);
				stj_u64(v44, v61, |j| (((fp as u64).wrapping_add(45584)).wrapping_add(j as u64 * 376)) as *mut u8);
				v88 = fla((fp as u64).wrapping_add(69632), 4);
				v90 = fla((fp as u64).wrapping_add(24320), 4);
				cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(45312), &v44, 376);
				v93 = i710c7231335bdb43(cx, fp.wrapping_add(38400), v44[0], v44[1], v56[0], v56[1], v56[2], v56[3]);
				(v95, v96, v97, v98) = (v44, v93, v43, v42);
				'l12: loop {
					'b17: {
						v99 = any(&v95);
						if v99 {
							v107 = cne_r(v96, splat(4294967295u32 as u32));
							v108 = and_r(v95, v107);
							v109 = any(&v108);
							if v109 {
								'b22: {
									v112 = lda_u32(v24, v108);
									v113 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(38400), v108[0], v108[1], a0[0], a0[1], a0[2], a0[3], v112[0], v112[1], v96[0], v96[1], c0[0], c0[1]) };
									v115 = ne64(v113, v47);
									v116 = and_r(v108, v115);
									v117 = bic_r(v108, v116);
									v118 = bic_r(v117, v97);
									v119 = any(&v118);
									if v119 {
										'b23: {
											v122 = lda_u32(v24, v118);
											v123 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(38400), v118[0], v118[1], a0[0], a0[1], a0[2], a0[3], v122[0], v122[1], v96[0], v96[1], c0[0], c0[1]) };
											v124 = lda_u32(v24, v118);
											v125 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(38400), v118[0], v118[1], a0[0], a0[1], a0[2], a0[3], v124[0], v124[1], v96[0], v96[1], c0[0], c0[1]) };
											v126 = eq64(v123, v51);
											v127 = eq64(v123, v55);
											v128 = v127;
											v129 = and_r(v118, v128);
											v130 = bic_r(v118, v128);
											v131 = any(&v129);
											if v131 {
												v139 = ica56f7eee8ed06d3(cx, fp.wrapping_add(38400), v129[0], v129[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v125[0], v125[1], v125[2], v125[3], a3[0], a3[1], a3[2], a3[3]);
												v140 = and_r(v139, splat(1));
												v143 = v140;
												break 'b23;
											} else {
												v143 = splat(v17 as u32);
												break 'b23;
											}
										}
										'b28: {
											v144 = any(&v130);
											if v144 {
												v146 = i64e729629f747012(cx, fp.wrapping_add(38400), v130[0], v130[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], true, v126[0], v126[1], v125[0], v125[1], v125[2], v125[3]);
												v148 = bsl_r(v130, and_r(v146, splat(1)), v143);
												v151 = v148;
												break 'b28;
											} else {
												v151 = v143;
												break 'b28;
											}
										}
										v152 = cne_r(v151, R([vdupq_n_u32(0); 2]));
										v153 = i64e729629f747012(cx, fp.wrapping_add(38400), v118[0], v118[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3], false, v126[0], v126[1], v125[0], v125[1], v125[2], v125[3]);
										v155 = orr_r(v153, and_r(v127, v152));
										v158 = and_r(ceq_r(v152, R([vdupq_n_u32(0); 2])), v155);
										v159 = and_r(v118, v158);
										v160 = bsl_r(v159, splat(if false { u32::MAX } else { 0 }), v98);
										v161 = orr_r(v97, v159);
										(v134, v135) = (v161, v160);
										break 'b22;
									} else {
										(v134, v135) = (v97, v98);
										break 'b22;
									}
								}
								v136 = bic_r(v108, v134);
								v137 = any(&v136);
								if v137 {
									v163 = i710c7231335bdb43(cx, fp.wrapping_add(38400), v136[0], v136[1], v56[0], v56[1], v56[2], v56[3]);
									(v95, v96, v97, v98) = (v136, v163, v134, v135);
									continue 'l12;
								} else {
									(v101, v102) = (v134, v135);
									break 'b17;
								}
							} else {
								(v101, v102) = (v97, v98);
								break 'b17;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b17;
						}
					}
					v103 = bic_r(v44, v101);
					v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v102);
					v32 = v104;
					break 'b5;
				}
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v32;
}

/// `text_ok`, called.
pub(super) unsafe extern "C" fn i7842ec361564a541(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v9 = false;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla((fp as u64).wrapping_add(768), 4);
			v18 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
			{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<2> = v18; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
			(v25, v26, v27, v28) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v34 = fla((fp as u64).wrapping_add(1024), 4);
						v35 = idc13da1b59e409ec(cx, fp.wrapping_add(2048), v25[0], v25[1], a0[0], a0[1], a0[2], a0[3], v16[0], v16[1], v16[2], v16[3], v34[0], v34[1], v34[2], v34[3]);
						v36 = bsl_r(v25, v35, v26);
						v38 = cne_r(v35, splat(0u32 as u32));
						v39 = and_r(v25, v38);
						v40 = any(&v39);
						if v40 {
							v44 = ceq_r(v36, splat(4294967295u32 as u32));
							v45 = and_r(v39, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v27);
							v47 = orr_r(v28, v45);
							v48 = bic_r(v39, v47);
							(v25, v26, v27, v28) = (v48, v36, v46, v47);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v31 = bic_r(v2, v28);
				v32 = bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v27);
				v23 = v32;
				break 'b4;
			}
		} else {
			v21 = icb1e9542ea269c06(cx, fp.wrapping_add(0), v2[0], v2[1], v10);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `ch_reaches`, called.
pub(super) unsafe extern "C" fn i785cf321153153ae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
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
												v105 = i35df326d83500e54(cx, fp.wrapping_add(3072), v2[0], v2[1], a0, a2, v92, v90);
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

/// `clif_tape_parent`, called.
pub(super) unsafe extern "C" fn i78778ea15d7f7b80(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: u32;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = i19bc5b56cec63fec(cx, fp.wrapping_add(1536), v3[0], v3[1], a0, a1, a2, a3);
			v26 = v19;
			break 'b3;
		} else {
			'b7: {
				v21 = ieb0e8c11fdc318a0(cx, fp.wrapping_add(3584), v3[0], v3[1], a0, a1, a2, a3);
				v22 = 1u64.wrapping_shl(32u64 as u32);
				if ((((v21 & v22)) != 0u64)) {
					v28 = v21;
					'l6: loop {
						v30 = ieb0e8c11fdc318a0(cx, fp.wrapping_add(3584), v3[0], v3[1], a0, a1, a2, ((v28 as u32)));
						v31 = any(&v3);
						if v31 {
							if ((((v30 & v22)) != 0u64)) {
								v28 = v30;
								continue 'l6;
							} else {
								v33 = v30;
								break 'b7;
							}
						} else {
							v33 = v30;
							break 'b7;
						}
					}
				} else {
					v33 = v21;
					break 'b7;
				}
			}
			v34 = (v33 as u32);
			v26 = v34;
			break 'b3;
		}
	}
	return v26;
}

/// `wave_retract_header_inner`, called.
pub(super) unsafe extern "C" fn i789f3c0b0323a44e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v138: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v170: u32;
	let mut v196: u32;
	let mut v191: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v218: u64;
	let mut v231: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v235: u32;
	let mut v237: u32;
	let mut v241: u32;
	let mut v223: u32;
	let mut v249: u32;
	let mut v244: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u64;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v276: u32;
	let mut v302: u32;
	let mut v297: u32;
	let mut v304: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v315: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v347: u32;
	let mut v329: u32;
	let mut v355: u32;
	let mut v350: u32;
	let mut v357: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u64;
	let mut v390: u64;
	let mut v391: u32;
	let mut v392: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v400: u32;
	let mut v382: u32;
	let mut v408: u32;
	let mut v403: u32;
	let mut v410: u32;
	let mut v411: u64;
	let mut v412: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v417: u64;
	let mut v421: u32;
	let mut v424: u64;
	let mut v425: u32;
	let mut v426: u64;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v445: u64;
	let mut v447: u32;
	let mut v449: u32;
	let mut v453: u32;
	let mut v435: u32;
	let mut v461: u32;
	let mut v456: u32;
	let mut v463: u32;
	let mut v464: u64;
	let mut v465: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v474: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v483: u64;
	let mut v496: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v500: u32;
	let mut v502: u32;
	let mut v506: u32;
	let mut v488: u32;
	let mut v509: u32;
	let mut v511: u32;
	let mut v512: u64;
	let mut v513: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v522: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v528: u32;
	let mut v529: u64;
	let mut v531: u64;
	let mut v536: u32;
	v10 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(20992), v10[0], v10[1]);
	v67 = (fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = (((v65.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v72 = i21caf6f2fed31640(cx, fp.wrapping_add(20992), v10[0], v10[1], a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20992), v10[0], v10[1], v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v62) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				'b14: {
					v118 = v83.wrapping_add(16u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v125 = v80.wrapping_add(0u64);
							v126 = (((v125 as u64)) as *const u32).read_unaligned();
							v127 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v126);
							v129 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v131 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v135 = v129.wrapping_add(128u32.wrapping_mul(v131.wrapping_mul(8u32).wrapping_add(0u32)));
							if v116 {
								v143 = 0u32;
								'l15: loop {
									v145 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
									v146 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v145);
									v147 = 4u32.wrapping_mul(v143);
									v150 = v146.wrapping_add(((344u32.wrapping_add(v147) as u64)));
									v151 = (((v125 as u64)) as *const u32).read_unaligned();
									v152 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v151);
									v156 = (((v152.wrapping_add(((v135.wrapping_add(v147) as u64))) as u64)) as *const u32).read_unaligned();
									(((v150 as u64)) as *mut u32).write_unaligned(v156);
									if v116 {
										v170 = v143.wrapping_add(1u32);
										if v116 {
											if ((v170 < 32u32)) {
												v143 = v170;
												continue 'l15;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						}
						v159 = v80.wrapping_add(8u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v160);
						v162 = (((v159 as u64)) as *const u32).read_unaligned();
						v163 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v162);
						v165 = (((v163.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v161, v165);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v138 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v138.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v178 = v80.wrapping_add(0u64);
							v179 = (((v178 as u64)) as *const u32).read_unaligned();
							v180 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v179);
							v182 = (((v180.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v184 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v188 = v182.wrapping_add(128u32.wrapping_mul(v184.wrapping_mul(8u32).wrapping_add(1u32)));
							if v116 {
								v196 = 0u32;
								'l26: loop {
									v198 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
									v199 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v198);
									v200 = 4u32.wrapping_mul(v196);
									v203 = v199.wrapping_add(((344u32.wrapping_add(v200) as u64)));
									v204 = (((v178 as u64)) as *const u32).read_unaligned();
									v205 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v204);
									v209 = (((v205.wrapping_add(((v188.wrapping_add(v200) as u64))) as u64)) as *const u32).read_unaligned();
									(((v203 as u64)) as *mut u32).write_unaligned(v209);
									if v116 {
										v223 = v196.wrapping_add(1u32);
										if v116 {
											if ((v223 < 32u32)) {
												v196 = v223;
												continue 'l26;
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
						}
						v212 = v80.wrapping_add(12u64);
						v213 = (((v212 as u64)) as *const u32).read_unaligned();
						v214 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v213);
						v215 = (((v212 as u64)) as *const u32).read_unaligned();
						v216 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v215);
						v218 = (((v216.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v214, v218);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v191 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v191.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v231 = v80.wrapping_add(0u64);
							v232 = (((v231 as u64)) as *const u32).read_unaligned();
							v233 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v232);
							v235 = (((v233.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v237 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v241 = v235.wrapping_add(128u32.wrapping_mul(v237.wrapping_mul(8u32).wrapping_add(2u32)));
							if v116 {
								v249 = 0u32;
								'l39: loop {
									v251 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v252 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v251);
									v253 = 4u32.wrapping_mul(v249);
									v256 = v252.wrapping_add(((344u32.wrapping_add(v253) as u64)));
									v257 = (((v231 as u64)) as *const u32).read_unaligned();
									v258 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v257);
									v262 = (((v258.wrapping_add(((v241.wrapping_add(v253) as u64))) as u64)) as *const u32).read_unaligned();
									(((v256 as u64)) as *mut u32).write_unaligned(v262);
									if v116 {
										v276 = v249.wrapping_add(1u32);
										if v116 {
											if ((v276 < 32u32)) {
												v249 = v276;
												continue 'l39;
											} else {
												break 'b40;
											}
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								}
							} else {
								break 'b40;
							}
						}
						v265 = v80.wrapping_add(16u64);
						v266 = (((v265 as u64)) as *const u32).read_unaligned();
						v267 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v266);
						v268 = (((v265 as u64)) as *const u32).read_unaligned();
						v269 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v268);
						v271 = (((v269.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v267, v271);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v244 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v244.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v284 = v80.wrapping_add(0u64);
							v285 = (((v284 as u64)) as *const u32).read_unaligned();
							v286 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v285);
							v288 = (((v286.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v290 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v294 = v288.wrapping_add(128u32.wrapping_mul(v290.wrapping_mul(8u32).wrapping_add(3u32)));
							if v116 {
								v302 = 0u32;
								'l52: loop {
									v304 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v305 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v304);
									v306 = 4u32.wrapping_mul(v302);
									v309 = v305.wrapping_add(((344u32.wrapping_add(v306) as u64)));
									v310 = (((v284 as u64)) as *const u32).read_unaligned();
									v311 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v310);
									v315 = (((v311.wrapping_add(((v294.wrapping_add(v306) as u64))) as u64)) as *const u32).read_unaligned();
									(((v309 as u64)) as *mut u32).write_unaligned(v315);
									if v116 {
										v329 = v302.wrapping_add(1u32);
										if v116 {
											if ((v329 < 32u32)) {
												v302 = v329;
												continue 'l52;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
							} else {
								break 'b53;
							}
						}
						v318 = v80.wrapping_add(20u64);
						v319 = (((v318 as u64)) as *const u32).read_unaligned();
						v320 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v319);
						v321 = (((v318 as u64)) as *const u32).read_unaligned();
						v322 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v321);
						v324 = (((v322.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v320, v324);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v297 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v297.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v337 = v80.wrapping_add(0u64);
							v338 = (((v337 as u64)) as *const u32).read_unaligned();
							v339 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v338);
							v341 = (((v339.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v343 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v347 = v341.wrapping_add(128u32.wrapping_mul(v343.wrapping_mul(8u32).wrapping_add(4u32)));
							if v116 {
								v355 = 0u32;
								'l65: loop {
									v357 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v358 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v357);
									v359 = 4u32.wrapping_mul(v355);
									v362 = v358.wrapping_add(((344u32.wrapping_add(v359) as u64)));
									v363 = (((v337 as u64)) as *const u32).read_unaligned();
									v364 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v363);
									v368 = (((v364.wrapping_add(((v347.wrapping_add(v359) as u64))) as u64)) as *const u32).read_unaligned();
									(((v362 as u64)) as *mut u32).write_unaligned(v368);
									if v116 {
										v382 = v355.wrapping_add(1u32);
										if v116 {
											if ((v382 < 32u32)) {
												v355 = v382;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v371 = v80.wrapping_add(24u64);
						v372 = (((v371 as u64)) as *const u32).read_unaligned();
						v373 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v372);
						v374 = (((v371 as u64)) as *const u32).read_unaligned();
						v375 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v374);
						v377 = (((v375.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v373, v377);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v350 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v350.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v390 = v80.wrapping_add(0u64);
							v391 = (((v390 as u64)) as *const u32).read_unaligned();
							v392 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v391);
							v394 = (((v392.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v396 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v400 = v394.wrapping_add(128u32.wrapping_mul(v396.wrapping_mul(8u32).wrapping_add(5u32)));
							if v116 {
								v408 = 0u32;
								'l78: loop {
									v410 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v411 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v410);
									v412 = 4u32.wrapping_mul(v408);
									v415 = v411.wrapping_add(((344u32.wrapping_add(v412) as u64)));
									v416 = (((v390 as u64)) as *const u32).read_unaligned();
									v417 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v416);
									v421 = (((v417.wrapping_add(((v400.wrapping_add(v412) as u64))) as u64)) as *const u32).read_unaligned();
									(((v415 as u64)) as *mut u32).write_unaligned(v421);
									if v116 {
										v435 = v408.wrapping_add(1u32);
										if v116 {
											if ((v435 < 32u32)) {
												v408 = v435;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v424 = v80.wrapping_add(28u64);
						v425 = (((v424 as u64)) as *const u32).read_unaligned();
						v426 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v425);
						v427 = (((v424 as u64)) as *const u32).read_unaligned();
						v428 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v427);
						v430 = (((v428.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v426, v430);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v403 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v403.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v443 = v80.wrapping_add(0u64);
							v444 = (((v443 as u64)) as *const u32).read_unaligned();
							v445 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v444);
							v447 = (((v445.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v449 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v453 = v447.wrapping_add(128u32.wrapping_mul(v449.wrapping_mul(8u32).wrapping_add(6u32)));
							if v116 {
								v461 = 0u32;
								'l91: loop {
									v463 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v464 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v463);
									v465 = 4u32.wrapping_mul(v461);
									v468 = v464.wrapping_add(((344u32.wrapping_add(v465) as u64)));
									v469 = (((v443 as u64)) as *const u32).read_unaligned();
									v470 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v469);
									v474 = (((v470.wrapping_add(((v453.wrapping_add(v465) as u64))) as u64)) as *const u32).read_unaligned();
									(((v468 as u64)) as *mut u32).write_unaligned(v474);
									if v116 {
										v488 = v461.wrapping_add(1u32);
										if v116 {
											if ((v488 < 32u32)) {
												v461 = v488;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v477 = v80.wrapping_add(32u64);
						v478 = (((v477 as u64)) as *const u32).read_unaligned();
						v479 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v478);
						v480 = (((v477 as u64)) as *const u32).read_unaligned();
						v481 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v480);
						v483 = (((v481.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v479, v483);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v456 = (((v118 as u64)) as *const u32).read_unaligned();
				if ((((v456.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v496 = v80.wrapping_add(0u64);
						v497 = (((v496 as u64)) as *const u32).read_unaligned();
						v498 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v497);
						v500 = (((v498.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v502 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v506 = v500.wrapping_add(128u32.wrapping_mul(v502.wrapping_mul(8u32).wrapping_add(7u32)));
						if v116 {
							v509 = 0u32;
							'l103: loop {
								v511 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v512 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v511);
								v513 = 4u32.wrapping_mul(v509);
								v516 = v512.wrapping_add(((344u32.wrapping_add(v513) as u64)));
								v517 = (((v496 as u64)) as *const u32).read_unaligned();
								v518 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v517);
								v522 = (((v518.wrapping_add(((v506.wrapping_add(v513) as u64))) as u64)) as *const u32).read_unaligned();
								(((v516 as u64)) as *mut u32).write_unaligned(v522);
								if v116 {
									v536 = v509.wrapping_add(1u32);
									if v116 {
										if ((v536 < 32u32)) {
											v509 = v536;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v525 = v80.wrapping_add(36u64);
					v526 = (((v525 as u64)) as *const u32).read_unaligned();
					v527 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v115[0], v115[1], v64, v526);
					v528 = (((v525 as u64)) as *const u32).read_unaligned();
					v529 = i4a68305c56d001ea(cx, fp.wrapping_add(20992), v115[0], v115[1], v71, v528);
					v531 = (((v529.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20992), v115[0], v115[1], v527, v531);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_gate_gate_items_inner`, called.
pub(super) unsafe extern "C" fn i78edcd517972af36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

