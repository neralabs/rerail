//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie879672c60f35c56(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>, a5: bool) -> R<1> {
	let mut v3: R<1>;
	let mut v17: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v395: bool;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v481: R<1>;
	let mut v482: R<2>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v495: R<2>;
	let mut v496: u64;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v503: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v418: R<1>;
	let mut v525: R<2>;
	let mut v529: R<2>;
	let mut v504: R<2>;
	let mut v506: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v430: R<2>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: u64;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v242: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v562: R<2>;
	let mut v566: R<2>;
	let mut v634: R<2>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v451: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v645: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v577: bool;
	let mut v648: R<2>;
	let mut v649: u64;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v646: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v266: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v657: R<2>;
	let mut v661: R<2>;
	let mut v673: bool;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v694: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v303: R<2>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v325: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: bool;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v703: R<1>;
	let mut v705: R<1>;
	let mut v708: R<1>;
	let mut v762: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v769: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v777: R<2>;
	let mut v778: u64;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v786: R<2>;
	let mut v790: R<2>;
	let mut v798: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v813: bool;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v822: bool;
	let mut v942: R<1>;
	let mut v943: u32;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v745: R<1>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: u64;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v947: bool;
	let mut v835: R<2>;
	let mut v839: R<2>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v848: R<1>;
	let mut v849: u32;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v853: bool;
	let mut v968: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v874: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v877: R<1>;
	let mut v878: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: bool;
	let mut v986: R<1>;
	let mut v988: R<1>;
	let mut v991: R<1>;
	let mut v885: R<1>;
	let mut v887: R<1>;
	let mut v890: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v996: R<1>;
	let mut v998: R<1>;
	let mut v1001: R<1>;
	let mut v895: R<1>;
	let mut v897: R<1>;
	let mut v900: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: bool;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v1019: R<1>;
	let mut v1022: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1028: u32;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v928: R<1>;
	let mut v931: R<1>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v937: u32;
	'b3: {
		v3 = k;
		v17 = 0u32;
		v34 = add64(a0, splat64(184u64 as u64));
		v35 = lda_u64(v34, v3);
		v36 = add64(a0, splat64(176u64 as u64));
		v37 = lda_u64(v36, v3);
		v41 = lda_u32_o(add64(v37, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v42 = idebbd5fad8a1e61e(cx, fp.wrapping_add(38912), v3, v35, v41);
		if a5 {
			v44 = lda_u64(v36, v3);
			v48 = lda_u32_o(add64(v44, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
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
				v61 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v63 = lda_u32_o(add64(v59, v61), v56);
				v67 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
				v68 = and_r(v56, v67);
				v69 = any(&v68);
				if v69 {
					'b14: {
						v74 = lda_u64(v36, v68);
						v76 = lda_u32_o(add64(v74, v61), v68);
						v78 = and_r(R([{ let r = 0usize; vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
						v79 = add64(a0, splat64(192u64 as u64));
						v80 = lda_u64(v79, v68);
						v81 = lda_u64(v79, v68);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = lda_u32(v82, v68);
						v85 = lda_u32_o(add64(v81, splat64(324u64 as u64)), v68);
						v92 = lda_u32_o(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v94 = i9a4f1d9cdef57dc8(cx, fp.wrapping_add(38912), v68, a0, v42, v78, v92);
						v95 = lda_u64(v34, v68);
						v96 = add64(a0, splat64(208u64 as u64));
						v97 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(38912), v68, v95, v96, v42);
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
									v122 = ia46a7e257aa5921e(cx, fp.wrapping_add(38912), v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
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
						v135 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
						v136 = lda_u64(v34, v119);
						v143 = lda_u32_o(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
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
												i67f34db48a07113d(cx, fp.wrapping_add(48128), v161, a0, v143);
												v188 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											} else {
												i2323ea177c2f3b7b(cx, fp.wrapping_add(48128), v161, v180, v143);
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
								v168 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(38912), v150, v167, v96, v42);
								v169 = lda_u64(v36, v150);
								v171 = lda_u32_o(add64(v169, v61), v150);
								v174 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v171.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
								v175 = v174;
								v176 = and_r(v150, v175);
								v177 = any(&v176);
								if v177 {
									v199 = lda_u64(v79, v176);
									v200 = lda_u64(v79, v176);
									v201 = lda_u32(v82, v176);
									v203 = lda_u32_o(add64(v200, splat64(324u64 as u64)), v176);
									v210 = lda_u32_o(add64(v199, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v201), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v176);
									v213 = bsl_r(v176, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v210.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v174);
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
									i6334f82f4845caf6(cx, fp.wrapping_add(38912), v150, a0, a1, v42, v94);
									v226 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								} else {
									i34b3cc125a71e3fb(cx, fp.wrapping_add(38912), v150, v219, a1, v42, v94);
									v230 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25344), &v150, 384);
							i42139eed628bf154(cx, fp.wrapping_add(38912), v150, a0, v217, a1, v42, v168);
							v235 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(38912), v150, v217);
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
															v273 = i4181c2dd1e519455(cx, fp.wrapping_add(38912), v262, a0, v143, v238);
															v275 = bsl_r(v262, ceq_r(v273, R([vdupq_n_u32(0); 1])), v260);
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
													v281 = ida1618afb5182e6a(cx, fp.wrapping_add(49664), v270, a0, a1, v42, v94, v238, splat(4294967295u32 as u32));
													v283 = ceq_r(v281, R([vdupq_n_u32(0); 1]));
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
																v304 = i6e4056a375d8dde5(cx, fp.wrapping_add(38912), v299, a0, v303, v96, v42, v168, v94, v238, v216);
																v306 = bsl_r(v299, ceq_r(v304, R([vdupq_n_u32(0); 1])), v297);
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
															v317 = i44f4fc019d0296fd(cx, fp.wrapping_add(38912), v314, a0, a1, v238, splat((1i64 as i32) as u32), a3, a4, v240);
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
												v325 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(38912), v294, v217);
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
											v335 = ia46a7e257aa5921e(cx, fp.wrapping_add(38912), v330, a0, a1, v168, a2, a3, a4, v245);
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
					v345 = i06eb4fff08c6e271(cx, fp.wrapping_add(38912), v107, v343, v344, v42);
					v347 = cne_r(v345, splat(4294967295u32 as u32));
					v348 = and_r(v107, v347);
					v349 = any(&v348);
					if v349 {
						v352 = fla((fp as u64).wrapping_add(38912), 56);
						cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v348, 56);
						v354 = fla((fp as u64).wrapping_add(38920), 56);
						v355 = ld_u64(((fp as u64).wrapping_add(38920)) as *const u8, iota(0), 56);
						v360 = lda_u32_o(add64(v355, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v345)), R([vdupq_n_u32(0); 1]))), v348);
						v361 = i2173fd8670a20b58(cx, fp.wrapping_add(38912), v348, v344, v345);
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
							v386 = lda_u32_o(add64(v379, mul64(cat_w(add_r(v381, v345), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v367);
							v387 = i1a9b9e697edaab4d(cx, fp.wrapping_add(47104), v367, a0, v386);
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
												v410 = i7078b09201ec8cd3(cx, fp.wrapping_add(38912), v406, a0);
												v412 = ne64(v410, splat64(0u64 as u64));
												v413 = and_r(v406, v412);
												v414 = any(&v413);
												if v414 {
													{ let mut b = bits(&v413); if b != 0 { let a = l64(add64(v410, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v421 = id579c5117a990133(cx, fp.wrapping_add(38912), v406, a0, a1, v387, v391);
												v423 = ceq_r(v421, R([vdupq_n_u32(0); 1]));
												v424 = and_r(v406, v423);
												v425 = bic_r(v406, v424);
												v426 = bic_r(v425, v392);
												v427 = any(&v426);
												if v427 {
													v430 = lda_u64(add64(v387, splat64(600u64 as u64)), v426);
													v436 = lda_u32(add64(v387, add64(v430, mul64(splat64(4u64 as u64), cat_w(v391, R([vdupq_n_u32(0); 1]))))), v426);
													v437 = i44f4fc019d0296fd(cx, fp.wrapping_add(38912), v426, a0, a1, v391, v436, a3, a4, v393);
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
					v466 = ceq_r(orr_r(v458, ceq_r(v462, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v467 = and_r(v374, v466);
					v468 = bsl_r(v467, splat(0u32 as u32), v372);
					v469 = orr_r(v371, v467);
					v470 = bic_r(v374, v469);
					v471 = any(&v470);
					if v471 {
						'b54: {
							v474 = lda_u64(v34, v470);
							v475 = mul_r(splat(8u32 as u32), v42);
							v481 = lda_u32_o(add64(v474, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v470);
							v482 = lda_u64(v34, v470);
							v488 = lda_u32_o(add64(v482, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v470);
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
										i67f34db48a07113d(cx, fp.wrapping_add(48128), v491, a0, v481);
										v525 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									} else {
										i2323ea177c2f3b7b(cx, fp.wrapping_add(48128), v491, v496, v481);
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
							v510 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v506.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
							v511 = bic_r(v470, v510);
							v513 = bsl_r(v511, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v514 = i601e4051ebb31477(cx, fp.wrapping_add(38912), v470, a0);
							v515 = v513;
							v516 = i25fcabe879bd3b33(cx, fp.wrapping_add(38912), v470, v344, v515, v514);
							v517 = sub_r(R([vdupq_n_u32(0); 1]), v515);
							v518 = i25fcabe879bd3b33(cx, fp.wrapping_add(38912), v470, v344, v517, v514);
							v520 = ceq_r(v488, splat(4294967295u32 as u32));
							v521 = and_r(v470, v520);
							v522 = any(&v521);
							if v522 {
								v538 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 1])));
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
											ifc9b4e8348093155(cx, fp.wrapping_add(38912), v542, a0, v481);
											v562 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										} else {
											ib4b8c479ff553c5f(cx, fp.wrapping_add(38912), v542, v554, v481);
											v566 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25600), &v542, 384);
									v570 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(38912), v542, v552);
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
														v592 = ida1618afb5182e6a(cx, fp.wrapping_add(38912), v588, a0, a1, v42, v481, v573, v52);
														v593 = ceq_r(v592, R([vdupq_n_u32(0); 1]));
														v594 = v593;
														v595 = bic_r(v588, v594);
														v596 = any(&v595);
														if v596 {
															v599 = idcfac8c944e5b1c0(cx, fp.wrapping_add(38912), v595, a0, a1, v42, v573, (-1i64 as i32));
															v601 = bsl_r(v595, ceq_r(v599, R([vdupq_n_u32(0); 1])), v593);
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
																v611 = i524a9aa40f4d5569(cx, fp.wrapping_add(38912), v608, a0, a1, v42, a5, v573, v517, v481, a3, a4, v575);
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
														v631 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(38912), v618, v552);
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
								v634 = i7078b09201ec8cd3(cx, fp.wrapping_add(38912), v549, a0);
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
												i67f34db48a07113d(cx, fp.wrapping_add(48128), v641, a0, v488);
												v657 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											} else {
												i2323ea177c2f3b7b(cx, fp.wrapping_add(48128), v641, v649, v488);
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
													{ let mut b = bits(&v689); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v697 = i4181c2dd1e519455(cx, fp.wrapping_add(38912), v683, a0, v488, v669);
												v698 = ceq_r(v697, R([vdupq_n_u32(0); 1]));
												v699 = v698;
												v700 = bic_r(v683, v699);
												v701 = any(&v700);
												if v701 {
													v703 = ida1618afb5182e6a(cx, fp.wrapping_add(38912), v700, a0, a1, v42, v488, v669, v52);
													v705 = bsl_r(v700, ceq_r(v703, R([vdupq_n_u32(0); 1])), v698);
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
													v713 = idcfac8c944e5b1c0(cx, fp.wrapping_add(38912), v710, a0, a1, v42, v669, (1i64 as i32));
													v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 1])), v708);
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
														v725 = i524a9aa40f4d5569(cx, fp.wrapping_add(38912), v722, a0, a1, v42, a5, v669, v515, v488, a3, a4, v671);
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
									v750 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 1])));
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
																i67f34db48a07113d(cx, fp.wrapping_add(38912), v773, a0, v761);
																v786 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															} else {
																i2323ea177c2f3b7b(cx, fp.wrapping_add(38912), v773, v778, v761);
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
																			i67f34db48a07113d(cx, fp.wrapping_add(38912), v821, a0, v808);
																			v835 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		} else {
																			i2323ea177c2f3b7b(cx, fp.wrapping_add(38912), v821, v827, v808);
																			v839 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v821, 80);
																	v844 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v845 = bsl_r(v821, v844, v809);
																	v846 = i13888049e247ea3d(cx, fp.wrapping_add(38912), v821, v825);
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
																							{ let mut b = bits(&v869); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v877 = i111eac034e938bc6(cx, fp.wrapping_add(38912), v863, a0, v825, splat(v849 as u32));
																						v878 = ceq_r(v877, splat(4294967295u32 as u32));
																						v880 = orr_r(v878, cge_r(v877, v503));
																						v881 = v880;
																						v882 = bic_r(v863, v881);
																						v883 = any(&v882);
																						if v883 {
																							v885 = i4181c2dd1e519455(cx, fp.wrapping_add(38912), v882, a0, v845, v877);
																							v887 = bsl_r(v882, ceq_r(v885, R([vdupq_n_u32(0); 1])), v880);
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
																							v895 = ida1618afb5182e6a(cx, fp.wrapping_add(38912), v892, a0, a1, v42, v481, v877, v52);
																							v897 = bsl_r(v892, ceq_r(v895, R([vdupq_n_u32(0); 1])), v890);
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
																							v905 = idcfac8c944e5b1c0(cx, fp.wrapping_add(38912), v902, a0, a1, v42, v877, (-1i64 as i32));
																							v907 = bsl_r(v902, ceq_r(v905, R([vdupq_n_u32(0); 1])), v900);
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
																								v917 = i524a9aa40f4d5569(cx, fp.wrapping_add(38912), v914, a0, a1, v42, a5, v877, v517, v481, a3, a4, v851);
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
																		{ let mut b = bits(&v963); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v971 = i4181c2dd1e519455(cx, fp.wrapping_add(38912), v957, a0, v481, splat(v943 as u32));
																	v972 = ceq_r(v971, R([vdupq_n_u32(0); 1]));
																	v973 = v972;
																	v974 = bic_r(v957, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = i4181c2dd1e519455(cx, fp.wrapping_add(38912), v974, a0, v488, splat(v943 as u32));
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
																		v986 = ida1618afb5182e6a(cx, fp.wrapping_add(38912), v983, a0, a1, v42, v481, splat(v943 as u32), v52);
																		v988 = bsl_r(v983, ceq_r(v986, R([vdupq_n_u32(0); 1])), v981);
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
																		v996 = idcfac8c944e5b1c0(cx, fp.wrapping_add(38912), v993, a0, a1, v42, splat(v943 as u32), (-1i64 as i32));
																		v998 = bsl_r(v993, ceq_r(v996, R([vdupq_n_u32(0); 1])), v991);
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
																			v1008 = i524a9aa40f4d5569(cx, fp.wrapping_add(38912), v1005, a0, a1, v42, a5, splat(v943 as u32), v517, v481, a3, a4, v945);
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

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie89c73b7ddb9b59c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v63: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: u32;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i628f59762b6af472(cx, fp.wrapping_add(11776), v1, a1, v28, a11);
		v30 = ia4f8ead1515002e4(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = i73febd2a303ef46e(cx, fp.wrapping_add(12800), v33, a1, v29);
			v41 = v40;
			v42 = bic_r(v33, v41);
			v44 = sub_r(v39, bsl_r(v42, splat(0u32 as u32), splat(1u32 as u32)));
			v45 = add_r(a8, splat(8u32 as u32));
			v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v45), 1);
			v49 = i73febd2a303ef46e(cx, fp.wrapping_add(12800), v33, a1, a8);
			v50 = v49;
			v51 = bic_r(v33, v50);
			v55 = bsl_r(v33, ceq_r(v44, sub_r(v48, bsl_r(v51, splat(0u32 as u32), splat(1u32 as u32)))), v31);
			(v58, v59, v60) = (v1, 0u32, v55);
			break 'b3;
		} else {
			(v58, v59, v60) = (v1, 0u32, v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v61 = any(&v58);
			if v61 {
				v65 = add_r(a8, splat(8u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v58, v65), 1);
				v69 = i73febd2a303ef46e(cx, fp.wrapping_add(12800), v58, a1, a8);
				v70 = v69;
				v71 = bic_r(v58, v70);
				v76 = and_r(clt_r(splat(v59 as u32), sub_r(v68, bsl_r(v71, splat(0u32 as u32), splat(1u32 as u32)))), v60);
				v77 = and_r(v58, v76);
				v78 = any(&v77);
				if v78 {
					v81 = i2523a19d0d84501e(cx, fp.wrapping_add(11776), v77, a0, a1, a2, a3, a4, a5, a6, a7, a8, v59);
					v82 = i2523a19d0d84501e(cx, fp.wrapping_add(11776), v77, a0, a1, a2, a3, a4, a5, a6, a10, v29, v59);
					v84 = bsl_r(v77, eq64(v81, v82), v60);
					if v78 {
						v87 = v59.wrapping_add(1u32);
						(v58, v59, v60) = (v77, v87, v84);
						continue 'l3;
					} else {
						v63 = v84;
						break 'b8;
					}
				} else {
					v63 = v60;
					break 'b8;
				}
			} else {
				v63 = v60;
				break 'b8;
			}
		}
		return v63;
	}
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8c3d8e93592a067(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i3da52405010071fc(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8d1d578c333d585(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i84c6da0832910b1d(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8da5dcc475e1c7d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v9: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v114: R<1>;
	let mut v111: u32;
	let mut v112: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: u32;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v128: R<1>;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v164: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v171: R<1>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v172: u32;
	let mut v190: R<1>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v249: R<2>;
	let mut v291: R<1>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v256: u32;
	let mut v264: u32;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v270: u64;
	let mut v304: u32;
	let mut v281: u32;
	v9 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(8704);
	v63 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(30208), v9);
	v65 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v9, a29);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v9, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v88 = a29.wrapping_sub(v72);
			v90 = ceq_r(a30, splat(0u32 as u32));
			v91 = and_r(v9, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v94 = a27.wrapping_add(0u64);
					v99 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v100 = (v88 >= v99);
					if v100 {
						v114 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v111 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v112 = (v111 != 0u32);
							if v112 {
								v127 = splat(if v112 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v123 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v125 = bsl_r(v91, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
								v127 = v125;
								break 'b13;
							}
						}
						v128 = bsl_r(v91, v127, splat(if v100 { u32::MAX } else { 0 }));
						v114 = v128;
						break 'b8;
					}
				}
				v115 = v114;
				v116 = bic_r(v91, v115);
				v118 = (words1(bsl_r(v116, splat(0u32 as u32), splat(1u32 as u32)))[first(&v91) & 7] as u32);
				(((v94 as u64)) as *mut u32).write_unaligned(v118);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v105 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v106 = (v105 != 0u32);
		if v106 {
			return ;
		} else {
			'b16: {
				v131 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v79 as u64) as *const u8, (v131 as u64) as *mut u8, 144);
				v133 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v62 as u64) as *const u8, (v133 as u64) as *mut u8, 176);
				v136 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = i3da52405010071fc(cx, fp.wrapping_add(36864), v9, v133, v136);
				v138 = (((v79 as u64)) as *const u64).read_unaligned();
				v140 = v137.wrapping_add(((v138 as u64)));
				v142 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i3da52405010071fc(cx, fp.wrapping_add(30208), v9, v62, v142);
				v145 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = i3da52405010071fc(cx, fp.wrapping_add(30208), v9, v62, v145);
				v148 = (((v140.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v150 = (((v140.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v148 < v150)) {
					v155 = v148;
					break 'b16;
				} else {
					v155 = v150;
					break 'b16;
				}
			}
			'b19: {
				v157 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v159 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v157 < v159)) {
					v164 = v157;
					break 'b19;
				} else {
					v164 = v159;
					break 'b19;
				}
			}
			(v166, v167, v168) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v169 = any(&v166);
					if v169 {
						v175 = clt_r(v167, splat(v155 as u32));
						v176 = and_r(v166, v175);
						v177 = any(&v176);
						if v177 {
							v180 = (fp as u64).wrapping_add(21000);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = icac2c7f78e846ac9(cx, fp.wrapping_add(30208), v176, v62, v143, v146, splat(v164 as u32), v181, v167);
							v183 = v182;
							v184 = bic_r(v176, v183);
							v187 = bsl_r(v176, add_r(v168, bsl_r(v184, splat(0u32 as u32), splat(1u32 as u32))), v168);
							if v177 {
								v190 = add_r(v167, splat(a31 as u32));
								(v166, v167, v168) = (v176, v190, v187);
								continue 'l20;
							} else {
								v171 = v187;
								break 'b25;
							}
						} else {
							v171 = v168;
							break 'b25;
						}
					} else {
						v171 = v168;
						break 'b25;
					}
				}
				'b30: {
					v172 = i8e40625a592b06d0(cx, fp.wrapping_add(30208), v9, v171, a30, a31, a27);
					if v92 {
						v193 = a28.wrapping_add(0u64);
						v194 = i09417a667a5ff2c7(cx, fp.wrapping_add(30208), v91, v146, v172);
						(((v193 as u64)) as *mut u32).write_unaligned(v194);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v200 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v155)) {
					(v203, v204) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v205 = add_r(splat(v203 as u32), a30);
							v206 = clt_r(v205, splat(v155 as u32));
							v207 = v206;
							v208 = and_r(v9, v207);
							v209 = any(&v208);
							if v209 {
								v213 = (fp as u64).wrapping_add(21000);
								v214 = (((v213 as u64)) as *const u32).read_unaligned();
								v215 = ifced71689f43d532(cx, fp.wrapping_add(30208), v208, v62, v143, v146, v164, v214, v205);
								v216 = bsl_r(v208, v215, v206);
								v219 = v216;
								break 'b36;
							} else {
								v219 = v206;
								break 'b36;
							}
						}
						'b41: {
							v220 = v219;
							v221 = bic_r(v9, v220);
							v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
							v223 = fla((fp as u64).wrapping_add(28416), 8);
							v224 = fla((fp as u64).wrapping_add(28672), 8);
							i75b5a0e5c2315c4b(cx, fp.wrapping_add(30208), v9, v222, a30, a31, a27);
							v226 = fla((fp as u64).wrapping_add(33280), 8);
							cpyb((fp as u64).wrapping_add(28672), (fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(28672), &v9, 8);
							v229 = cne_r(v222, splat(0u32 as u32));
							v232 = and_r(v229, splat(if ((v200 != 4294967295u32)) { u32::MAX } else { 0 }));
							v233 = and_r(v9, v232);
							v234 = any(&v233);
							if v234 {
								'b43: {
									v236 = add_r(splat(v200 as u32), v204);
									v237 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v238 = add_r(v236, v237);
									if v234 {
										v242 = 0u32;
										'l42: loop {
											v244 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205));
											v245 = 8u32.wrapping_mul(v242);
											v246 = add_r(v244, splat(v245 as u32));
											v249 = ld_u64((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v233, v246), 1);
											ifd683aac22982285(cx, fp.wrapping_add(30208), v233, v146, v238, splat(v242 as u32), v249);
											if v234 {
												v256 = v242.wrapping_add(1u32);
												if v234 {
													if ((v256 < 4u32)) {
														v242 = v256;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v234 {
										v264 = 0u32;
										'l53: loop {
											v265 = 4u32.wrapping_add(v264);
											v266 = i15b604dd42a5bc1a(cx, fp.wrapping_add(30208), v233, v140, v205, v264);
											ifd683aac22982285(cx, fp.wrapping_add(30208), v233, v146, v238, splat(v265 as u32), v266);
											if v234 {
												v281 = v264.wrapping_add(1u32);
												if v234 {
													if ((v281 < 3u32)) {
														v264 = v281;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v270 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(v146 as u64), add64(splat64(v270 as u64), mul64(splat64(4u64 as u64), cat_w(v238, R([vdupq_n_u32(0); 1]))))), v233, splat((1i64 as i32) as u32));
								i3ced287e42d18436(cx, fp.wrapping_add(31744), v233, v146, v238, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v209 {
								v291 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205)), splat(32u32 as u32));
								v293 = add64(splat64(v143 as u64), cat_w(v291, R([vdupq_n_u32(0); 1])));
								v294 = bic_r(v208, v232);
								{ let i = words1(v291); stj_u32(v208, bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v299 = fla((fp as u64).wrapping_add(28420), 8);
						v300 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v301 = add_r(v204, v300);
						v302 = any(&v9);
						if v302 {
							v304 = v203.wrapping_add(a31);
							if v302 {
								if ((v304 < v155)) {
									(v203, v204) = (v304, v301);
									continue 'l33;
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
		}
	}
}

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie8f252b0663292ee(cx: Cx) {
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
	i4729b8f4bc513952(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie915af2978565e6c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie92f858d1b1788ab(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = idacf338178d3aa1e(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94dec17f6b7d845(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = ceq_r(a2, splat(0u32 as u32));
		v18 = orr_r(v15, ceq_r(a2, splat(4u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v19, v25), 1);
			(v31, v32) = (v19, v28);
			break 'b3;
		} else {
			(v31, v32) = (v6, splat(v11 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v0, v31);
		v34 = any(&v33);
		if v34 {
			'b9: {
				v37 = ceq_r(a2, splat(1u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
					v50 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v32);
					v52 = orr_r(v31, v38);
					(v55, v56) = (v52, v51);
					break 'b9;
				} else {
					(v55, v56) = (v31, v32);
					break 'b9;
				}
			}
			v57 = bic_r(v33, v55);
			v58 = any(&v57);
			if v58 {
				'b14: {
					v61 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v62 = and_r(v57, v61);
					v63 = bic_r(v57, v61);
					v64 = any(&v62);
					if v64 {
						v70 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
						v73 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v62, v70), 1);
						v76 = v73;
						break 'b14;
					} else {
						v76 = splat(v11 as u32);
						break 'b14;
					}
				}
				'b17: {
					v77 = any(&v63);
					if v77 {
						v82 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v85 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v82), 1);
						v86 = bsl_r(v63, v85, v76);
						v89 = v86;
						break 'b17;
					} else {
						v89 = v76;
						break 'b17;
					}
				}
				v90 = bsl_r(v57, v89, v56);
				v42 = v90;
				break 'b8;
			} else {
				v42 = v56;
				break 'b8;
			}
		} else {
			v42 = v32;
			break 'b8;
		}
	}
	return v42;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie95abbac7569a7f0(cx: Cx) {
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
	i07376f7afe50ff0c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9ca6ba3cf6d6e78(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
						v71 = orr_r(v66, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))) }]));
					v92 = orr_r(v87, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
					v97 = orr_r(v92, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9f36804e861ad1e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v39 = fla((fp as u64).wrapping_add(0), 4);
	v40 = (fp as u64).wrapping_add(0);
	v42 = add64(v39, splat64(a0.wrapping_sub(v40) as u64));
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i97f59914c799b9c4(cx, fp.wrapping_add(3584), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9f8c655f916d29a(cx: Cx) {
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
	i6670b89240633791(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

