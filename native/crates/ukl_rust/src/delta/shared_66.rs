//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id975ad699962009b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: bool) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v17: u32;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v377: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v395: bool;
	let mut v454: R<4>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v481: R<2>;
	let mut v482: R<4>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v188: R<4>;
	let mut v192: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v495: R<4>;
	let mut v496: u64;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v503: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v418: R<2>;
	let mut v525: R<4>;
	let mut v529: R<4>;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v226: R<4>;
	let mut v230: R<4>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v430: R<4>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v554: u64;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v242: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v562: R<4>;
	let mut v566: R<4>;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v451: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v645: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v577: bool;
	let mut v648: R<4>;
	let mut v649: u64;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v646: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v657: R<4>;
	let mut v661: R<4>;
	let mut v673: bool;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: bool;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v694: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v325: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v762: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v769: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v777: R<4>;
	let mut v778: u64;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v786: R<4>;
	let mut v790: R<4>;
	let mut v798: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v813: bool;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v942: R<2>;
	let mut v943: u32;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v825: R<4>;
	let mut v826: R<4>;
	let mut v827: u64;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v947: bool;
	let mut v835: R<4>;
	let mut v839: R<4>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: bool;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: u32;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v853: bool;
	let mut v968: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v874: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v986: R<2>;
	let mut v988: R<2>;
	let mut v991: R<2>;
	let mut v885: R<2>;
	let mut v887: R<2>;
	let mut v890: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v996: R<2>;
	let mut v998: R<2>;
	let mut v1001: R<2>;
	let mut v895: R<2>;
	let mut v897: R<2>;
	let mut v900: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v910: R<2>;
	let mut v1019: R<2>;
	let mut v1022: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1028: u32;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v928: R<2>;
	let mut v931: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v937: u32;
	'b3: {
		v3 = k;
		v17 = 0u32;
		v34 = add64(a0, splat64(184u64 as u64));
		v35 = lda_u64(v34, v3);
		v36 = add64(a0, splat64(176u64 as u64));
		v37 = lda_u64(v36, v3);
		v41 = lda_u32_o(add64(v37, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v42 = id283bf94ed8b0df3(cx, fp.wrapping_add(38912), v3[0], v3[1], v35[0], v35[1], v35[2], v35[3], v41[0], v41[1]);
		if a5 {
			v44 = lda_u64(v36, v3);
			v48 = lda_u32_o(add64(v44, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v49 = sub_r(v48, splat(1u32 as u32));
			v52 = v49;
			break 'b3;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v54 = ceq_r(v42, splat(4294967295u32 as u32));
		v55 = and_r(v3, v54);
		v56 = bic_r(v3, v55);
		v57 = any(&v56);
		if v57 {
			'b11: {
				v59 = lda_u64(v36, v56);
				v61 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v63 = lda_u32_o(add64(v59, v61), v56);
				v67 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v68 = and_r(v56, v67);
				v69 = any(&v68);
				if v69 {
					'b14: {
						v74 = lda_u64(v36, v68);
						v76 = lda_u32_o(add64(v74, v61), v68);
						v78 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v79 = add64(a0, splat64(192u64 as u64));
						v80 = lda_u64(v79, v68);
						v81 = lda_u64(v79, v68);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = lda_u32(v82, v68);
						v85 = lda_u32_o(add64(v81, splat64(324u64 as u64)), v68);
						v92 = lda_u32_o(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v68);
						v94 = ie0b84759370f45da(cx, fp.wrapping_add(38912), v68[0], v68[1], a0[0], a0[1], a0[2], a0[3], v42[0], v42[1], v78[0], v78[1], v92[0], v92[1]);
						v95 = lda_u64(v34, v68);
						v96 = add64(a0, splat64(208u64 as u64));
						v97 = i1676ee59f066ab98(cx, fp.wrapping_add(38912), v68[0], v68[1], v95[0], v95[1], v95[2], v95[3], v96[0], v96[1], v96[2], v96[3], v42[0], v42[1]);
						v99 = ceq_r(v94, splat(4294967295u32 as u32));
						v100 = and_r(v68, v99);
						v101 = any(&v100);
						if v101 {
							'b17: {
								v111 = cne_r(v97, splat(4294967295u32 as u32));
								v112 = and_r(v100, v111);
								v113 = bic_r(v100, v111);
								v114 = any(&v112);
								if v114 {
									v122 = { let c0: R<2> = splat(0u32 as u32); i5dea5be486c352bf(cx, fp.wrapping_add(38912), v112[0], v112[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v97[0], v97[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
									v125 = v122;
									break 'b17;
								} else {
									v125 = splat(v17 as u32);
									break 'b17;
								}
							}
							v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
							v128 = orr_r(v55, v100);
							(v117, v118) = (v128, v127);
							break 'b14;
						} else {
							(v117, v118) = (v55, splat(0u32 as u32));
							break 'b14;
						}
					}
					v119 = bic_r(v68, v117);
					v120 = any(&v119);
					if v120 {
						v130 = lda_u64(v36, v119);
						v132 = lda_u32_o(add64(v130, v61), v119);
						v135 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v136 = lda_u64(v34, v119);
						v143 = lda_u32_o(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
						v144 = ceq_r(v143, splat(4294967295u32 as u32));
						v146 = and_r(v135, v144);
						v147 = and_r(v119, v146);
						v148 = bsl_r(v147, splat(0u32 as u32), v118);
						v149 = orr_r(v117, v147);
						v150 = bic_r(v119, v149);
						v151 = any(&v150);
						if v151 {
							'b34: {
								v154 = v135;
								v155 = and_r(v150, v154);
								v156 = bic_r(v150, v154);
								v157 = any(&v155);
								if v157 {
									v160 = v144;
									v161 = bic_r(v155, v160);
									v162 = any(&v161);
									if v162 {
										'b48: {
											v179 = fla((fp as u64).wrapping_add(44800), 80);
											v180 = (l64(a0)[first(&v161) & 7] as u64);
											v182 = eq64(a0, splat64(v180 as u64));
											v183 = bic_r(v161, v182);
											v184 = any(&v183);
											if v184 {
												i740b77c32bd88b59(cx, fp.wrapping_add(48128), v161[0], v161[1], a0[0], a0[1], a0[2], a0[3], v143[0], v143[1]);
												v188 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											} else {
												i95f3445836814b05(cx, fp.wrapping_add(48128), v161[0], v161[1], v180, v143[0], v143[1]);
												v192 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											}
										}
										v196 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v197 = bsl_r(v161, v196, splat(0u32 as u32));
										v165 = v197;
										break 'b34;
									} else {
										v165 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v165 = splat(v17 as u32);
									break 'b34;
								}
							}
							'b49: {
								v166 = bsl_r(v156, splat(0u32 as u32), v165);
								v167 = lda_u64(v34, v150);
								v168 = i1676ee59f066ab98(cx, fp.wrapping_add(38912), v150[0], v150[1], v167[0], v167[1], v167[2], v167[3], v96[0], v96[1], v96[2], v96[3], v42[0], v42[1]);
								v169 = lda_u64(v36, v150);
								v171 = lda_u32_o(add64(v169, v61), v150);
								v174 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v175 = v174;
								v176 = and_r(v150, v175);
								v177 = any(&v176);
								if v177 {
									v199 = lda_u64(v79, v176);
									v200 = lda_u64(v79, v176);
									v201 = lda_u32(v82, v176);
									v203 = lda_u32_o(add64(v200, splat64(324u64 as u64)), v176);
									v210 = lda_u32_o(add64(v199, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v201), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v176);
									v213 = bsl_r(v176, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v210.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v174);
									v216 = v213;
									break 'b49;
								} else {
									v216 = v174;
									break 'b49;
								}
							}
							'b61: {
								v217 = fla((fp as u64).wrapping_add(13056), 384);
								v218 = fla((fp as u64).wrapping_add(25344), 384);
								v219 = (l64(a0)[first(&v150) & 7] as u64);
								v221 = eq64(a0, splat64(v219 as u64));
								v222 = bic_r(v150, v221);
								v223 = any(&v222);
								if v223 {
									if80b55e0d15a4f88(cx, fp.wrapping_add(38912), v150[0], v150[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v94[0], v94[1]);
									v226 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								} else {
									ib0b107d924ae7d53(cx, fp.wrapping_add(38912), v150[0], v150[1], v219, a1[0], a1[1], v42[0], v42[1], v94[0], v94[1]);
									v230 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25344), &v150, 384);
							ifd495d6062b783fc(cx, fp.wrapping_add(38912), v150[0], v150[1], a0[0], a0[1], a0[2], a0[3], v217[0], v217[1], v217[2], v217[3], a1[0], a1[1], v42[0], v42[1], v168[0], v168[1]);
							v235 = i05f4473db8dbb2a9(cx, fp.wrapping_add(38912), v150[0], v150[1], v217[0], v217[1], v217[2], v217[3]);
							(v237, v238, v239, v240, v241) = (v150, v235, v149, splat(0u32 as u32), v148);
							'l67: loop {
								'b84: {
									v242 = any(&v237);
									if v242 {
										v251 = cne_r(v238, splat(4294967295u32 as u32));
										v252 = and_r(v237, v251);
										v253 = any(&v252);
										if v253 {
											'b100: {
												v256 = and_r(v252, v154);
												v257 = any(&v256);
												if v257 {
													'b109: {
														v260 = cge_r(v238, v166);
														v261 = v260;
														v262 = bic_r(v256, v261);
														v263 = any(&v262);
														if v263 {
															v273 = i8a597112160b13b9(cx, fp.wrapping_add(38912), v262[0], v262[1], a0[0], a0[1], a0[2], a0[3], v143[0], v143[1], v238[0], v238[1]);
															v275 = bsl_r(v262, ceq_r(v273, R([vdupq_n_u32(0); 2])), v260);
															v278 = v275;
															break 'b109;
														} else {
															v278 = v260;
															break 'b109;
														}
													}
													v279 = bsl_r(v256, v278, v135);
													v266 = v279;
													break 'b100;
												} else {
													v266 = v135;
													break 'b100;
												}
											}
											'b120: {
												v267 = v266;
												v268 = and_r(v252, v267);
												v269 = bic_r(v252, v268);
												v270 = bic_r(v269, v239);
												v271 = any(&v270);
												if v271 {
													v281 = { let c0: R<2> = splat(4294967295u32 as u32); ie633f72f7725879b(cx, fp.wrapping_add(49664), v270[0], v270[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v94[0], v94[1], v238[0], v238[1], c0[0], c0[1]) };
													v283 = ceq_r(v281, R([vdupq_n_u32(0); 2]));
													v284 = and_r(v270, v283);
													v285 = orr_r(v268, v284);
													v286 = bic_r(v270, v285);
													v287 = bic_r(v286, v239);
													v288 = any(&v287);
													if v288 {
														'b135: {
															v297 = cne_r(v168, splat(4294967295u32 as u32));
															v298 = v297;
															v299 = and_r(v287, v298);
															v300 = any(&v299);
															if v300 {
																v303 = lda_u64(v34, v299);
																v304 = i461de938c470d212(cx, fp.wrapping_add(38912), v299[0], v299[1], a0[0], a0[1], a0[2], a0[3], v303[0], v303[1], v303[2], v303[3], v96[0], v96[1], v96[2], v96[3], v42[0], v42[1], v168[0], v168[1], v94[0], v94[1], v238[0], v238[1], v216[0], v216[1]);
																v306 = bsl_r(v299, ceq_r(v304, R([vdupq_n_u32(0); 2])), v297);
																v309 = v306;
																break 'b135;
															} else {
																v309 = v297;
																break 'b135;
															}
														}
														v310 = v309;
														v311 = and_r(v287, v310);
														v312 = orr_r(v285, v311);
														v313 = bic_r(v287, v312);
														v314 = bic_r(v313, v239);
														v315 = any(&v314);
														if v315 {
															v317 = { let c0: R<2> = splat((1i64 as i32) as u32); i9d8e740170d946dc(cx, fp.wrapping_add(38912), v314[0], v314[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v238[0], v238[1], c0[0], c0[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v240[0], v240[1]) };
															v318 = bsl_r(v314, v317, v240);
															if a2 {
																v321 = bsl_r(v314, v317, v241);
																v322 = orr_r(v239, v314);
																(v291, v292, v293) = (v322, v318, v321);
																break 'b120;
															} else {
																(v291, v292, v293) = (v239, v318, v241);
																break 'b120;
															}
														} else {
															(v291, v292, v293) = (v239, v240, v241);
															break 'b120;
														}
													} else {
														(v291, v292, v293) = (v239, v240, v241);
														break 'b120;
													}
												} else {
													(v291, v292, v293) = (v239, v240, v241);
													break 'b120;
												}
											}
											v294 = bic_r(v252, v291);
											v295 = any(&v294);
											if v295 {
												v325 = i05f4473db8dbb2a9(cx, fp.wrapping_add(38912), v294[0], v294[1], v217[0], v217[1], v217[2], v217[3]);
												(v237, v238, v239, v240, v241) = (v294, v325, v291, v292, v293);
												continue 'l67;
											} else {
												(v244, v245, v246) = (v291, v292, v293);
												break 'b84;
											}
										} else {
											(v244, v245, v246) = (v239, v240, v241);
											break 'b84;
										}
									} else {
										(v244, v245, v246) = (v239, v240, v241);
										break 'b84;
									}
								}
								v247 = bic_r(v150, v244);
								v248 = any(&v247);
								if v248 {
									'b112: {
										v329 = cne_r(v168, splat(4294967295u32 as u32));
										v330 = and_r(v247, v329);
										v331 = bic_r(v247, v329);
										v332 = any(&v330);
										if v332 {
											v335 = i5dea5be486c352bf(cx, fp.wrapping_add(38912), v330[0], v330[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v168[0], v168[1], a2, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v245[0], v245[1]);
											v338 = v335;
											break 'b112;
										} else {
											v338 = splat(v17 as u32);
											break 'b112;
										}
									}
									v340 = bsl_r(v247, bsl_r(v331, v245, v338), v246);
									v341 = orr_r(v244, v247);
									(v104, v105, v106) = (v341, v340, v245);
									break 'b11;
								} else {
									(v104, v105, v106) = (v244, v246, v245);
									break 'b11;
								}
							}
						} else {
							(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v104, v105, v106) = (v55, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v107 = bic_r(v56, v104);
			v108 = any(&v107);
			if v108 {
				'b26: {
					v343 = lda_u64(v34, v107);
					v344 = add64(a0, splat64(208u64 as u64));
					v345 = iffb9066a4485eb9e(cx, fp.wrapping_add(38912), v107[0], v107[1], v343[0], v343[1], v343[2], v343[3], v344[0], v344[1], v344[2], v344[3], v42[0], v42[1]);
					v347 = cne_r(v345, splat(4294967295u32 as u32));
					v348 = and_r(v107, v347);
					v349 = any(&v348);
					if v349 {
						v352 = fla((fp as u64).wrapping_add(38912), 56);
						cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v348, 56);
						v354 = fla((fp as u64).wrapping_add(38920), 56);
						v355 = ld_u64(((fp as u64).wrapping_add(38920)) as *const u8, iota(0), 56);
						v360 = lda_u32_o(add64(v355, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v345)), R([vdupq_n_u32(0); 2]))), v348);
						v361 = iee0cb381d1ce18d7(cx, fp.wrapping_add(38912), v348[0], v348[1], v344[0], v344[1], v344[2], v344[3], v345[0], v345[1]);
						v363 = cge_r(v360, v361);
						v364 = and_r(v348, v363);
						v365 = bsl_r(v364, splat(0u32 as u32), v105);
						v366 = orr_r(v104, v364);
						v367 = bic_r(v348, v366);
						v368 = any(&v367);
						if v368 {
							v377 = fla((fp as u64).wrapping_add(44544), 56);
							cpy(at((fp as u64).wrapping_add(44544), iota(0), 56), l64(v344), &v367, 56);
							v379 = ld_u64(((fp as u64).wrapping_add(44544)) as *const u8, iota(0), 56);
							v380 = fla((fp as u64).wrapping_add(44576), 56);
							v381 = ld_u32(((fp as u64).wrapping_add(44576)) as *const u8, iota(0), 56);
							v386 = lda_u32_o(add64(v379, mul64(cat_w(add_r(v381, v345), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v367);
							v387 = iac68457e1027d9d1(cx, fp.wrapping_add(47104), v367[0], v367[1], a0[0], a0[1], a0[2], a0[3], v386[0], v386[1]);
							(v390, v391, v392, v393, v394) = (v367, v360, v366, v106, v365);
							'l29: loop {
								'b45: {
									v395 = any(&v390);
									if v395 {
										v405 = clt_r(v391, v361);
										v406 = and_r(v390, v405);
										v407 = any(&v406);
										if v407 {
											'b57: {
												v410 = i0946998f55ddd083(cx, fp.wrapping_add(38912), v406[0], v406[1], a0[0], a0[1], a0[2], a0[3]);
												v412 = ne64(v410, splat64(0u64 as u64));
												v413 = and_r(v406, v412);
												v414 = any(&v413);
												if v414 {
													{ let mut b = bits(&v413); if b != 0 { let a = l64(add64(v410, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v421 = i091f9a311f1399bb(cx, fp.wrapping_add(38912), v406[0], v406[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v387[0], v387[1], v387[2], v387[3], v391[0], v391[1]);
												v423 = ceq_r(v421, R([vdupq_n_u32(0); 2]));
												v424 = and_r(v406, v423);
												v425 = bic_r(v406, v424);
												v426 = bic_r(v425, v392);
												v427 = any(&v426);
												if v427 {
													v430 = lda_u64(add64(v387, splat64(600u64 as u64)), v426);
													v436 = lda_u32(add64(v387, add64(v430, mul64(splat64(4u64 as u64), cat_w(v391, R([vdupq_n_u32(0); 2]))))), v426);
													v437 = i9d8e740170d946dc(cx, fp.wrapping_add(38912), v426[0], v426[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v391[0], v391[1], v436[0], v436[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v393[0], v393[1]);
													v438 = bsl_r(v426, v437, v393);
													if a2 {
														v447 = bsl_r(v426, v437, v394);
														v448 = orr_r(v392, v426);
														(v441, v442, v443) = (v448, v438, v447);
														break 'b70;
													} else {
														(v441, v442, v443) = (v392, v438, v394);
														break 'b70;
													}
												} else {
													(v441, v442, v443) = (v392, v393, v394);
													break 'b70;
												}
											}
											v444 = bic_r(v406, v441);
											v445 = any(&v444);
											if v445 {
												v451 = add_r(v391, splat(1u32 as u32));
												(v390, v391, v392, v393, v394) = (v444, v451, v441, v442, v443);
												continue 'l29;
											} else {
												(v397, v398, v399) = (v441, v442, v443);
												break 'b45;
											}
										} else {
											(v397, v398, v399) = (v392, v393, v394);
											break 'b45;
										}
									} else {
										(v397, v398, v399) = (v392, v393, v394);
										break 'b45;
									}
								}
								v400 = bic_r(v367, v397);
								v401 = bsl_r(v400, v398, v399);
								v402 = orr_r(v397, v400);
								(v371, v372, v373) = (v402, v401, v398);
								break 'b26;
							}
						} else {
							(v371, v372, v373) = (v366, v365, v106);
							break 'b26;
						}
					} else {
						(v371, v372, v373) = (v104, v105, v106);
						break 'b26;
					}
				}
				v374 = bic_r(v107, v371);
				v375 = any(&v374);
				if v375 {
					v454 = fla((fp as u64).wrapping_add(38912), 56);
					cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v374, 56);
					v456 = fla((fp as u64).wrapping_add(38952), 56);
					v457 = ld_u32(((fp as u64).wrapping_add(38952)) as *const u8, iota(0), 56);
					v458 = cle_r(v457, splat(1u32 as u32));
					v459 = v458;
					v460 = bic_r(v374, v459);
					v461 = fla((fp as u64).wrapping_add(38956), 56);
					v462 = ld_u32(((fp as u64).wrapping_add(38956)) as *const u8, iota(0), 56);
					v466 = ceq_r(orr_r(v458, ceq_r(v462, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v467 = and_r(v374, v466);
					v468 = bsl_r(v467, splat(0u32 as u32), v372);
					v469 = orr_r(v371, v467);
					v470 = bic_r(v374, v469);
					v471 = any(&v470);
					if v471 {
						'b54: {
							v474 = lda_u64(v34, v470);
							v475 = mul_r(splat(8u32 as u32), v42);
							v481 = lda_u32_o(add64(v474, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v470);
							v482 = lda_u64(v34, v470);
							v488 = lda_u32_o(add64(v482, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v470);
							v489 = ceq_r(v481, splat(4294967295u32 as u32));
							v490 = v489;
							v491 = bic_r(v470, v490);
							v492 = any(&v491);
							if v492 {
								'b58: {
									v495 = fla((fp as u64).wrapping_add(44800), 80);
									v496 = (l64(a0)[first(&v491) & 7] as u64);
									v498 = eq64(a0, splat64(v496 as u64));
									v499 = bic_r(v491, v498);
									v500 = any(&v499);
									if v500 {
										i740b77c32bd88b59(cx, fp.wrapping_add(48128), v491[0], v491[1], a0[0], a0[1], a0[2], a0[3], v481[0], v481[1]);
										v525 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									} else {
										i95f3445836814b05(cx, fp.wrapping_add(48128), v491[0], v491[1], v496, v481[0], v481[1]);
										v529 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									}
								}
								v533 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v534 = bsl_r(v491, v533, splat(0u32 as u32));
								v503 = v534;
								break 'b54;
							} else {
								v503 = splat(0u32 as u32);
								break 'b54;
							}
						}
						'b66: {
							v504 = lda_u64(v36, v470);
							v506 = lda_u32_o(add64(v504, v61), v470);
							v510 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v506.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v511 = bic_r(v470, v510);
							v513 = bsl_r(v511, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v514 = icbe79fd8326126e6(cx, fp.wrapping_add(38912), v470[0], v470[1], a0[0], a0[1], a0[2], a0[3]);
							v515 = v513;
							v516 = i4c945a70f3961464(cx, fp.wrapping_add(38912), v470[0], v470[1], v344[0], v344[1], v344[2], v344[3], v515[0], v515[1], v514[0], v514[1]);
							v517 = sub_r(R([vdupq_n_u32(0); 2]), v515);
							v518 = i4c945a70f3961464(cx, fp.wrapping_add(38912), v470[0], v470[1], v344[0], v344[1], v344[2], v344[3], v517[0], v517[1], v514[0], v514[1]);
							v520 = ceq_r(v488, splat(4294967295u32 as u32));
							v521 = and_r(v470, v520);
							v522 = any(&v521);
							if v522 {
								v538 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 2])));
								v539 = and_r(v521, v538);
								v540 = bsl_r(v539, splat(0u32 as u32), v468);
								v541 = orr_r(v469, v539);
								v542 = bic_r(v521, v541);
								v543 = any(&v542);
								if v543 {
									'b79: {
										v552 = fla((fp as u64).wrapping_add(13312), 384);
										v553 = fla((fp as u64).wrapping_add(25600), 384);
										v554 = (l64(a0)[first(&v542) & 7] as u64);
										v556 = eq64(a0, splat64(v554 as u64));
										v557 = bic_r(v542, v556);
										v558 = any(&v557);
										if v558 {
											i3acaf5aa45bacea9(cx, fp.wrapping_add(38912), v542[0], v542[1], a0[0], a0[1], a0[2], a0[3], v481[0], v481[1]);
											v562 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										} else {
											i0a059042abc427f2(cx, fp.wrapping_add(38912), v542[0], v542[1], v554, v481[0], v481[1]);
											v566 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25600), &v542, 384);
									v570 = i05f4473db8dbb2a9(cx, fp.wrapping_add(38912), v542[0], v542[1], v552[0], v552[1], v552[2], v552[3]);
									(v572, v573, v574, v575, v576) = (v542, v570, v541, v373, v540);
									'l85: loop {
										'b105: {
											v577 = any(&v572);
											if v577 {
												v587 = cne_r(v573, splat(4294967295u32 as u32));
												v588 = and_r(v572, v587);
												v589 = any(&v588);
												if v589 {
													'b121: {
														v592 = ie633f72f7725879b(cx, fp.wrapping_add(38912), v588[0], v588[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v481[0], v481[1], v573[0], v573[1], v52[0], v52[1]);
														v593 = ceq_r(v592, R([vdupq_n_u32(0); 2]));
														v594 = v593;
														v595 = bic_r(v588, v594);
														v596 = any(&v595);
														if v596 {
															v599 = id8b9753c4d7f93e6(cx, fp.wrapping_add(38912), v595[0], v595[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v573[0], v573[1], (-1i64 as i32));
															v601 = bsl_r(v595, ceq_r(v599, R([vdupq_n_u32(0); 2])), v593);
															v604 = v601;
															break 'b121;
														} else {
															v604 = v593;
															break 'b121;
														}
													}
													'b138: {
														v605 = v604;
														v606 = and_r(v588, v605);
														v607 = bic_r(v588, v606);
														v608 = bic_r(v607, v574);
														v609 = any(&v608);
														if v609 {
															'b144: {
																v611 = i4e013daa58f87b17(cx, fp.wrapping_add(38912), v608[0], v608[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], a5, v573[0], v573[1], v517[0], v517[1], v481[0], v481[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v575[0], v575[1]);
																v612 = bsl_r(v608, v611, v575);
																if a2 {
																	v622 = bsl_r(v608, cgt_r(v612, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																	v625 = v622;
																	break 'b144;
																} else {
																	v625 = splat(if a2 { u32::MAX } else { 0 });
																	break 'b144;
																}
															}
															v626 = v625;
															v627 = and_r(v608, v626);
															v628 = bsl_r(v627, v612, v576);
															v629 = orr_r(v574, v627);
															(v615, v616, v617) = (v629, v612, v628);
															break 'b138;
														} else {
															(v615, v616, v617) = (v574, v575, v576);
															break 'b138;
														}
													}
													v618 = bic_r(v588, v615);
													v619 = any(&v618);
													if v619 {
														v631 = i05f4473db8dbb2a9(cx, fp.wrapping_add(38912), v618[0], v618[1], v552[0], v552[1], v552[2], v552[3]);
														(v572, v573, v574, v575, v576) = (v618, v631, v615, v616, v617);
														continue 'l85;
													} else {
														(v579, v580, v581) = (v615, v616, v617);
														break 'b105;
													}
												} else {
													(v579, v580, v581) = (v574, v575, v576);
													break 'b105;
												}
											} else {
												(v579, v580, v581) = (v574, v575, v576);
												break 'b105;
											}
										}
										v582 = bic_r(v542, v579);
										v583 = bsl_r(v582, v580, v581);
										v584 = orr_r(v579, v582);
										(v546, v547, v548) = (v584, v580, v583);
										break 'b66;
									}
								} else {
									(v546, v547, v548) = (v541, v373, v540);
									break 'b66;
								}
							} else {
								(v546, v547, v548) = (v469, v373, v468);
								break 'b66;
							}
						}
						v549 = bic_r(v470, v546);
						v550 = any(&v549);
						if v550 {
							'b88: {
								v634 = i0946998f55ddd083(cx, fp.wrapping_add(38912), v549[0], v549[1], a0[0], a0[1], a0[2], a0[3]);
								v635 = v516;
								v636 = and_r(v549, v635);
								v637 = bic_r(v549, v635);
								v638 = any(&v636);
								if v638 {
									v641 = bic_r(v636, v520);
									v642 = any(&v641);
									if v642 {
										'b106: {
											v648 = fla((fp as u64).wrapping_add(44800), 80);
											v649 = (l64(a0)[first(&v641) & 7] as u64);
											v651 = eq64(a0, splat64(v649 as u64));
											v652 = bic_r(v641, v651);
											v653 = any(&v652);
											if v653 {
												i740b77c32bd88b59(cx, fp.wrapping_add(48128), v641[0], v641[1], a0[0], a0[1], a0[2], a0[3], v488[0], v488[1]);
												v657 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											} else {
												i95f3445836814b05(cx, fp.wrapping_add(48128), v641[0], v641[1], v649, v488[0], v488[1]);
												v661 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											}
										}
										v665 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v666 = bsl_r(v641, v665, splat(0u32 as u32));
										v645 = v666;
										break 'b88;
									} else {
										v645 = splat(0u32 as u32);
										break 'b88;
									}
								} else {
									v645 = splat(v17 as u32);
									break 'b88;
								}
							}
							v646 = bsl_r(v637, v503, v645);
							(v668, v669, v670, v671, v672) = (v549, v503, v546, v547, v548);
							'l97: loop {
								'b117: {
									v673 = any(&v668);
									if v673 {
										v682 = clt_r(v669, v646);
										v683 = and_r(v668, v682);
										v684 = any(&v683);
										if v684 {
											'b132: {
												v688 = ne64(v634, splat64(0u64 as u64));
												v689 = and_r(v683, v688);
												v690 = any(&v689);
												if v690 {
													{ let mut b = bits(&v689); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v697 = i8a597112160b13b9(cx, fp.wrapping_add(38912), v683[0], v683[1], a0[0], a0[1], a0[2], a0[3], v488[0], v488[1], v669[0], v669[1]);
												v698 = ceq_r(v697, R([vdupq_n_u32(0); 2]));
												v699 = v698;
												v700 = bic_r(v683, v699);
												v701 = any(&v700);
												if v701 {
													v703 = ie633f72f7725879b(cx, fp.wrapping_add(38912), v700[0], v700[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v488[0], v488[1], v669[0], v669[1], v52[0], v52[1]);
													v705 = bsl_r(v700, ceq_r(v703, R([vdupq_n_u32(0); 2])), v698);
													v708 = v705;
													break 'b147;
												} else {
													v708 = v698;
													break 'b147;
												}
											}
											'b157: {
												v709 = v708;
												v710 = bic_r(v683, v709);
												v711 = any(&v710);
												if v711 {
													v713 = id8b9753c4d7f93e6(cx, fp.wrapping_add(38912), v710[0], v710[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v669[0], v669[1], (1i64 as i32));
													v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 2])), v708);
													v718 = v715;
													break 'b157;
												} else {
													v718 = v708;
													break 'b157;
												}
											}
											'b169: {
												v719 = v718;
												v720 = and_r(v683, v719);
												v721 = bic_r(v683, v720);
												v722 = bic_r(v721, v670);
												v723 = any(&v722);
												if v723 {
													'b174: {
														v725 = i4e013daa58f87b17(cx, fp.wrapping_add(38912), v722[0], v722[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], a5, v669[0], v669[1], v515[0], v515[1], v488[0], v488[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v671[0], v671[1]);
														v726 = bsl_r(v722, v725, v671);
														if a2 {
															v736 = bsl_r(v722, cgt_r(v726, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
															v739 = v736;
															break 'b174;
														} else {
															v739 = splat(if a2 { u32::MAX } else { 0 });
															break 'b174;
														}
													}
													v740 = v739;
													v741 = and_r(v722, v740);
													v742 = bsl_r(v741, v726, v672);
													v743 = orr_r(v670, v741);
													(v729, v730, v731) = (v743, v726, v742);
													break 'b169;
												} else {
													(v729, v730, v731) = (v670, v671, v672);
													break 'b169;
												}
											}
											v732 = bic_r(v683, v729);
											v733 = any(&v732);
											if v733 {
												v745 = add_r(v669, splat(1u32 as u32));
												(v668, v669, v670, v671, v672) = (v732, v745, v729, v730, v731);
												continue 'l97;
											} else {
												(v675, v676, v677) = (v729, v730, v731);
												break 'b117;
											}
										} else {
											(v675, v676, v677) = (v670, v671, v672);
											break 'b117;
										}
									} else {
										(v675, v676, v677) = (v670, v671, v672);
										break 'b117;
									}
								}
								v678 = bic_r(v549, v675);
								v679 = any(&v678);
								if v679 {
									v750 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 2])));
									v751 = and_r(v678, v750);
									v752 = bsl_r(v751, v676, v677);
									v753 = orr_r(v675, v751);
									v754 = bic_r(v678, v753);
									v755 = any(&v754);
									if v755 {
										(v760, v761) = (v754, v488);
										'l141: loop {
											'b156: {
												v762 = any(&v760);
												if v762 {
													v769 = cne_r(v761, splat(4294967295u32 as u32));
													v772 = and_r(v769, cne_r(v761, v481));
													v773 = and_r(v760, v772);
													v774 = any(&v773);
													if v774 {
														'b164: {
															v777 = fla((fp as u64).wrapping_add(13824), 80);
															v778 = (l64(a0)[first(&v773) & 7] as u64);
															v780 = eq64(a0, splat64(v778 as u64));
															v781 = bic_r(v773, v780);
															v782 = any(&v781);
															if v782 {
																i740b77c32bd88b59(cx, fp.wrapping_add(38912), v773[0], v773[1], a0[0], a0[1], a0[2], a0[3], v761[0], v761[1]);
																v786 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															} else {
																i95f3445836814b05(cx, fp.wrapping_add(38912), v773[0], v773[1], v778, v761[0], v761[1]);
																v790 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															}
														}
														v794 = ld_u32(((fp as u64).wrapping_add(13824).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v795 = bsl_r(v773, v794, v761);
														v796 = bic_r(v773, v753);
														(v760, v761) = (v796, v795);
														continue 'l141;
													} else {
														break 'b156;
													}
												} else {
													break 'b156;
												}
											}
											'b166: {
												v765 = ceq_r(v761, v481);
												v766 = and_r(v754, v765);
												v767 = any(&v766);
												if v767 {
													v798 = bsl_r(v766, v488, v761);
													(v807, v808, v809, v810, v811, v812) = (v766, v798, splat(v17 as u32), v753, v676, v752);
													'l165: loop {
														'b179: {
															v813 = any(&v807);
															if v813 {
																v820 = cne_r(v808, v481);
																v821 = and_r(v807, v820);
																v822 = any(&v821);
																if v822 {
																	'b185: {
																		v825 = fla((fp as u64).wrapping_add(13824), 80);
																		v826 = fla((fp as u64).wrapping_add(16384), 80);
																		v827 = (l64(a0)[first(&v821) & 7] as u64);
																		v829 = eq64(a0, splat64(v827 as u64));
																		v830 = bic_r(v821, v829);
																		v831 = any(&v830);
																		if v831 {
																			i740b77c32bd88b59(cx, fp.wrapping_add(38912), v821[0], v821[1], a0[0], a0[1], a0[2], a0[3], v808[0], v808[1]);
																			v835 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		} else {
																			i95f3445836814b05(cx, fp.wrapping_add(38912), v821[0], v821[1], v827, v808[0], v808[1]);
																			v839 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v821, 80);
																	v844 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v845 = bsl_r(v821, v844, v809);
																	v846 = ibdef143e38c1715e(cx, fp.wrapping_add(38912), v821[0], v821[1], v825[0], v825[1], v825[2], v825[3]);
																	(v848, v849, v850, v851, v852) = (v821, 0u32, v810, v811, v812);
																	'l189: loop {
																		'b197: {
																			v853 = any(&v848);
																			if v853 {
																				v862 = clt_r(splat(v849 as u32), v846);
																				v863 = and_r(v848, v862);
																				v864 = any(&v863);
																				if v864 {
																					'b203: {
																						v868 = ne64(v634, splat64(0u64 as u64));
																						v869 = and_r(v863, v868);
																						v870 = any(&v869);
																						if v870 {
																							{ let mut b = bits(&v869); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v877 = { let c0: R<2> = splat(v849 as u32); ie109f8e5c7836467(cx, fp.wrapping_add(38912), v863[0], v863[1], a0[0], a0[1], a0[2], a0[3], v825[0], v825[1], v825[2], v825[3], c0[0], c0[1]) };
																						v878 = ceq_r(v877, splat(4294967295u32 as u32));
																						v880 = orr_r(v878, cge_r(v877, v503));
																						v881 = v880;
																						v882 = bic_r(v863, v881);
																						v883 = any(&v882);
																						if v883 {
																							v885 = i8a597112160b13b9(cx, fp.wrapping_add(38912), v882[0], v882[1], a0[0], a0[1], a0[2], a0[3], v845[0], v845[1], v877[0], v877[1]);
																							v887 = bsl_r(v882, ceq_r(v885, R([vdupq_n_u32(0); 2])), v880);
																							v890 = v887;
																							break 'b209;
																						} else {
																							v890 = v880;
																							break 'b209;
																						}
																					}
																					'b215: {
																						v891 = v890;
																						v892 = bic_r(v863, v891);
																						v893 = any(&v892);
																						if v893 {
																							v895 = ie633f72f7725879b(cx, fp.wrapping_add(38912), v892[0], v892[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v481[0], v481[1], v877[0], v877[1], v52[0], v52[1]);
																							v897 = bsl_r(v892, ceq_r(v895, R([vdupq_n_u32(0); 2])), v890);
																							v900 = v897;
																							break 'b215;
																						} else {
																							v900 = v890;
																							break 'b215;
																						}
																					}
																					'b223: {
																						v901 = v900;
																						v902 = bic_r(v863, v901);
																						v903 = any(&v902);
																						if v903 {
																							v905 = id8b9753c4d7f93e6(cx, fp.wrapping_add(38912), v902[0], v902[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v877[0], v877[1], (-1i64 as i32));
																							v907 = bsl_r(v902, ceq_r(v905, R([vdupq_n_u32(0); 2])), v900);
																							v910 = v907;
																							break 'b223;
																						} else {
																							v910 = v900;
																							break 'b223;
																						}
																					}
																					'b231: {
																						v911 = v910;
																						v912 = and_r(v863, v911);
																						v913 = bic_r(v863, v912);
																						v914 = bic_r(v913, v850);
																						v915 = any(&v914);
																						if v915 {
																							'b232: {
																								v917 = i4e013daa58f87b17(cx, fp.wrapping_add(38912), v914[0], v914[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], a5, v877[0], v877[1], v517[0], v517[1], v481[0], v481[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v851[0], v851[1]);
																								v918 = bsl_r(v914, v917, v851);
																								if a2 {
																									v928 = bsl_r(v914, cgt_r(v918, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																									v931 = v928;
																									break 'b232;
																								} else {
																									v931 = splat(if a2 { u32::MAX } else { 0 });
																									break 'b232;
																								}
																							}
																							v932 = v931;
																							v933 = and_r(v914, v932);
																							v934 = bsl_r(v933, v918, v852);
																							v935 = orr_r(v850, v933);
																							(v921, v922, v923) = (v935, v918, v934);
																							break 'b231;
																						} else {
																							(v921, v922, v923) = (v850, v851, v852);
																							break 'b231;
																						}
																					}
																					v924 = bic_r(v863, v921);
																					v925 = any(&v924);
																					if v925 {
																						v937 = v849.wrapping_add(1u32);
																						(v848, v849, v850, v851, v852) = (v924, v937, v921, v922, v923);
																						continue 'l189;
																					} else {
																						(v855, v856, v857) = (v921, v922, v923);
																						break 'b197;
																					}
																				} else {
																					(v855, v856, v857) = (v850, v851, v852);
																					break 'b197;
																				}
																			} else {
																				(v855, v856, v857) = (v850, v851, v852);
																				break 'b197;
																			}
																		}
																		v858 = bic_r(v821, v855);
																		v859 = bsl_r(v858, v845, v808);
																		(v807, v808, v809, v810, v811, v812) = (v858, v859, v845, v855, v856, v857);
																		continue 'l165;
																	}
																} else {
																	break 'b179;
																}
															} else {
																break 'b179;
															}
														}
														v815 = bic_r(v766, v810);
														v816 = bsl_r(v815, v811, v812);
														v817 = orr_r(v810, v815);
														(v801, v802, v803) = (v817, v811, v816);
														break 'b166;
													}
												} else {
													(v801, v802, v803) = (v753, v676, v752);
													break 'b166;
												}
											}
											v804 = bic_r(v754, v801);
											v805 = any(&v804);
											if v805 {
												(v942, v943, v944, v945, v946) = (v804, 0u32, v801, v802, v803);
												'l180: loop {
													'b188: {
														v947 = any(&v942);
														if v947 {
															v956 = clt_r(splat(v943 as u32), v503);
															v957 = and_r(v942, v956);
															v958 = any(&v957);
															if v958 {
																'b194: {
																	v962 = ne64(v634, splat64(0u64 as u64));
																	v963 = and_r(v957, v962);
																	v964 = any(&v963);
																	if v964 {
																		{ let mut b = bits(&v963); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v971 = { let c0: R<2> = splat(v943 as u32); i8a597112160b13b9(cx, fp.wrapping_add(38912), v957[0], v957[1], a0[0], a0[1], a0[2], a0[3], v481[0], v481[1], c0[0], c0[1]) };
																	v972 = ceq_r(v971, R([vdupq_n_u32(0); 2]));
																	v973 = v972;
																	v974 = bic_r(v957, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = { let c0: R<2> = splat(v943 as u32); i8a597112160b13b9(cx, fp.wrapping_add(38912), v974[0], v974[1], a0[0], a0[1], a0[2], a0[3], v488[0], v488[1], c0[0], c0[1]) };
																		v978 = bsl_r(v974, v977, v972);
																		v981 = v978;
																		break 'b202;
																	} else {
																		v981 = v972;
																		break 'b202;
																	}
																}
																'b208: {
																	v982 = v981;
																	v983 = bic_r(v957, v982);
																	v984 = any(&v983);
																	if v984 {
																		v986 = { let c0: R<2> = splat(v943 as u32); ie633f72f7725879b(cx, fp.wrapping_add(38912), v983[0], v983[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], v481[0], v481[1], c0[0], c0[1], v52[0], v52[1]) };
																		v988 = bsl_r(v983, ceq_r(v986, R([vdupq_n_u32(0); 2])), v981);
																		v991 = v988;
																		break 'b208;
																	} else {
																		v991 = v981;
																		break 'b208;
																	}
																}
																'b214: {
																	v992 = v991;
																	v993 = bic_r(v957, v992);
																	v994 = any(&v993);
																	if v994 {
																		v996 = { let c0: R<2> = splat(v943 as u32); id8b9753c4d7f93e6(cx, fp.wrapping_add(38912), v993[0], v993[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], c0[0], c0[1], (-1i64 as i32)) };
																		v998 = bsl_r(v993, ceq_r(v996, R([vdupq_n_u32(0); 2])), v991);
																		v1001 = v998;
																		break 'b214;
																	} else {
																		v1001 = v991;
																		break 'b214;
																	}
																}
																'b222: {
																	v1002 = v1001;
																	v1003 = and_r(v957, v1002);
																	v1004 = bic_r(v957, v1003);
																	v1005 = bic_r(v1004, v944);
																	v1006 = any(&v1005);
																	if v1006 {
																		'b224: {
																			v1008 = { let c0: R<2> = splat(v943 as u32); i4e013daa58f87b17(cx, fp.wrapping_add(38912), v1005[0], v1005[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v42[0], v42[1], a5, c0[0], c0[1], v517[0], v517[1], v481[0], v481[1], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], v945[0], v945[1]) };
																			v1009 = bsl_r(v1005, v1008, v945);
																			if a2 {
																				v1019 = bsl_r(v1005, cgt_r(v1009, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																				v1022 = v1019;
																				break 'b224;
																			} else {
																				v1022 = splat(if a2 { u32::MAX } else { 0 });
																				break 'b224;
																			}
																		}
																		v1023 = v1022;
																		v1024 = and_r(v1005, v1023);
																		v1025 = bsl_r(v1024, v1009, v946);
																		v1026 = orr_r(v944, v1024);
																		(v1012, v1013, v1014) = (v1026, v1009, v1025);
																		break 'b222;
																	} else {
																		(v1012, v1013, v1014) = (v944, v945, v946);
																		break 'b222;
																	}
																}
																v1015 = bic_r(v957, v1012);
																v1016 = any(&v1015);
																if v1016 {
																	v1028 = v943.wrapping_add(1u32);
																	(v942, v943, v944, v945, v946) = (v1015, v1028, v1012, v1013, v1014);
																	continue 'l180;
																} else {
																	(v949, v950, v951) = (v1012, v1013, v1014);
																	break 'b188;
																}
															} else {
																(v949, v950, v951) = (v944, v945, v946);
																break 'b188;
															}
														} else {
															(v949, v950, v951) = (v944, v945, v946);
															break 'b188;
														}
													}
													v952 = bic_r(v804, v949);
													v953 = bsl_r(v952, v950, v951);
													v72 = v953;
													break 'b8;
												}
											} else {
												v72 = v803;
												break 'b8;
											}
										}
									} else {
										v72 = v752;
										break 'b8;
									}
								} else {
									v72 = v677;
									break 'b8;
								}
							}
						} else {
							v72 = v548;
							break 'b8;
						}
					} else {
						v72 = v468;
						break 'b8;
					}
				} else {
					v72 = v372;
					break 'b8;
				}
			} else {
				v72 = v105;
				break 'b8;
			}
		} else {
			v72 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v72;
}

/// `ix_entry`, called.
pub(super) unsafe extern "C" fn id982fe8725f92703(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32_o(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32_o(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `merge_encsum_items`'s chunk of every lane.
pub(super) unsafe fn id9cf49eecaeea575(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i0f4dc022f5e787c3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ch_pv_of`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id9dd02250d5674c7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v82: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v89: R<2>;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v123: u32;
	let mut v127: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v130: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v237: R<4>;
	let mut v241: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v249: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: u32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v251: R<2>;
	let mut v272: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v280: R<2>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v33 = i8147f2e086876b9f(cx, fp.wrapping_add(34304), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
		v35 = ceq_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v3, v35);
		v37 = bic_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v41 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), a2));
			v42 = add64(a0, splat64(176u64 as u64));
			v43 = lda_u32(v42, v37);
			v44 = { let c0: R<2> = splat(0u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(34304), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v43[0], v43[1], a2[0], a2[1], c0[0], c0[1]) };
			sta_u64(a4, v37, v44);
			v46 = add64(a4, splat64(8u64 as u64));
			v47 = lda_u32(v42, v37);
			v48 = { let c0: R<2> = splat(1u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(34304), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v47[0], v47[1], a2[0], a2[1], c0[0], c0[1]) };
			sta_u64(v46, v37, v48);
			v50 = add64(a4, splat64(16u64 as u64));
			v51 = lda_u32(v42, v37);
			v52 = { let c0: R<2> = splat(2u32 as u32); i5d86051d23bf3d2a(cx, fp.wrapping_add(34304), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], a2[0], a2[1], c0[0], c0[1]) };
			sta_u64(v50, v37, v52);
			sta_u32(add64(a4, splat64(24u64 as u64)), v37, a2);
			v56 = add64(a4, splat64(40u64 as u64));
			v60 = lda_u32_o(add64(a1, cat_w(add_r(v41, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v37);
			sta_u32(v56, v37, v60);
			v62 = add64(a4, splat64(36u64 as u64));
			v64 = lda_u32_o(add64(a1, splat64(584u64 as u64)), v37);
			v68 = lda_u32_o(add64(a1, cat_w(add_r(v41, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v37);
			sta_u32(v62, v37, add_r(v64, mul_r(splat(168u32 as u32), v68)));
			v72 = add64(a4, splat64(28u64 as u64));
			sta_u32(v72, v37, splat(0u32 as u32));
			v74 = add64(a4, splat64(32u64 as u64));
			sta_u32(v74, v37, splat(0u32 as u32));
			v79 = lda_u32_o(add64(a1, cat_w(add_r(v41, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v37);
			(v84, v85, v86) = (v37, 0u32, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v87 = any(&v84);
					if v87 {
						v96 = lda_u32(v56, v84);
						v98 = clt_r(splat(v85 as u32), v96);
						v99 = and_r(v84, v98);
						v100 = any(&v99);
						if v100 {
							v103 = lda_u32(v62, v99);
							v104 = 168u32.wrapping_mul(v85);
							v109 = lda_u32(add64(a1, cat_w(add_r(add_r(v103, splat(v104 as u32)), splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
							v110 = lda_u32(v62, v99);
							v115 = lda_u32(add64(a1, cat_w(add_r(add_r(v110, splat(v104 as u32)), splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v99);
							v118 = bsl_r(v99, add_r(v86, add_r(v109, v115)), v86);
							v119 = bic_r(v99, v36);
							v120 = any(&v119);
							if v120 {
								v123 = v85.wrapping_add(1u32);
								(v84, v85, v86) = (v119, v123, v118);
								continue 'l3;
							} else {
								v89 = v118;
								break 'b9;
							}
						} else {
							v89 = v86;
							break 'b9;
						}
					} else {
						v89 = v86;
						break 'b9;
					}
				}
				'b15: {
					v90 = sub_r(v79, v89);
					v92 = cge_r(a3, v90);
					v93 = and_r(v37, v92);
					v94 = any(&v93);
					if v94 {
						v127 = bsl_r(v93, sub_r(a3, v90), a3);
						(v132, v133, v134, v135) = (v93, 0u32, v127, v10);
						'l14: loop {
							v136 = any(&v132);
							if v136 {
								v138 = lda_u32(v56, v132);
								v140 = clt_r(splat(v133 as u32), v138);
								v141 = and_r(v132, v140);
								v142 = any(&v141);
								if v142 {
									'b27: {
										v145 = lda_u32(v62, v141);
										v147 = add_r(v145, splat(168u32.wrapping_mul(v133) as u32));
										v151 = lda_u32(add64(a1, cat_w(add_r(v147, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v141);
										v155 = lda_u32(add64(a1, cat_w(add_r(v147, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v141);
										v157 = clt_r(v134, v151);
										v158 = and_r(v141, v157);
										v159 = any(&v158);
										if v159 {
											sta_u32(v72, v158, splat(1u32 as u32));
											sta_u32(v74, v158, v147);
											v164 = orr_r(v135, v158);
											v167 = v164;
											break 'b27;
										} else {
											v167 = v135;
											break 'b27;
										}
									}
									'b35: {
										v168 = bic_r(v141, v167);
										v169 = bic_r(v168, v36);
										v170 = any(&v169);
										if v170 {
											'b37: {
												v172 = add_r(v151, v155);
												v174 = clt_r(v134, v172);
												v175 = and_r(v169, v174);
												v176 = any(&v175);
												if v176 {
													sta_u32(v72, v175, splat(2u32 as u32));
													sta_u32(v74, v175, v147);
													v188 = bsl_r(v175, sub_r(v134, v151), v134);
													v189 = orr_r(v167, v175);
													(v192, v193) = (v189, v188);
													break 'b37;
												} else {
													(v192, v193) = (v167, v134);
													break 'b37;
												}
											}
											v194 = bic_r(v169, v192);
											v195 = bic_r(v194, v36);
											v197 = bsl_r(v195, sub_r(v193, v172), v193);
											(v179, v180) = (v192, v197);
											break 'b35;
										} else {
											(v179, v180) = (v167, v134);
											break 'b35;
										}
									}
									v181 = bic_r(v141, v179);
									v182 = bic_r(v181, v36);
									v183 = any(&v182);
									if v183 {
										v199 = v133.wrapping_add(1u32);
										(v132, v133, v134, v135) = (v182, v199, v180, v179);
										continue 'l14;
									} else {
										v130 = v180;
										break 'b15;
									}
								} else {
									v130 = v134;
									break 'b15;
								}
							} else {
								v130 = v134;
								break 'b15;
							}
						}
					} else {
						v130 = a3;
						break 'b15;
					}
				}
				if v38 {
					'b26: {
						sta_u32(add64(a4, splat64(44u64 as u64)), v37, v130);
						v204 = add64(a4, splat64(48u64 as u64));
						v205 = lda_u32(v72, v37);
						v206 = ceq_r(v205, splat(2u32 as u32));
						v207 = v206;
						v208 = and_r(v37, v207);
						v209 = any(&v208);
						if v209 {
							v212 = lda_u32(v74, v208);
							v216 = lda_u32_o(add64(a1, cat_w(add_r(v212, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v208);
							v218 = bsl_r(v208, cne_r(v216, splat(0u32 as u32)), v206);
							v221 = v218;
							break 'b26;
						} else {
							v221 = v206;
							break 'b26;
						}
					}
					'b32: {
						v222 = v221;
						v223 = bic_r(v37, v222);
						sta_u32(v204, v37, bsl_r(v223, splat(0u32 as u32), splat(1u32 as u32)));
						v226 = fla((fp as u64).wrapping_add(8704), 384);
						v227 = lda_u64(a4, v37);
						v228 = lda_u64(v46, v37);
						v229 = fla((fp as u64).wrapping_add(20992), 384);
						v230 = (l64(a0)[first(&v37) & 7] as u64);
						v232 = eq64(a0, splat64(v230 as u64));
						v233 = bic_r(v37, v232);
						v234 = any(&v233);
						if v234 {
							ia34d198380504549(cx, fp.wrapping_add(34304), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v227[0], v227[1], v227[2], v227[3], v228[0], v228[1], v228[2], v228[3]);
							v237 = fla((fp as u64).wrapping_add(54272), 384);
							cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(54272), &v37, 384);
							break 'b32;
						} else {
							idd09f1fbc88207fa(cx, fp.wrapping_add(34304), v37[0], v37[1], v230, v227[0], v227[1], v227[2], v227[3], v228[0], v228[1], v228[2], v228[3]);
							v241 = fla((fp as u64).wrapping_add(54272), 384);
							cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(54272), &v37, 384);
							break 'b32;
						}
					}
					cpyb((fp as u64).wrapping_add(8704), (fp as u64).wrapping_add(20992), &v37, 384);
					v245 = i05f4473db8dbb2a9(cx, fp.wrapping_add(34304), v37[0], v37[1], v226[0], v226[1], v226[2], v226[3]);
					(v247, v248) = (v37, v245);
					'l36: loop {
						'b44: {
							v249 = any(&v247);
							if v249 {
								v254 = cne_r(v248, splat(4294967295u32 as u32));
								v255 = and_r(v247, v254);
								v256 = any(&v255);
								if v256 {
									'b47: {
										v259 = lda_u32(v72, v255);
										v260 = lda_u32(v74, v255);
										v261 = i768071f678d152a4(cx, fp.wrapping_add(34304), v255[0], v255[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v259[0], v259[1], v260[0], v260[1], v248[0], v248[1]);
										v262 = v261;
										v263 = and_r(v255, v262);
										v264 = lda_u32(v204, v263);
										v267 = and_r(v261, clt_r(v264, splat(64u32 as u32)));
										v268 = and_r(v255, v267);
										v269 = any(&v268);
										if v269 {
											v272 = lda_u32(v204, v268);
											sta_u32(v204, v268, add_r(v272, splat(1u32 as u32)));
											break 'b47;
										} else {
											break 'b47;
										}
									}
									v277 = bic_r(v255, v36);
									v278 = any(&v277);
									if v278 {
										v280 = i05f4473db8dbb2a9(cx, fp.wrapping_add(34304), v277[0], v277[1], v226[0], v226[1], v226[2], v226[3]);
										(v247, v248) = (v277, v280);
										continue 'l36;
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							} else {
								break 'b44;
							}
						}
						v251 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v82 = v251;
						break 'b4;
					}
				} else {
					v82 = splat(if false { u32::MAX } else { 0 });
					break 'b4;
				}
			}
		} else {
			v82 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v82;
}

/// `consolidate_place_items_inner`, called.
pub(super) unsafe extern "C" fn id9e39d4b8d5dad7e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ic3ab21bd622d499b(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `uglycl_gate_run`'s chunk of every lane.
pub(super) unsafe fn ida28c5c3d7d7c610(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ief98b88a9a7fdc7b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `runs_same`, called.
pub(super) unsafe extern "C" fn ida4a77474404053b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = i7a48aae16f2fc846(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a1[0], a1[1], v16);
				v20 = i1f8f171825f4db07(cx, fp.wrapping_add(2048), v15[0], v15[1], a0, a2, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `rel_create`, called.
pub(super) unsafe extern "C" fn ida4b08ad0eea634f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v98: R<4>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v53: R<4>;
	let mut v54: bool;
	let mut v38: R<2>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<2>;
	let mut v76: R<4>;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v93: R<2>;
	'b5: {
		v2 = k;
		v95 = fla((fp as u64).wrapping_add(0), 4);
		v96 = (fp as u64).wrapping_add(0);
		v98 = add64(v95, splat64(a3.wrapping_sub(v96) as u64));
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i9ce5389d0255dcc9(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				if v31 {
					if ((0u32 < v25)) {
						v37 = 0u32;
						'l9: loop {
							v38 = add_r(v26, splat(v37 as u32));
							{ let i = words2(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v61 = v37.wrapping_add(8u32);
								if v31 {
									if ((v61 < v25)) {
										v37 = v61;
										continue 'l9;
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
				} else {
					break 'b8;
				}
			}
			'b14: {
				v43 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v30, splat(a4 as u32));
				v47 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v30, splat(4294967295u32 as u32));
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v54 = (a5 == 4294967295u32);
				if v54 {
					v71 = 0u32;
					break 'b14;
				} else {
					v71 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v71 as u16)) as u32));
				v74 = add_r(v26, splat(32u32 as u32));
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 2])));
				if v54 {
					v80 = 0u32;
					break 'b21;
				} else {
					v80 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v74, 1, v30, splat(v80 as u32));
			v82 = add_r(v26, splat(40u32 as u32));
			v83 = add_r(v26, splat(256u32 as u32));
			v84 = i5dd4eedd05fe1272(cx, fp.wrapping_add(3584), v30[0], v30[1], a6);
			ie21ca290241e1cab(cx, fp.wrapping_add(3584), v30[0], v30[1], a0, v82[0], v82[1], v83[0], v83[1], a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			{ let c0: R<2> = add_r(v83, splat(a4.wrapping_mul(776u32) as u32)); ib7861de88d756511(cx, fp.wrapping_add(3584), v30[0], v30[1], a0, v89[0], v89[1], c0[0], c0[1], v86, 1u32, 6u32) };
			v93 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v35 = v93;
			break 'b5;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `made_text`, called.
pub(super) unsafe extern "C" fn ida6f79aeeeb37940(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v43: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	'b3: {
		v3 = k;
		v14 = 384u32.wrapping_add(16u32.wrapping_mul(a2));
		v18 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v14.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v43 = false;
			break 'b3;
		} else {
			v26 = 328u32.wrapping_add(v18);
			v27 = v26.wrapping_add(v22);
			v28 = (fp as u64).wrapping_add(3840);
			core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
			(((v28 as u64)) as *mut u64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(3848);
			(((v31 as u64)) as *mut u32).write_unaligned(v26);
			v33 = (fp as u64).wrapping_add(3852);
			(((v33 as u64)) as *mut u32).write_unaligned(v27);
			v35 = (fp as u64).wrapping_add(3856);
			(((v35 as u64)) as *mut u8).write_unaligned((false as u8));
			v37 = (fp as u64).wrapping_add(4608);
			core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 24);
			v39 = (fp as u64).wrapping_add(1792);
			core::ptr::copy((v37 as u64) as *const u8, (v39 as u64) as *mut u8, 24);
			core::ptr::copy((v39 as u64) as *const u8, (a3 as u64) as *mut u8, 24);
			v43 = true;
			break 'b3;
		}
	}
	return v43;
}

/// `wave_retract_scan`'s chunk of every lane.
pub(super) unsafe fn ida717ee52116cc46(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i49830b6428304b39(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `merge_places`'s chunk of every lane.
pub(super) unsafe fn idaa63dc4fd92c3d0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i2d0a9b0b6f9314a1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_bound`, called.
pub(super) unsafe extern "C" fn idaa9f43c95795574(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `src_item`, called.
pub(super) unsafe extern "C" fn idab6f66333d69554(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	'b3: {
		v2 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a2.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = fla((fp as u64).wrapping_add(7680), 80);
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((fp as u64).wrapping_add(10240), 80);
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i740b77c32bd88b59(cx, fp.wrapping_add(18944), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1]);
			v28 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			i95f3445836814b05(cx, fp.wrapping_add(18944), v2[0], v2[1], v21, v19[0], v19[1]);
			v32 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v2, 80);
	v37 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v45, v46, v47, v48, v49, v50, v51, v52) = (v2, v41, v39, a1, 0u32, v37, v8, v43);
	'l4: loop {
		'b9: {
			v53 = sub_r(v46, v47);
			v54 = i8fce8e98a657fe2b(cx, fp.wrapping_add(18944), v45[0], v45[1], v17[0], v17[1], v17[2], v17[3]);
			v55 = add_r(v53, v54);
			v56 = clt_r(v48, v55);
			v57 = v56;
			v58 = bic_r(v45, v57);
			v59 = v49.wrapping_add(1u32);
			v61 = lda_u32(add64(a0, splat64(204u64 as u64)), v58);
			v64 = orr_r(v56, ceq_r(splat(v59 as u32), v61));
			v65 = and_r(v45, v64);
			v66 = any(&v65);
			if v66 {
				'b10: {
					sta_u8(a3, v65, and_r(cge_r(v48, v53), splat(1)));
					v70 = cne_r(lda_u8(a3, v65), R([vdupq_n_u32(0); 2]));
					v71 = v70;
					v72 = and_r(v65, v71);
					v73 = bic_r(v65, v71);
					v74 = any(&v72);
					if v74 {
						v82 = lda_u32(add64(v50, splat64(8u64 as u64)), v72);
						v85 = { let c0: R<2> = sub_r(add_r(v82, v48), v53); let c1: R<2> = splat(1u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(20480), v72[0], v72[1], v50[0], v50[1], v50[2], v50[3], 0u32, c0[0], c0[1], c1[0], c1[1], 0u64) };
						v87 = lo::<2, 4>(v85);
						v90 = v87;
						break 'b10;
					} else {
						v90 = splat(v16 as u32);
						break 'b10;
					}
				}
				{ let v = bsl_r(v73, add_r(v47, v48), v90); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v94 = fla((fp as u64).wrapping_add(16384), 80);
				cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(7680), &v65, 80);
				v96 = orr_r(v51, v65);
				v77 = v96;
				break 'b9;
			} else {
				v77 = v51;
				break 'b9;
			}
		}
		'b15: {
			v78 = bic_r(v45, v77);
			v79 = any(&v78);
			if v79 {
				'b16: {
					v99 = bsl_r(v78, sub_r(v48, v55), v48);
					v100 = fla((fp as u64).wrapping_add(13568), 80);
					v101 = (l64(a0)[first(&v78) & 7] as u64);
					v103 = eq64(a0, splat64(v101 as u64));
					v104 = bic_r(v78, v103);
					v105 = any(&v104);
					if v105 {
						i740b77c32bd88b59(cx, fp.wrapping_add(18944), v78[0], v78[1], a0[0], a0[1], a0[2], a0[3], v52[0], v52[1]);
						v115 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					} else {
						i95f3445836814b05(cx, fp.wrapping_add(18944), v78[0], v78[1], v101, v52[0], v52[1]);
						v119 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					}
				}
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(13568), &v78, 80);
				v124 = ld_u64(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v130 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v131 = bsl_w(v78, v124, v50);
				v132 = bsl_r(v78, v126, v47);
				v133 = bsl_r(v78, v128, v46);
				v134 = bsl_r(v78, v130, v52);
				(v108, v109, v110, v111, v112) = (v133, v132, v99, v131, v134);
				break 'b15;
			} else {
				(v108, v109, v110, v111, v112) = (v46, v47, v48, v50, v52);
				break 'b15;
			}
		}
		if v79 {
			if v79 {
				(v45, v46, v47, v48, v49, v50, v51, v52) = (v78, v108, v109, v110, v59, v111, v77, v112);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

