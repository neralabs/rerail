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
pub(super) unsafe fn id9ed9630cab44565(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>, a5: bool) -> R<1> {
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
		v42 = ic9a7e615e60473cf(cx, fp.wrapping_add(38912), v3, v35, v41);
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
						v94 = i24059c2d64deb6b7(cx, fp.wrapping_add(38912), v68, a0, v42, v78, v92);
						v95 = lda_u64(v34, v68);
						v96 = add64(a0, splat64(208u64 as u64));
						v97 = i92fb7283ebae96bd(cx, fp.wrapping_add(38912), v68, v95, v96, v42);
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
									v122 = iaec41b359b2dfb73(cx, fp.wrapping_add(38912), v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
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
											v180 = (l64(a0)[first(&v161) & 15] as u64);
											v182 = eq64(a0, splat64(v180 as u64));
											v183 = bic_r(v161, v182);
											v184 = any(&v183);
											if v184 {
												i190f618913fd0243(cx, fp.wrapping_add(48128), v161, a0, v143);
												v188 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											} else {
												i4a01fd341d1b4231(cx, fp.wrapping_add(48128), v161, v180, v143);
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
								v168 = i92fb7283ebae96bd(cx, fp.wrapping_add(38912), v150, v167, v96, v42);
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
								v219 = (l64(a0)[first(&v150) & 15] as u64);
								v221 = eq64(a0, splat64(v219 as u64));
								v222 = bic_r(v150, v221);
								v223 = any(&v222);
								if v223 {
									id4ea76c0351a1214(cx, fp.wrapping_add(38912), v150, a0, a1, v42, v94);
									v226 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								} else {
									i33e885a97650e974(cx, fp.wrapping_add(38912), v150, v219, a1, v42, v94);
									v230 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25344), &v150, 384);
							i0844a5145ec2eab9(cx, fp.wrapping_add(38912), v150, a0, v217, a1, v42, v168);
							v235 = ie3d6360d3941fab9(cx, fp.wrapping_add(38912), v150, v217);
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
															v273 = i0b7a783829ef1d29(cx, fp.wrapping_add(38912), v262, a0, v143, v238);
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
													v281 = ide67f2019b918f6a(cx, fp.wrapping_add(49664), v270, a0, a1, v42, v94, v238, splat(4294967295u32 as u32));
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
																v304 = i60069e3c97376d7f(cx, fp.wrapping_add(38912), v299, a0, v303, v96, v42, v168, v94, v238, v216);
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
															v317 = i36652f760ca8c752(cx, fp.wrapping_add(38912), v314, a0, a1, v238, splat((1i64 as i32) as u32), a3, a4, v240);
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
												v325 = ie3d6360d3941fab9(cx, fp.wrapping_add(38912), v294, v217);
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
											v335 = iaec41b359b2dfb73(cx, fp.wrapping_add(38912), v330, a0, a1, v168, a2, a3, a4, v245);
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
					v345 = id8b1a8ca46ccb34e(cx, fp.wrapping_add(38912), v107, v343, v344, v42);
					v347 = cne_r(v345, splat(4294967295u32 as u32));
					v348 = and_r(v107, v347);
					v349 = any(&v348);
					if v349 {
						v352 = fla((fp as u64).wrapping_add(38912), 56);
						cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v348, 56);
						v354 = fla((fp as u64).wrapping_add(38920), 56);
						v355 = ld_u64(((fp as u64).wrapping_add(38920)) as *const u8, iota(0), 56);
						v360 = lda_u32_o(add64(v355, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v345)), R([vdupq_n_u32(0); 1]))), v348);
						v361 = ib5fb9ede14fc3752(cx, fp.wrapping_add(38912), v348, v344, v345);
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
							v387 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(47104), v367, a0, v386);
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
												v410 = i01e04e347b5ca260(cx, fp.wrapping_add(38912), v406, a0);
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
												v421 = i78c00de90a96d602(cx, fp.wrapping_add(38912), v406, a0, a1, v387, v391);
												v423 = ceq_r(v421, R([vdupq_n_u32(0); 1]));
												v424 = and_r(v406, v423);
												v425 = bic_r(v406, v424);
												v426 = bic_r(v425, v392);
												v427 = any(&v426);
												if v427 {
													v430 = lda_u64(add64(v387, splat64(600u64 as u64)), v426);
													v436 = lda_u32(add64(v387, add64(v430, mul64(splat64(4u64 as u64), cat_w(v391, R([vdupq_n_u32(0); 1]))))), v426);
													v437 = i36652f760ca8c752(cx, fp.wrapping_add(38912), v426, a0, a1, v391, v436, a3, a4, v393);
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
									v496 = (l64(a0)[first(&v491) & 15] as u64);
									v498 = eq64(a0, splat64(v496 as u64));
									v499 = bic_r(v491, v498);
									v500 = any(&v499);
									if v500 {
										i190f618913fd0243(cx, fp.wrapping_add(48128), v491, a0, v481);
										v525 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									} else {
										i4a01fd341d1b4231(cx, fp.wrapping_add(48128), v491, v496, v481);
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
							v514 = i2122446fdbbd2823(cx, fp.wrapping_add(38912), v470, a0);
							v515 = v513;
							v516 = i97ab522f3ca61eed(cx, fp.wrapping_add(38912), v470, v344, v515, v514);
							v517 = sub_r(R([vdupq_n_u32(0); 1]), v515);
							v518 = i97ab522f3ca61eed(cx, fp.wrapping_add(38912), v470, v344, v517, v514);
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
										v554 = (l64(a0)[first(&v542) & 15] as u64);
										v556 = eq64(a0, splat64(v554 as u64));
										v557 = bic_r(v542, v556);
										v558 = any(&v557);
										if v558 {
											ie5ef9dc081695975(cx, fp.wrapping_add(38912), v542, a0, v481);
											v562 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										} else {
											i7cf265f09f9c6356(cx, fp.wrapping_add(38912), v542, v554, v481);
											v566 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25600), &v542, 384);
									v570 = ie3d6360d3941fab9(cx, fp.wrapping_add(38912), v542, v552);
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
														v592 = ide67f2019b918f6a(cx, fp.wrapping_add(38912), v588, a0, a1, v42, v481, v573, v52);
														v593 = ceq_r(v592, R([vdupq_n_u32(0); 1]));
														v594 = v593;
														v595 = bic_r(v588, v594);
														v596 = any(&v595);
														if v596 {
															v599 = if4a7613cbc823292(cx, fp.wrapping_add(38912), v595, a0, a1, v42, v573, (-1i64 as i32));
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
																v611 = if56de1b77c78cb33(cx, fp.wrapping_add(38912), v608, a0, a1, v42, a5, v573, v517, v481, a3, a4, v575);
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
														v631 = ie3d6360d3941fab9(cx, fp.wrapping_add(38912), v618, v552);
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
								v634 = i01e04e347b5ca260(cx, fp.wrapping_add(38912), v549, a0);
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
											v649 = (l64(a0)[first(&v641) & 15] as u64);
											v651 = eq64(a0, splat64(v649 as u64));
											v652 = bic_r(v641, v651);
											v653 = any(&v652);
											if v653 {
												i190f618913fd0243(cx, fp.wrapping_add(48128), v641, a0, v488);
												v657 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											} else {
												i4a01fd341d1b4231(cx, fp.wrapping_add(48128), v641, v649, v488);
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
												v697 = i0b7a783829ef1d29(cx, fp.wrapping_add(38912), v683, a0, v488, v669);
												v698 = ceq_r(v697, R([vdupq_n_u32(0); 1]));
												v699 = v698;
												v700 = bic_r(v683, v699);
												v701 = any(&v700);
												if v701 {
													v703 = ide67f2019b918f6a(cx, fp.wrapping_add(38912), v700, a0, a1, v42, v488, v669, v52);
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
													v713 = if4a7613cbc823292(cx, fp.wrapping_add(38912), v710, a0, a1, v42, v669, (1i64 as i32));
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
														v725 = if56de1b77c78cb33(cx, fp.wrapping_add(38912), v722, a0, a1, v42, a5, v669, v515, v488, a3, a4, v671);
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
															v778 = (l64(a0)[first(&v773) & 15] as u64);
															v780 = eq64(a0, splat64(v778 as u64));
															v781 = bic_r(v773, v780);
															v782 = any(&v781);
															if v782 {
																i190f618913fd0243(cx, fp.wrapping_add(38912), v773, a0, v761);
																v786 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															} else {
																i4a01fd341d1b4231(cx, fp.wrapping_add(38912), v773, v778, v761);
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
																		v827 = (l64(a0)[first(&v821) & 15] as u64);
																		v829 = eq64(a0, splat64(v827 as u64));
																		v830 = bic_r(v821, v829);
																		v831 = any(&v830);
																		if v831 {
																			i190f618913fd0243(cx, fp.wrapping_add(38912), v821, a0, v808);
																			v835 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		} else {
																			i4a01fd341d1b4231(cx, fp.wrapping_add(38912), v821, v827, v808);
																			v839 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v821, 80);
																	v844 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v845 = bsl_r(v821, v844, v809);
																	v846 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(38912), v821, v825);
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
																						v877 = i1493dd37632b4de6(cx, fp.wrapping_add(38912), v863, a0, v825, splat(v849 as u32));
																						v878 = ceq_r(v877, splat(4294967295u32 as u32));
																						v880 = orr_r(v878, cge_r(v877, v503));
																						v881 = v880;
																						v882 = bic_r(v863, v881);
																						v883 = any(&v882);
																						if v883 {
																							v885 = i0b7a783829ef1d29(cx, fp.wrapping_add(38912), v882, a0, v845, v877);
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
																							v895 = ide67f2019b918f6a(cx, fp.wrapping_add(38912), v892, a0, a1, v42, v481, v877, v52);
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
																							v905 = if4a7613cbc823292(cx, fp.wrapping_add(38912), v902, a0, a1, v42, v877, (-1i64 as i32));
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
																								v917 = if56de1b77c78cb33(cx, fp.wrapping_add(38912), v914, a0, a1, v42, a5, v877, v517, v481, a3, a4, v851);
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
																	v971 = i0b7a783829ef1d29(cx, fp.wrapping_add(38912), v957, a0, v481, splat(v943 as u32));
																	v972 = ceq_r(v971, R([vdupq_n_u32(0); 1]));
																	v973 = v972;
																	v974 = bic_r(v957, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = i0b7a783829ef1d29(cx, fp.wrapping_add(38912), v974, a0, v488, splat(v943 as u32));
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
																		v986 = ide67f2019b918f6a(cx, fp.wrapping_add(38912), v983, a0, a1, v42, v481, splat(v943 as u32), v52);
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
																		v996 = if4a7613cbc823292(cx, fp.wrapping_add(38912), v993, a0, a1, v42, splat(v943 as u32), (-1i64 as i32));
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
																			v1008 = if56de1b77c78cb33(cx, fp.wrapping_add(38912), v1005, a0, a1, v42, a5, splat(v943 as u32), v517, v481, a3, a4, v945);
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

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida6338eca88893f0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v16 = (l64(a0)[first(&v1) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1) & 15] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a2)[first(&v1) & 15] as u64);
		v27 = eq64(a2, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v36 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v41 = lda_u32(add64(a1, splat64((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = cat_w(v41, R([vdupq_n_u32(0); 1]));
			v43 = ne64(v42, splat64(0u64 as u64));
			v44 = cat_w(v36, R([vdupq_n_u32(0); 1]));
			v50 = and_r(v43, lt64(v42, add64(add64(v44, cat_w(a3, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64))));
			v51 = and_r(v1, v50);
			v52 = bic_r(v1, v51);
			v53 = any(&v52);
			if v53 {
				v59 = iff8aaf5e1644254b(cx, fp.wrapping_add(2560), v52, a0, v36, a3, 1u32);
				v60 = lo::<1, 2>(v59);
				v65 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v52);
				v67 = clt_r(v60, v65);
				v68 = and_r(v52, v67);
				v69 = bsl_r(v68, v60, splat(0u32 as u32));
				v70 = orr_r(v51, v68);
				v71 = bic_r(v52, v70);
				v72 = any(&v71);
				if v72 {
					v75 = sub_r(v60, v65);
					v80 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v71);
					v82 = add_r(v65, mul_r(v75, v80));
					(v85, v86, v87) = (v71, v71, splat(v12 as u32));
					'l8: loop {
						v88 = any(&v85);
						if v88 {
							v90 = iota(cx.lid0 % 32);
							v91 = (words1(v90)[first(&v85) & 15] as u32);
							v93 = ceq_r(v90, splat(v91 as u32));
							v94 = and_r(v85, v93);
							v95 = (l64(a0)[first(&v94) & 15] as u64);
							v96 = (l64(a1)[first(&v94) & 15] as u64);
							v97 = (l64(a2)[first(&v94) & 15] as u64);
							v98 = (words1(a3)[first(&v94) & 15] as u32);
							v99 = if32dfa16fe6c2748(cx, fp.wrapping_add(2560), v94, v95, v96, v97, 0u32, v98);
							v100 = bsl_r(v94, splat(v99 as u32), v87);
							v101 = bic_r(v85, v94);
							(v85, v86, v87) = (v101, v94, v100);
							continue 'l8;
						} else {
							v104 = bsl_r(v71, add_r(v82, v87), v69);
							v57 = v104;
							break 'b5;
						}
					}
				} else {
					v57 = v69;
					break 'b5;
				}
			} else {
				v57 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v55 = if9b68106de3a6402(cx, fp.wrapping_add(0), v1, v16, v20, v25, a3);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida93cadd7f086ab6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v21: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v55: u32;
	let mut v59: u64;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v73: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v69: bool;
	let mut v87: u32;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v167: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v172: u32;
	let mut v176: u32;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v246: R<1>;
	let mut v249: u64;
	let mut v256: u64;
	let mut v254: u64;
	let mut v258: R<2>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = 0u64;
		v31 = 4u32.wrapping_mul(a3);
		v37 = (((a1.wrapping_add((((44u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add((((60u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v44 = R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]);
		v45 = mul_r(v44, splat(4u32 as u32));
		v46 = i39d6aae5bdb6e912(cx, fp.wrapping_add(10240), v6, a0, v43, v45, 4u32);
		v47 = lo::<1, 2>(v46);
		v49 = i39d6aae5bdb6e912(cx, fp.wrapping_add(10240), v6, a0, v43, add_r(v45, splat(4u32 as u32)), 4u32);
		v50 = lo::<1, 2>(v49);
		v55 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v55 != 0u32)) {
			v59 = ((v37 as u64)).wrapping_add(8u64);
			if ((v59 > ((v55 as u64)))) {
				(v64, v65, v66, v67, v68) = (v13, 0u64, v6, v47, v50);
				break 'b5;
			} else {
				v73 = v55.wrapping_sub(v37).wrapping_sub(8u32);
				v75 = clt_r(v50, splat(v73 as u32));
				v76 = bic_r(v6, v75);
				v77 = bsl_r(v76, splat(v73 as u32), v50);
				v79 = clt_r(v47, v77);
				v80 = bic_r(v6, v79);
				v81 = bsl_r(v80, v77, v47);
				(v64, v65, v66, v67, v68) = (v6, v23, v13, v81, v77);
				break 'b5;
			}
		} else {
			(v64, v65, v66, v67, v68) = (v6, v23, v13, v47, v50);
			break 'b5;
		}
	}
	'b10: {
		v69 = any(&v64);
		if v69 {
			'b11: {
				v87 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v90 = (((v87 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v92 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v94 = lt64(v92, splat64(v90 as u64));
				v95 = and_r(v64, v94);
				v96 = bic_r(v64, v94);
				v97 = any(&v95);
				if v97 {
					v102 = sub64(splat64(v90 as u64), v92);
					v104 = lt64(splat64(4u64 as u64), v102);
					v105 = bic_r(v95, v104);
					v107 = lo::<1, 2>(bsl_w(v105, v102, splat64(4u64 as u64)));
					v110 = v107;
					break 'b11;
				} else {
					v110 = splat(v21 as u32);
					break 'b11;
				}
			}
			v111 = bsl_r(v96, splat(0u32 as u32), v110);
			v113 = ceq_r(v111, splat(0u32 as u32));
			v114 = and_r(v64, v113);
			v115 = bsl_w(v114, splat64(0u64 as u64), splat64(v65 as u64));
			v116 = orr_r(v66, v114);
			v117 = bic_r(v64, v116);
			v118 = any(&v117);
			if v118 {
				'b16: {
					v120 = cat_w(v67, R([vdupq_n_u32(0); 1]));
					v121 = cat_w(v68, R([vdupq_n_u32(0); 1]));
					v123 = and_r(R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
					v125 = ceq_r(v123, splat(0u32 as u32));
					v126 = bic_r(v117, v125);
					v127 = any(&v126);
					if v127 {
						v133 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v123, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
						v135 = lt64(v133, v121);
						v136 = bic_r(v126, v135);
						v139 = i39d6aae5bdb6e912(cx, fp.wrapping_add(10240), v126, a0, v37, (lo::<1, 2>(bsl_w(v136, v121, v133))), 2u32);
						v141 = bsl_r(v126, (lo::<1, 2>(v139)), splat(0u32 as u32));
						v144 = v141;
						break 'b16;
					} else {
						v144 = splat(0u32 as u32);
						break 'b16;
					}
				}
				v147 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v123, R([vdupq_n_u32(0); 1]))));
				v149 = lt64(v147, v121);
				v150 = bic_r(v117, v149);
				v153 = i39d6aae5bdb6e912(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<1, 2>(bsl_w(v150, v121, v147))), 2u32);
				v154 = lo::<1, 2>(v153);
				v157 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v111, R([vdupq_n_u32(0); 1]))));
				v160 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
				(v162, v163, v164) = (v117, v144, v144);
				'l17: loop {
					'b22: {
						v165 = any(&v162);
						if v165 {
							v203 = clt_r(v163, v154);
							v204 = and_r(v162, v203);
							v205 = any(&v204);
							if v205 {
								v209 = add64(v157, cat_w(v163, R([vdupq_n_u32(0); 1])));
								v211 = lt64(v209, v121);
								v212 = bic_r(v204, v211);
								v215 = i39d6aae5bdb6e912(cx, fp.wrapping_add(10240), v204, a0, v37, (lo::<1, 2>(bsl_w(v212, v121, v209))), 8u32);
								v216 = orr_r(v215, splat64(9259542123273814144u64 as u64));
								v219 = sub64(v216, and_r(v160, splat64(((!9259542123273814144u64)) as u64)));
								v221 = and_r(mvn_r(v215), v160);
								v223 = mvn_r(eor_r(v215, v160));
								v227 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v221, and_r(v223, mvn_r(v219))));
								v228 = sub_r(v154, v163);
								v230 = cge_r(v228, splat(8u32 as u32));
								v231 = bic_r(v204, v230);
								v237 = bsl_w(v231, and_r(v227, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v228), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v227);
								v238 = { let w0 = l64(v237); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
								v241 = bsl_r(v204, add_r(v164, (lo::<1, 2>(v238))), v164);
								v242 = bic_r(v204, v116);
								v243 = any(&v242);
								if v243 {
									v246 = add_r(v163, splat(8u32 as u32));
									(v162, v163, v164) = (v242, v246, v241);
									continue 'l17;
								} else {
									v167 = v241;
									break 'b22;
								}
							} else {
								v167 = v164;
								break 'b22;
							}
						} else {
							v167 = v164;
							break 'b22;
						}
					}
					'b27: {
						v172 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v176 = (v172.wrapping_shr(((v31.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
						v180 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v111, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))));
						v182 = lt64(v180, v121);
						v183 = bic_r(v117, v182);
						v186 = i39d6aae5bdb6e912(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<1, 2>(bsl_w(v183, v121, v180))), 2u32);
						v189 = add64(v157, cat_w((lo::<1, 2>(v186)), R([vdupq_n_u32(0); 1])));
						v190 = cat_w(v167, R([vdupq_n_u32(0); 1]));
						v193 = add64(v189, mul64(v190, splat64(((v176 as u64)) as u64)));
						v195 = lt64(v193, v121);
						v196 = bic_r(v117, v195);
						v199 = i39d6aae5bdb6e912(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<1, 2>(bsl_w(v196, v121, v193))), 8u32);
						if ((v176 >= 8u32)) {
							v249 = (!0u64);
							v256 = v249;
							break 'b27;
						} else {
							v254 = 1u64.wrapping_shl(((v176.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
							v256 = v254;
							break 'b27;
						}
					}
					v258 = bsl_w(v117, and_r(v199, splat64(v256 as u64)), v115);
					v100 = v258;
					break 'b10;
				}
			} else {
				v100 = v115;
				break 'b10;
			}
		} else {
			v100 = splat64(v65 as u64);
			break 'b10;
		}
	}
	return v100;
}

/// `po_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idacec25d9cb98d0f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	v0 = k;
	v5 = lda_u64(a1, v0);
	v6 = add64(a1, splat64(72u64 as u64));
	v7 = lda_u64(a1, v0);
	v8 = i66dba723befe1af6(cx, fp.wrapping_add(11776), v0, a0, v7, v6, a2);
	v9 = ib805c67df58bd60c(cx, fp.wrapping_add(11776), v0, a0, v5, v6, v8);
	return v9;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idad5a3ed657a7d97(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i56002f070a537995(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i0f9d375755eb343e(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = iff8aaf5e1644254b(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = ib589b889324309a3(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = ic66f720f262c50f4(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idad83e0f14deb6ad(cx: Cx) {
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
	iddb1c1e01c77b5a8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf7e41fdbe03224(cx: Cx) {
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
	i1ca2ffb407dfd2b7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idafc4617e3417767(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: i64;
	let mut v42: i32;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u64;
	let mut v115: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(((v22.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((v20.wrapping_add(((v22.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
		v31 = v26.wrapping_add(v30);
		v35 = (((v20.wrapping_add(((v22.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = v22.wrapping_add(80u32);
		v39 = (((v36 & ((!7u32)))) as i64);
		v42 = (((v20.wrapping_add(((v36 as u64))) as u64)) as *const i32).read_unaligned();
		v46 = (v39.wrapping_add((((v42 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
		v49 = (v35 as u64);
		v50 = v49.wrapping_add(1u64);
		v53 = cat_w(and_r((lo::<1, 2>(a2)), splat(v35 as u32)), R([vdupq_n_u32(0); 1]));
		if ((0u64 < v50)) {
			(v56, v57, v58, v59, v60) = (v3, v53, splat(v19 as u32), v8, 0u64);
			'l3: loop {
				'b9: {
					v63 = add_r(splat(v46 as u32), mul_r(splat(8u32 as u32), (lo::<1, 2>(v57))));
					v66 = ld_u32(base_on(&v56, 0u64.wrapping_add((v20 as u64))), ix_on(v56, v63), 1);
					v68 = ceq_r(v66, splat(0u32 as u32));
					v69 = and_r(v56, v68);
					v70 = bsl_r(v69, splat(4294967295u32 as u32), v58);
					v71 = orr_r(v59, v69);
					v72 = bic_r(v56, v71);
					v73 = any(&v72);
					if v73 {
						'b10: {
							v82 = sub_r(v66, splat(1u32 as u32));
							v83 = add_r(v63, splat(4u32 as u32));
							v86 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v72, v83), 1);
							v87 = ceq_r(v86, v48);
							v89 = and_r(v87, cge_r(v82, splat(v26 as u32)));
							v91 = and_r(v89, clt_r(v82, splat(v31 as u32)));
							v92 = v91;
							v93 = and_r(v72, v92);
							v94 = any(&v93);
							if v94 {
								v103 = i340a1bef73f6aaba(cx, fp.wrapping_add(4608), v93, a0, sub_r(v82, splat(v26 as u32)), a1);
								v104 = bsl_r(v93, v103, v91);
								v107 = v104;
								break 'b10;
							} else {
								v107 = v91;
								break 'b10;
							}
						}
						v108 = v107;
						v109 = and_r(v72, v108);
						v110 = bsl_r(v109, v82, v70);
						v111 = orr_r(v71, v109);
						(v97, v98) = (v111, v110);
						break 'b9;
					} else {
						(v97, v98) = (v71, v70);
						break 'b9;
					}
				}
				v99 = bic_r(v56, v97);
				v100 = any(&v99);
				if v100 {
					v113 = v60.wrapping_add(1u64);
					v115 = and_r(add64(v57, splat64(1u64 as u64)), splat64(v49 as u64));
					if v100 {
						if ((v113 < v50)) {
							(v56, v57, v58, v59, v60) = (v99, v115, v98, v97, v113);
							continue 'l3;
						} else {
							(v75, v76) = (v97, v98);
							break 'b4;
						}
					} else {
						(v75, v76) = (v97, v98);
						break 'b4;
					}
				} else {
					(v75, v76) = (v97, v98);
					break 'b4;
				}
			}
		} else {
			(v75, v76) = (v8, splat(v19 as u32));
			break 'b4;
		}
	}
	v77 = bic_r(v3, v75);
	return bsl_r(v77, splat(4294967295u32 as u32), v76);
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb2804cbc839f413(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v124: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v146: R<1>;
	let mut v157: bool;
	let mut v149: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	v5 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7936);
	v53 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(60416), v5);
	v55 = (fp as u64).wrapping_add(77312);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = if762121b01fc084b(cx, fp.wrapping_add(60416), v5, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = id2ad57e00e046617(cx, fp.wrapping_add(60416), v5, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v108 = ie319f9fccfae339a(cx, fp.wrapping_add(60416), v101, v77, 11u32, cat_w(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), add_r(v92, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v110 = ceq_r(v108, R([vdupq_n_u32(0); 1]));
				v111 = and_r(v101, v110);
				v112 = orr_r(v100, v111);
				v113 = bic_r(v101, v112);
				v114 = any(&v113);
				if v114 {
					'b15: {
						v117 = (fp as u64).wrapping_add(19968);
						v118 = (fp as u64).wrapping_add(26880);
						i8e5c1daca7a0df65(cx, fp.wrapping_add(60416), v113, v52, v69);
						v120 = (fp as u64).wrapping_add(75264);
						core::ptr::copy((v120 as u64) as *const u8, (v118 as u64) as *mut u8, 216);
						core::ptr::copy((v118 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
						v124 = (((v118.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
						v126 = (((v66.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v127 = icf4e1a1928d3c175(cx, fp.wrapping_add(60416), v113, v52, v126);
						v128 = i484a19bb591760bf(cx, fp.wrapping_add(60416), v113, v117, v92);
						v130 = cne_r(v128, splat(4294967295u32 as u32));
						v131 = and_r(v113, v130);
						v132 = any(&v131);
						if v132 {
							v135 = ie68c4c765a5a1558(cx, fp.wrapping_add(60416), v131, v117, v124, v92, 0u32);
							v136 = ie68c4c765a5a1558(cx, fp.wrapping_add(60416), v131, v117, v124, v92, 1u32);
							v137 = fla((fp as u64).wrapping_add(34816), 384);
							v138 = fla((fp as u64).wrapping_add(47104), 384);
							i72769f3e2475f182(cx, fp.wrapping_add(60416), v131, v117, v135, v136);
							v140 = fla((fp as u64).wrapping_add(80384), 384);
							cpyb((fp as u64).wrapping_add(47104), (fp as u64).wrapping_add(80384), &v131, 384);
							cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(47104), &v131, 384);
							v143 = ie3d6360d3941fab9(cx, fp.wrapping_add(60416), v131, v137);
							(v154, v155, v156) = (v131, v143, splat(0u32 as u32));
							'l14: loop {
								v157 = any(&v154);
								if v157 {
									v160 = cne_r(v155, splat(4294967295u32 as u32));
									v161 = and_r(v154, v160);
									v162 = any(&v161);
									if v162 {
										v165 = i99cd4fa16b9b939f(cx, fp.wrapping_add(60416), v161, v117, v127, v155);
										v166 = v165;
										v167 = bic_r(v161, v166);
										v170 = bsl_r(v161, add_r(v156, bsl_r(v167, splat(0u32 as u32), splat(1u32 as u32))), v156);
										v171 = bic_r(v161, v112);
										v172 = any(&v171);
										if v172 {
											v175 = ie3d6360d3941fab9(cx, fp.wrapping_add(60416), v171, v137);
											(v154, v155, v156) = (v171, v175, v170);
											continue 'l14;
										} else {
											v146 = v170;
											break 'b15;
										}
									} else {
										v146 = v156;
										break 'b15;
									}
								} else {
									v146 = v156;
									break 'b15;
								}
							}
						} else {
							v146 = splat(0u32 as u32);
							break 'b15;
						}
					}
					v149 = add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v92)), splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v127 as u64))) as *mut u8, v149, 1, v113, v146);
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

/// `st_grouped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb665a28b3657148(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = add_r(a1, splat(12u32 as u32));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v9), 1);
	v14 = R([{ let r = 0usize; vshlq_u32(and_r(v12, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]);
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
	v18 = ceq_r(v17, splat(6u32 as u32));
	v19 = ceq_r(v14, splat(1u32 as u32));
	return and_r(v18, orr_r(v19, ceq_r(v14, splat(2u32 as u32))));
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbeb3c7e18a8d6e5(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<1>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v251: R<1>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v263: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v241: R<1>;
	let mut v274: u32;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(36352), v10);
	v61 = (fp as u64).wrapping_add(53248);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = if762121b01fc084b(cx, fp.wrapping_add(36352), v10, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = id2ad57e00e046617(cx, fp.wrapping_add(36352), v10, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 15] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = icf4e1a1928d3c175(cx, fp.wrapping_add(36352), v10, v58, v128);
				v130 = (fp as u64).wrapping_add(36352);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(43008), v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(36352), v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 428u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i413b360c1f28e939(cx, fp.wrapping_add(36352), v10, v83, 2u32, ((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 184);
				v175 = fla((fp as u64).wrapping_add(28416), 184);
				ia73a0551f3a89f14(cx, fp.wrapping_add(36352), v10, v58, v134, v137, v84);
				v177 = fla((fp as u64).wrapping_add(48640), 184);
				cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(48640), &v10, 184);
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(28416), &v10, 184);
				v180 = i94cded25c19c5478(cx, fp.wrapping_add(36352), v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194) = (0u32, splat(v173 as u32));
					'l29: loop {
						'b36: {
							v195 = add_r(splat(v193 as u32), a30);
							v196 = clt_r(v195, splat(v180 as u32));
							v197 = v196;
							v198 = and_r(v10, v197);
							v199 = any(&v198);
							if v199 {
								'b37: {
									v203 = cne_r(v195, splat(0u32 as u32));
									v204 = v203;
									v205 = and_r(v198, v204);
									v206 = any(&v205);
									if v206 {
										v222 = add64(v174, splat64(8u64 as u64));
										v223 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 184);
										v224 = add64(v174, splat64(40u64 as u64));
										v225 = ld_u64(((fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 184);
										v226 = i0079a3b59ed6c861(cx, fp.wrapping_add(37376), v205, v223, v224, v225, v195);
										v228 = bsl_r(v205, ceq_r(v226, splat(0u32 as u32)), v203);
										v231 = v228;
										break 'b37;
									} else {
										v231 = v203;
										break 'b37;
									}
								}
								'b43: {
									v232 = v231;
									v233 = and_r(v198, v232);
									v234 = any(&v233);
									if v234 {
										v236 = i2b973e5286bdbc47(cx, fp.wrapping_add(37376), v233, v174, v195);
										v237 = bsl_r(v233, v236, v231);
										v240 = v237;
										break 'b43;
									} else {
										v240 = v231;
										break 'b43;
									}
								}
								v241 = bsl_r(v198, v240, v196);
								v209 = v241;
								break 'b36;
							} else {
								v209 = v196;
								break 'b36;
							}
						}
						'b42: {
							v210 = fla((fp as u64).wrapping_add(35328), 8);
							v211 = v209;
							v212 = bic_r(v10, v211);
							v213 = bsl_r(v212, splat(0u32 as u32), splat(1u32 as u32));
							v214 = fla((fp as u64).wrapping_add(35584), 8);
							i94594d00166cdb52(cx, fp.wrapping_add(36352), v10, v213, a30, a31, a27);
							v216 = fla((fp as u64).wrapping_add(39424), 8);
							cpyb((fp as u64).wrapping_add(35584), (fp as u64).wrapping_add(39424), &v10, 8);
							cpyb((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(35584), &v10, 8);
							v219 = and_r(v10, v211);
							v220 = any(&v219);
							if v220 {
								v243 = (((v144 as u64)) as *const u32).read_unaligned();
								v245 = v148.wrapping_add(36u32.wrapping_mul(v243));
								v246 = ld_u32(((fp as u64).wrapping_add(35328)) as *const u8, iota(0), 8);
								v251 = add_r(splat(v245 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v246)), splat(0u32 as u32))));
								{ let i = words1(v251); stj_u32(v219, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v255 = (((v144 as u64)) as *const u32).read_unaligned();
								v257 = v148.wrapping_add(36u32.wrapping_mul(v255));
								v258 = ld_u32(((fp as u64).wrapping_add(35328)) as *const u8, iota(0), 8);
								v263 = add_r(splat(v257 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v258)), splat(1u32 as u32))));
								{ let i = words1(v263); stj_u32(v219, v195, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b42;
							} else {
								break 'b42;
							}
						}
						v269 = fla((fp as u64).wrapping_add(35332), 8);
						v270 = ld_u32(((fp as u64).wrapping_add(35332)) as *const u8, iota(0), 8);
						v271 = add_r(v194, v270);
						v272 = any(&v10);
						if v272 {
							v274 = v193.wrapping_add(a31);
							if v272 {
								if ((v274 < v180)) {
									(v193, v194) = (v274, v271);
									continue 'l29;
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

/// `ch_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbf3afb7decb4faf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words1(v21)[first(&v1) & 15] as u32);
		v23 = i7316123c662c8d81(cx, fp.wrapping_add(8704), v1, a0, v22, a1, a2);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = i7cae2714e7bca420(cx, fp.wrapping_add(8704), v26, a0, v29, v23, splat(2u32 as u32));
			sta_u64(a3, v26, v30);
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words1(v40)[first(&v36) & 15] as u32);
				v42 = i7316123c662c8d81(cx, fp.wrapping_add(8704), v36, a0, v41, a1, a2);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = i7cae2714e7bca420(cx, fp.wrapping_add(8704), v45, a0, v51, v42, splat(2u32 as u32));
					sta_u64(a3, v45, v52);
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words1(v64)[first(&v60) & 15] as u32);
					v66 = i7316123c662c8d81(cx, fp.wrapping_add(8704), v60, a0, v65, a1, a2);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = i7cae2714e7bca420(cx, fp.wrapping_add(8704), v69, a0, v73, v66, splat(2u32 as u32));
						sta_u64(a3, v69, v74);
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words1(v86)[first(&v82) & 15] as u32);
					v88 = i7316123c662c8d81(cx, fp.wrapping_add(8704), v82, a0, v87, a1, a2);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc08b007da9d4594(cx: Cx) {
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
	if2b48acadacb4675(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

