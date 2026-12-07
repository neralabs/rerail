//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id4ac6668c02083ca(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v341: R<4>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v384: bool;
	let mut v443: R<4>;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<4>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v173: u64;
	let mut v174: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v399: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v484: R<4>;
	let mut v485: u64;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v492: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v407: R<2>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v518: u64;
	let mut v519: u64;
	let mut v493: R<4>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v212: u64;
	let mut v213: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v419: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v543: R<4>;
	let mut v544: R<4>;
	let mut v545: u64;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v231: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v552: u64;
	let mut v553: u64;
	let mut v557: u64;
	let mut v558: u64;
	let mut v621: R<4>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v440: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v632: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v570: bool;
	let mut v635: R<4>;
	let mut v636: u64;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v633: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v255: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v643: u64;
	let mut v644: u64;
	let mut v648: u64;
	let mut v649: u64;
	let mut v662: bool;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v683: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v314: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v745: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v618: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v752: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v707: R<2>;
	let mut v760: R<4>;
	let mut v761: u64;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v768: u64;
	let mut v769: u64;
	let mut v773: u64;
	let mut v774: u64;
	let mut v783: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v798: bool;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v923: R<2>;
	let mut v924: u32;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v728: R<2>;
	let mut v810: R<4>;
	let mut v811: R<4>;
	let mut v812: u64;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v928: bool;
	let mut v819: u64;
	let mut v820: u64;
	let mut v824: u64;
	let mut v825: u64;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v835: R<2>;
	let mut v836: u32;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: bool;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v840: bool;
	let mut v949: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v861: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v967: R<2>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v872: R<2>;
	let mut v874: R<2>;
	let mut v877: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v882: R<2>;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: bool;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v892: R<2>;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v1003: u32;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v911: R<2>;
	let mut v912: bool;
	let mut v918: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v32 = add64(a0, splat64(184u64 as u64));
		v33 = lda_u64(v32, v3);
		v34 = add64(a0, splat64(176u64 as u64));
		v35 = lda_u64(v34, v3);
		v39 = lda_u32_o(add64(v35, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v40 = id283bf94ed8b0df3(cx, fp.wrapping_add(37376), v3[0], v3[1], v33[0], v33[1], v33[2], v33[3], v39[0], v39[1]);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v47 = lda_u64(v34, v44);
				v49 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32_o(add64(v47, v49), v44);
				v55 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
						v80 = i135cd9dedcf65d97(cx, fp.wrapping_add(37376), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v40[0], v40[1], v66[0], v66[1], v78[0], v78[1]);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = i1676ee59f066ab98(cx, fp.wrapping_add(37376), v56[0], v56[1], v81[0], v81[1], v81[2], v81[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
						v85 = ceq_r(v80, splat(4294967295u32 as u32));
						v86 = and_r(v56, v85);
						v87 = any(&v86);
						if v87 {
							'b14: {
								v97 = cne_r(v83, splat(4294967295u32 as u32));
								v98 = and_r(v86, v97);
								v99 = bic_r(v86, v97);
								v100 = any(&v98);
								if v100 {
									v108 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(0u32 as u32); i055199a235c73d39(cx, fp.wrapping_add(37376), v98[0], v98[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v83[0], v83[1], a3, c0[0], c0[1], c0[2], c0[3], a5[0], a5[1], c1[0], c1[1]) };
									v111 = v108;
									break 'b14;
								} else {
									v111 = splat(v15 as u32);
									break 'b14;
								}
							}
							v113 = bsl_r(v86, bsl_r(v99, splat(0u32 as u32), v111), splat(0u32 as u32));
							v114 = orr_r(v43, v86);
							(v103, v104) = (v114, v113);
							break 'b11;
						} else {
							(v103, v104) = (v43, splat(0u32 as u32));
							break 'b11;
						}
					}
					v105 = bic_r(v56, v103);
					v106 = any(&v105);
					if v106 {
						v116 = lda_u64(v34, v105);
						v118 = lda_u32_o(add64(v116, v49), v105);
						v121 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v122 = lda_u64(v32, v105);
						v129 = lda_u32_o(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v105);
						v130 = ceq_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v121, v130);
						v133 = and_r(v105, v132);
						v134 = bsl_r(v133, splat(0u32 as u32), v104);
						v135 = orr_r(v103, v133);
						v136 = bic_r(v105, v135);
						v137 = any(&v136);
						if v137 {
							'b31: {
								v140 = v121;
								v141 = and_r(v136, v140);
								v142 = bic_r(v136, v140);
								v143 = any(&v141);
								if v143 {
									v146 = v130;
									v147 = bic_r(v141, v146);
									v148 = any(&v147);
									if v148 {
										'b45: {
											v165 = fla((fp as u64).wrapping_add(43264), 80);
											v166 = (l64(a0)[first(&v147) & 7] as u64);
											v168 = eq64(a0, splat64(v166 as u64));
											v169 = bic_r(v147, v168);
											v170 = any(&v169);
											if v170 {
												v173 = (fp as u64).wrapping_add(43264);
												v174 = (fp as u64).wrapping_add(55296);
												i6098d306b71ec322(cx, fp.wrapping_add(46592), v147[0], v147[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v173.wrapping_sub(v174));
												break 'b45;
											} else {
												v178 = (fp as u64).wrapping_add(43264);
												v179 = (fp as u64).wrapping_add(55296);
												i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v147[0], v147[1], v166, v129[0], v129[1], v178.wrapping_sub(v179));
												break 'b45;
											}
										}
										v184 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v185 = bsl_r(v147, v184, splat(0u32 as u32));
										v151 = v185;
										break 'b31;
									} else {
										v151 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v151 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b46: {
								v152 = bsl_r(v142, splat(0u32 as u32), v151);
								v153 = lda_u64(v32, v136);
								v154 = i1676ee59f066ab98(cx, fp.wrapping_add(37376), v136[0], v136[1], v153[0], v153[1], v153[2], v153[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v187 = lda_u64(v67, v162);
									v188 = lda_u64(v67, v162);
									v190 = lda_u32_o(add64(v188, splat64(324u64 as u64)), v162);
									v197 = lda_u32_o(add64(v187, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v162);
									v200 = bsl_r(v162, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v160);
									v203 = v200;
									break 'b46;
								} else {
									v203 = v160;
									break 'b46;
								}
							}
							'b58: {
								v204 = fla((fp as u64).wrapping_add(12544), 368);
								v205 = fla((fp as u64).wrapping_add(24320), 368);
								v206 = (l64(a0)[first(&v136) & 7] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v136, v208);
								v210 = any(&v209);
								if v210 {
									v212 = (fp as u64).wrapping_add(24320);
									v213 = (fp as u64).wrapping_add(72192);
									i9f6eba39ae8f3926(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v212.wrapping_sub(v213));
									break 'b58;
								} else {
									v217 = (fp as u64).wrapping_add(24320);
									v218 = (fp as u64).wrapping_add(72192);
									i2d7b96281fc4648d(cx, fp.wrapping_add(37376), v136[0], v136[1], v206, a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v217.wrapping_sub(v218));
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							i5869af68183b4f48(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v204[0], v204[1], v204[2], v204[3], v40[0], v40[1], v154[0], v154[1]);
							v224 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v136[0], v136[1], v204[0], v204[1], v204[2], v204[3]);
							(v226, v227, v228, v229, v230) = (v136, v224, v135, splat(0u32 as u32), v134);
							'l64: loop {
								'b81: {
									v231 = any(&v226);
									if v231 {
										v240 = cne_r(v227, splat(4294967295u32 as u32));
										v241 = and_r(v226, v240);
										v242 = any(&v241);
										if v242 {
											'b97: {
												v245 = and_r(v241, v140);
												v246 = any(&v245);
												if v246 {
													'b106: {
														v249 = cge_r(v227, v152);
														v250 = v249;
														v251 = bic_r(v245, v250);
														v252 = any(&v251);
														if v252 {
															v262 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v251[0], v251[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v227[0], v227[1]);
															v264 = bsl_r(v251, ceq_r(v262, R([vdupq_n_u32(0); 2])), v249);
															v267 = v264;
															break 'b106;
														} else {
															v267 = v249;
															break 'b106;
														}
													}
													v268 = bsl_r(v245, v267, v121);
													v255 = v268;
													break 'b97;
												} else {
													v255 = v121;
													break 'b97;
												}
											}
											'b117: {
												v256 = v255;
												v257 = and_r(v241, v256);
												v258 = bic_r(v241, v257);
												v259 = bic_r(v258, v228);
												v260 = any(&v259);
												if v260 {
													v270 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v259[0], v259[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v227[0], v227[1]);
													v272 = ceq_r(v270, R([vdupq_n_u32(0); 2]));
													v273 = and_r(v259, v272);
													v274 = orr_r(v257, v273);
													v275 = bic_r(v259, v274);
													v276 = bic_r(v275, v228);
													v277 = any(&v276);
													if v277 {
														'b132: {
															v286 = cne_r(v154, splat(4294967295u32 as u32));
															v287 = v286;
															v288 = and_r(v276, v287);
															v289 = any(&v288);
															if v289 {
																v292 = lda_u64(v32, v288);
																v293 = i7fdbc4dedd17fd4f(cx, fp.wrapping_add(37376), v288[0], v288[1], a0[0], a0[1], a0[2], a0[3], v292[0], v292[1], v292[2], v292[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1], v154[0], v154[1], v80[0], v80[1], v227[0], v227[1], v203[0], v203[1]);
																v295 = bsl_r(v288, ceq_r(v293, R([vdupq_n_u32(0); 2])), v286);
																v298 = v295;
																break 'b132;
															} else {
																v298 = v286;
																break 'b132;
															}
														}
														v299 = v298;
														v300 = and_r(v276, v299);
														v301 = orr_r(v274, v300);
														v302 = bic_r(v276, v301);
														v303 = bic_r(v302, v228);
														v304 = any(&v303);
														if v304 {
															v306 = { let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<4> = splat64(a4 as u64); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v303[0], v303[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v227[0], v227[1], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], a5[0], a5[1], v229[0], v229[1]) };
															v307 = bsl_r(v303, v306, v229);
															if a3 {
																v310 = bsl_r(v303, v306, v230);
																v311 = orr_r(v228, v303);
																(v280, v281, v282) = (v311, v307, v310);
																break 'b117;
															} else {
																(v280, v281, v282) = (v228, v307, v230);
																break 'b117;
															}
														} else {
															(v280, v281, v282) = (v228, v229, v230);
															break 'b117;
														}
													} else {
														(v280, v281, v282) = (v228, v229, v230);
														break 'b117;
													}
												} else {
													(v280, v281, v282) = (v228, v229, v230);
													break 'b117;
												}
											}
											v283 = bic_r(v241, v280);
											v284 = any(&v283);
											if v284 {
												v314 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v283[0], v283[1], v204[0], v204[1], v204[2], v204[3]);
												(v226, v227, v228, v229, v230) = (v283, v314, v280, v281, v282);
												continue 'l64;
											} else {
												(v233, v234, v235) = (v280, v281, v282);
												break 'b81;
											}
										} else {
											(v233, v234, v235) = (v228, v229, v230);
											break 'b81;
										}
									} else {
										(v233, v234, v235) = (v228, v229, v230);
										break 'b81;
									}
								}
								v236 = bic_r(v136, v233);
								v237 = any(&v236);
								if v237 {
									'b109: {
										v318 = cne_r(v154, splat(4294967295u32 as u32));
										v319 = and_r(v236, v318);
										v320 = bic_r(v236, v318);
										v321 = any(&v319);
										if v321 {
											v324 = { let c0: R<4> = splat64(a4 as u64); i055199a235c73d39(cx, fp.wrapping_add(37376), v319[0], v319[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v154[0], v154[1], a3, c0[0], c0[1], c0[2], c0[3], a5[0], a5[1], v234[0], v234[1]) };
											v327 = v324;
											break 'b109;
										} else {
											v327 = splat(v15 as u32);
											break 'b109;
										}
									}
									v329 = bsl_r(v236, bsl_r(v320, v234, v327), v235);
									v330 = orr_r(v233, v236);
									(v90, v91, v92) = (v330, v329, v234);
									break 'b8;
								} else {
									(v90, v91, v92) = (v233, v235, v234);
									break 'b8;
								}
							}
						} else {
							(v90, v91, v92) = (v135, v134, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v90, v91, v92) = (v103, v104, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v90, v91, v92) = (v43, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v93 = bic_r(v44, v90);
			v94 = any(&v93);
			if v94 {
				'b23: {
					v332 = lda_u64(v32, v93);
					v333 = add64(a0, splat64(200u64 as u64));
					v334 = iffb9066a4485eb9e(cx, fp.wrapping_add(37376), v93[0], v93[1], v332[0], v332[1], v332[2], v332[3], v333[0], v333[1], v333[2], v333[3], v40[0], v40[1]);
					v336 = cne_r(v334, splat(4294967295u32 as u32));
					v337 = and_r(v93, v336);
					v338 = any(&v337);
					if v338 {
						v341 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v337, 56);
						v343 = fla((fp as u64).wrapping_add(37384), 56);
						v344 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v349 = lda_u32_o(add64(v344, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v334)), R([vdupq_n_u32(0); 2]))), v337);
						v350 = id2ebeb2a956237c6(cx, fp.wrapping_add(37376), v337[0], v337[1], v333[0], v333[1], v333[2], v333[3], v334[0], v334[1]);
						v352 = cge_r(v349, v350);
						v353 = and_r(v337, v352);
						v354 = bsl_r(v353, splat(0u32 as u32), v91);
						v355 = orr_r(v90, v353);
						v356 = bic_r(v337, v355);
						v357 = any(&v356);
						if v357 {
							v366 = fla((fp as u64).wrapping_add(43008), 56);
							cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v333), &v356, 56);
							v368 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v369 = fla((fp as u64).wrapping_add(43040), 56);
							v370 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v375 = lda_u32_o(add64(v368, mul64(cat_w(add_r(v370, v334), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v356);
							v376 = iac68457e1027d9d1(cx, fp.wrapping_add(45568), v356[0], v356[1], a0[0], a0[1], a0[2], a0[3], v375[0], v375[1]);
							(v379, v380, v381, v382, v383) = (v356, v349, v355, v92, v354);
							'l26: loop {
								'b42: {
									v384 = any(&v379);
									if v384 {
										v394 = clt_r(v380, v350);
										v395 = and_r(v379, v394);
										v396 = any(&v395);
										if v396 {
											'b54: {
												v399 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v395[0], v395[1], a0[0], a0[1], a0[2], a0[3]);
												v401 = ne64(v399, splat64(0u64 as u64));
												v402 = and_r(v395, v401);
												v403 = any(&v402);
												if v403 {
													{ let mut b = bits(&v402); if b != 0 { let a = l64(add64(v399, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v410 = if3f05f9f7d99b579(cx, fp.wrapping_add(37376), v395[0], v395[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v376[0], v376[1], v376[2], v376[3], v380[0], v380[1]);
												v412 = ceq_r(v410, R([vdupq_n_u32(0); 2]));
												v413 = and_r(v395, v412);
												v414 = bic_r(v395, v413);
												v415 = bic_r(v414, v381);
												v416 = any(&v415);
												if v416 {
													v419 = lda_u64(add64(v376, splat64(600u64 as u64)), v415);
													v425 = lda_u32(add64(v376, add64(v419, cat_w(mul_r(splat(4u32 as u32), v380), R([vdupq_n_u32(0); 2])))), v415);
													v426 = { let c0: R<4> = splat64(a4 as u64); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v415[0], v415[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v380[0], v380[1], v425[0], v425[1], c0[0], c0[1], c0[2], c0[3], a5[0], a5[1], v382[0], v382[1]) };
													v427 = bsl_r(v415, v426, v382);
													if a3 {
														v436 = bsl_r(v415, v426, v383);
														v437 = orr_r(v381, v415);
														(v430, v431, v432) = (v437, v427, v436);
														break 'b67;
													} else {
														(v430, v431, v432) = (v381, v427, v383);
														break 'b67;
													}
												} else {
													(v430, v431, v432) = (v381, v382, v383);
													break 'b67;
												}
											}
											v433 = bic_r(v395, v430);
											v434 = any(&v433);
											if v434 {
												v440 = add_r(v380, splat(1u32 as u32));
												(v379, v380, v381, v382, v383) = (v433, v440, v430, v431, v432);
												continue 'l26;
											} else {
												(v386, v387, v388) = (v430, v431, v432);
												break 'b42;
											}
										} else {
											(v386, v387, v388) = (v381, v382, v383);
											break 'b42;
										}
									} else {
										(v386, v387, v388) = (v381, v382, v383);
										break 'b42;
									}
								}
								v389 = bic_r(v356, v386);
								v390 = bsl_r(v389, v387, v388);
								v391 = orr_r(v386, v389);
								(v360, v361, v362) = (v391, v390, v387);
								break 'b23;
							}
						} else {
							(v360, v361, v362) = (v355, v354, v92);
							break 'b23;
						}
					} else {
						(v360, v361, v362) = (v90, v91, v92);
						break 'b23;
					}
				}
				v363 = bic_r(v93, v360);
				v364 = any(&v363);
				if v364 {
					v443 = fla((fp as u64).wrapping_add(37376), 56);
					cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v363, 56);
					v445 = fla((fp as u64).wrapping_add(37416), 56);
					v446 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v447 = cle_r(v446, splat(1u32 as u32));
					v448 = v447;
					v449 = bic_r(v363, v448);
					v450 = fla((fp as u64).wrapping_add(37420), 56);
					v451 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v455 = ceq_r(orr_r(v447, ceq_r(v451, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v456 = and_r(v363, v455);
					v457 = bsl_r(v456, splat(0u32 as u32), v361);
					v458 = orr_r(v360, v456);
					v459 = bic_r(v363, v458);
					v460 = any(&v459);
					if v460 {
						'b51: {
							v463 = lda_u64(v32, v459);
							v464 = mul_r(splat(8u32 as u32), v40);
							v470 = lda_u32_o(add64(v463, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v459);
							v471 = lda_u64(v32, v459);
							v477 = lda_u32_o(add64(v471, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v459);
							v478 = ceq_r(v470, splat(4294967295u32 as u32));
							v479 = v478;
							v480 = bic_r(v459, v479);
							v481 = any(&v480);
							if v481 {
								'b55: {
									v484 = fla((fp as u64).wrapping_add(43264), 80);
									v485 = (l64(a0)[first(&v480) & 7] as u64);
									v487 = eq64(a0, splat64(v485 as u64));
									v488 = bic_r(v480, v487);
									v489 = any(&v488);
									if v489 {
										v513 = (fp as u64).wrapping_add(43264);
										v514 = (fp as u64).wrapping_add(55296);
										i6098d306b71ec322(cx, fp.wrapping_add(46592), v480[0], v480[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], v513.wrapping_sub(v514));
										break 'b55;
									} else {
										v518 = (fp as u64).wrapping_add(43264);
										v519 = (fp as u64).wrapping_add(55296);
										i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v480[0], v480[1], v485, v470[0], v470[1], v518.wrapping_sub(v519));
										break 'b55;
									}
								}
								v524 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v525 = bsl_r(v480, v524, splat(0u32 as u32));
								v492 = v525;
								break 'b51;
							} else {
								v492 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b63: {
							v493 = lda_u64(v34, v459);
							v495 = lda_u32_o(add64(v493, v49), v459);
							v499 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v495.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v500 = bic_r(v459, v499);
							v502 = bsl_r(v500, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v503 = i1b73302785496f87(cx, fp.wrapping_add(37376), v459[0], v459[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
							v504 = v502;
							v505 = i3624dab4ea02ca78(cx, fp.wrapping_add(37376), v459[0], v459[1], v333[0], v333[1], v333[2], v333[3], v504[0], v504[1], v503[0], v503[1]);
							v506 = sub_r(R([vdupq_n_u32(0); 2]), v504);
							v507 = i3624dab4ea02ca78(cx, fp.wrapping_add(37376), v459[0], v459[1], v333[0], v333[1], v333[2], v333[3], v506[0], v506[1], v503[0], v503[1]);
							v509 = ceq_r(v477, splat(4294967295u32 as u32));
							v510 = and_r(v459, v509);
							v511 = any(&v510);
							if v511 {
								v529 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 2])));
								v530 = and_r(v510, v529);
								v531 = bsl_r(v530, splat(0u32 as u32), v457);
								v532 = orr_r(v458, v530);
								v533 = bic_r(v510, v532);
								v534 = any(&v533);
								if v534 {
									'b76: {
										v543 = fla((fp as u64).wrapping_add(12800), 368);
										v544 = fla((fp as u64).wrapping_add(24576), 368);
										v545 = (l64(a0)[first(&v533) & 7] as u64);
										v547 = eq64(a0, splat64(v545 as u64));
										v548 = bic_r(v533, v547);
										v549 = any(&v548);
										if v549 {
											v552 = (fp as u64).wrapping_add(24576);
											v553 = (fp as u64).wrapping_add(55296);
											i5530031b11d6037d(cx, fp.wrapping_add(37376), v533[0], v533[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], v552.wrapping_sub(v553));
											break 'b76;
										} else {
											v557 = (fp as u64).wrapping_add(24576);
											v558 = (fp as u64).wrapping_add(55296);
											i36ab32d4124624fa(cx, fp.wrapping_add(37376), v533[0], v533[1], v545, v470[0], v470[1], v557.wrapping_sub(v558));
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v533, 368);
									v563 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v533[0], v533[1], v543[0], v543[1], v543[2], v543[3]);
									(v565, v566, v567, v568, v569) = (v533, v563, v532, v362, v531);
									'l82: loop {
										'b102: {
											v570 = any(&v565);
											if v570 {
												v580 = cne_r(v566, splat(4294967295u32 as u32));
												v581 = and_r(v565, v580);
												v582 = any(&v581);
												if v582 {
													'b118: {
														v585 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v581[0], v581[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], v566[0], v566[1]);
														v586 = ceq_r(v585, R([vdupq_n_u32(0); 2]));
														v587 = v586;
														v588 = bic_r(v581, v587);
														v589 = any(&v588);
														if v589 {
															v592 = i3663aba74405b7ba(cx, fp.wrapping_add(37376), v588[0], v588[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v566[0], v566[1], (-1i64 as i32));
															v594 = bsl_r(v588, ceq_r(v592, R([vdupq_n_u32(0); 2])), v586);
															v597 = v594;
															break 'b118;
														} else {
															v597 = v586;
															break 'b118;
														}
													}
													'b135: {
														v598 = v597;
														v599 = and_r(v581, v598);
														v600 = bic_r(v581, v599);
														v601 = bic_r(v600, v567);
														v602 = any(&v601);
														if v602 {
															v604 = { let c0: R<4> = splat64(a4 as u64); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v601[0], v601[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v566[0], v566[1], v506[0], v506[1], c0[0], c0[1], c0[2], c0[3], a5[0], a5[1], v568[0], v568[1]) };
															v605 = bsl_r(v601, v604, v568);
															if a3 {
																v614 = bsl_r(v601, v604, v569);
																v615 = orr_r(v567, v601);
																(v608, v609, v610) = (v615, v605, v614);
																break 'b135;
															} else {
																(v608, v609, v610) = (v567, v605, v569);
																break 'b135;
															}
														} else {
															(v608, v609, v610) = (v567, v568, v569);
															break 'b135;
														}
													}
													v611 = bic_r(v581, v608);
													v612 = any(&v611);
													if v612 {
														v618 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v611[0], v611[1], v543[0], v543[1], v543[2], v543[3]);
														(v565, v566, v567, v568, v569) = (v611, v618, v608, v609, v610);
														continue 'l82;
													} else {
														(v572, v573, v574) = (v608, v609, v610);
														break 'b102;
													}
												} else {
													(v572, v573, v574) = (v567, v568, v569);
													break 'b102;
												}
											} else {
												(v572, v573, v574) = (v567, v568, v569);
												break 'b102;
											}
										}
										v575 = bic_r(v533, v572);
										v576 = bsl_r(v575, v573, v574);
										v577 = orr_r(v572, v575);
										(v537, v538, v539) = (v577, v573, v576);
										break 'b63;
									}
								} else {
									(v537, v538, v539) = (v532, v362, v531);
									break 'b63;
								}
							} else {
								(v537, v538, v539) = (v458, v362, v457);
								break 'b63;
							}
						}
						v540 = bic_r(v459, v537);
						v541 = any(&v540);
						if v541 {
							'b85: {
								v621 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v540[0], v540[1], a0[0], a0[1], a0[2], a0[3]);
								v622 = v505;
								v623 = and_r(v540, v622);
								v624 = bic_r(v540, v622);
								v625 = any(&v623);
								if v625 {
									v628 = bic_r(v623, v509);
									v629 = any(&v628);
									if v629 {
										'b103: {
											v635 = fla((fp as u64).wrapping_add(43264), 80);
											v636 = (l64(a0)[first(&v628) & 7] as u64);
											v638 = eq64(a0, splat64(v636 as u64));
											v639 = bic_r(v628, v638);
											v640 = any(&v639);
											if v640 {
												v643 = (fp as u64).wrapping_add(43264);
												v644 = (fp as u64).wrapping_add(55296);
												i6098d306b71ec322(cx, fp.wrapping_add(46592), v628[0], v628[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], v643.wrapping_sub(v644));
												break 'b103;
											} else {
												v648 = (fp as u64).wrapping_add(43264);
												v649 = (fp as u64).wrapping_add(55296);
												i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v628[0], v628[1], v636, v477[0], v477[1], v648.wrapping_sub(v649));
												break 'b103;
											}
										}
										v654 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v655 = bsl_r(v628, v654, splat(0u32 as u32));
										v632 = v655;
										break 'b85;
									} else {
										v632 = splat(0u32 as u32);
										break 'b85;
									}
								} else {
									v632 = splat(v15 as u32);
									break 'b85;
								}
							}
							v633 = bsl_r(v624, v492, v632);
							(v657, v658, v659, v660, v661) = (v540, v492, v537, v538, v539);
							'l94: loop {
								'b114: {
									v662 = any(&v657);
									if v662 {
										v671 = clt_r(v658, v633);
										v672 = and_r(v657, v671);
										v673 = any(&v672);
										if v673 {
											'b129: {
												v677 = ne64(v621, splat64(0u64 as u64));
												v678 = and_r(v672, v677);
												v679 = any(&v678);
												if v679 {
													{ let mut b = bits(&v678); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v686 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v672[0], v672[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], v658[0], v658[1]);
												v687 = ceq_r(v686, R([vdupq_n_u32(0); 2]));
												v688 = v687;
												v689 = bic_r(v672, v688);
												v690 = any(&v689);
												if v690 {
													v692 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v689[0], v689[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v477[0], v477[1], v658[0], v658[1]);
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 2])), v687);
													v697 = v694;
													break 'b143;
												} else {
													v697 = v687;
													break 'b143;
												}
											}
											'b153: {
												v698 = v697;
												v699 = bic_r(v672, v698);
												v700 = any(&v699);
												if v700 {
													v702 = i3663aba74405b7ba(cx, fp.wrapping_add(37376), v699[0], v699[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v658[0], v658[1], (1i64 as i32));
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 2])), v697);
													v707 = v704;
													break 'b153;
												} else {
													v707 = v697;
													break 'b153;
												}
											}
											'b165: {
												v708 = v707;
												v709 = and_r(v672, v708);
												v710 = bic_r(v672, v709);
												v711 = bic_r(v710, v659);
												v712 = any(&v711);
												if v712 {
													v714 = { let c0: R<4> = splat64(a4 as u64); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v711[0], v711[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v658[0], v658[1], v504[0], v504[1], c0[0], c0[1], c0[2], c0[3], a5[0], a5[1], v660[0], v660[1]) };
													v715 = bsl_r(v711, v714, v660);
													if a3 {
														v724 = bsl_r(v711, v714, v661);
														v725 = orr_r(v659, v711);
														(v718, v719, v720) = (v725, v715, v724);
														break 'b165;
													} else {
														(v718, v719, v720) = (v659, v715, v661);
														break 'b165;
													}
												} else {
													(v718, v719, v720) = (v659, v660, v661);
													break 'b165;
												}
											}
											v721 = bic_r(v672, v718);
											v722 = any(&v721);
											if v722 {
												v728 = add_r(v658, splat(1u32 as u32));
												(v657, v658, v659, v660, v661) = (v721, v728, v718, v719, v720);
												continue 'l94;
											} else {
												(v664, v665, v666) = (v718, v719, v720);
												break 'b114;
											}
										} else {
											(v664, v665, v666) = (v659, v660, v661);
											break 'b114;
										}
									} else {
										(v664, v665, v666) = (v659, v660, v661);
										break 'b114;
									}
								}
								v667 = bic_r(v540, v664);
								v668 = any(&v667);
								if v668 {
									v733 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 2])));
									v734 = and_r(v667, v733);
									v735 = bsl_r(v734, v665, v666);
									v736 = orr_r(v664, v734);
									v737 = bic_r(v667, v736);
									v738 = any(&v737);
									if v738 {
										(v743, v744) = (v737, v477);
										'l138: loop {
											'b152: {
												v745 = any(&v743);
												if v745 {
													v752 = cne_r(v744, splat(4294967295u32 as u32));
													v755 = and_r(v752, cne_r(v744, v470));
													v756 = and_r(v743, v755);
													v757 = any(&v756);
													if v757 {
														'b160: {
															v760 = fla((fp as u64).wrapping_add(13312), 80);
															v761 = (l64(a0)[first(&v756) & 7] as u64);
															v763 = eq64(a0, splat64(v761 as u64));
															v764 = bic_r(v756, v763);
															v765 = any(&v764);
															if v765 {
																v768 = (fp as u64).wrapping_add(13312);
																v769 = (fp as u64).wrapping_add(46080);
																i6098d306b71ec322(cx, fp.wrapping_add(37376), v756[0], v756[1], a0[0], a0[1], a0[2], a0[3], v744[0], v744[1], v768.wrapping_sub(v769));
																break 'b160;
															} else {
																v773 = (fp as u64).wrapping_add(13312);
																v774 = (fp as u64).wrapping_add(46080);
																i0cbfdec812daf0ed(cx, fp.wrapping_add(37376), v756[0], v756[1], v761, v744[0], v744[1], v773.wrapping_sub(v774));
																break 'b160;
															}
														}
														v779 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v780 = bsl_r(v756, v779, v744);
														v781 = bic_r(v756, v736);
														(v743, v744) = (v781, v780);
														continue 'l138;
													} else {
														break 'b152;
													}
												} else {
													break 'b152;
												}
											}
											'b162: {
												v748 = ceq_r(v744, v470);
												v749 = and_r(v737, v748);
												v750 = any(&v749);
												if v750 {
													v783 = bsl_r(v749, v477, v744);
													(v792, v793, v794, v795, v796, v797) = (v749, v783, splat(v15 as u32), v736, v665, v735);
													'l161: loop {
														'b174: {
															v798 = any(&v792);
															if v798 {
																v805 = cne_r(v793, v470);
																v806 = and_r(v792, v805);
																v807 = any(&v806);
																if v807 {
																	'b180: {
																		v810 = fla((fp as u64).wrapping_add(13312), 80);
																		v811 = fla((fp as u64).wrapping_add(15872), 80);
																		v812 = (l64(a0)[first(&v806) & 7] as u64);
																		v814 = eq64(a0, splat64(v812 as u64));
																		v815 = bic_r(v806, v814);
																		v816 = any(&v815);
																		if v816 {
																			v819 = (fp as u64).wrapping_add(15872);
																			v820 = (fp as u64).wrapping_add(46080);
																			i6098d306b71ec322(cx, fp.wrapping_add(37376), v806[0], v806[1], a0[0], a0[1], a0[2], a0[3], v793[0], v793[1], v819.wrapping_sub(v820));
																			break 'b180;
																		} else {
																			v824 = (fp as u64).wrapping_add(15872);
																			v825 = (fp as u64).wrapping_add(46080);
																			i0cbfdec812daf0ed(cx, fp.wrapping_add(37376), v806[0], v806[1], v812, v793[0], v793[1], v824.wrapping_sub(v825));
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v806, 80);
																	v831 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v832 = bsl_r(v806, v831, v794);
																	v833 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v806[0], v806[1], v810[0], v810[1], v810[2], v810[3]);
																	(v835, v836, v837, v838, v839) = (v806, 0u32, v795, v796, v797);
																	'l184: loop {
																		'b192: {
																			v840 = any(&v835);
																			if v840 {
																				v849 = clt_r(splat(v836 as u32), v833);
																				v850 = and_r(v835, v849);
																				v851 = any(&v850);
																				if v851 {
																					'b198: {
																						v855 = ne64(v621, splat64(0u64 as u64));
																						v856 = and_r(v850, v855);
																						v857 = any(&v856);
																						if v857 {
																							{ let mut b = bits(&v856); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v864 = { let c0: R<2> = splat(v836 as u32); i4e6d897132c698f8(cx, fp.wrapping_add(37376), v850[0], v850[1], a0[0], a0[1], a0[2], a0[3], v810[0], v810[1], v810[2], v810[3], c0[0], c0[1]) };
																						v865 = ceq_r(v864, splat(4294967295u32 as u32));
																						v867 = orr_r(v865, cge_r(v864, v492));
																						v868 = v867;
																						v869 = bic_r(v850, v868);
																						v870 = any(&v869);
																						if v870 {
																							v872 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v869[0], v869[1], a0[0], a0[1], a0[2], a0[3], v832[0], v832[1], v864[0], v864[1]);
																							v874 = bsl_r(v869, ceq_r(v872, R([vdupq_n_u32(0); 2])), v867);
																							v877 = v874;
																							break 'b204;
																						} else {
																							v877 = v867;
																							break 'b204;
																						}
																					}
																					'b210: {
																						v878 = v877;
																						v879 = bic_r(v850, v878);
																						v880 = any(&v879);
																						if v880 {
																							v882 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v879[0], v879[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], v864[0], v864[1]);
																							v884 = bsl_r(v879, ceq_r(v882, R([vdupq_n_u32(0); 2])), v877);
																							v887 = v884;
																							break 'b210;
																						} else {
																							v887 = v877;
																							break 'b210;
																						}
																					}
																					'b218: {
																						v888 = v887;
																						v889 = bic_r(v850, v888);
																						v890 = any(&v889);
																						if v890 {
																							v892 = i3663aba74405b7ba(cx, fp.wrapping_add(37376), v889[0], v889[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v864[0], v864[1], (-1i64 as i32));
																							v894 = bsl_r(v889, ceq_r(v892, R([vdupq_n_u32(0); 2])), v887);
																							v897 = v894;
																							break 'b218;
																						} else {
																							v897 = v887;
																							break 'b218;
																						}
																					}
																					'b225: {
																						v898 = v897;
																						v899 = and_r(v850, v898);
																						v900 = bic_r(v850, v899);
																						v901 = bic_r(v900, v837);
																						v902 = any(&v901);
																						if v902 {
																							v904 = { let c0: R<4> = splat64(a4 as u64); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v901[0], v901[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v864[0], v864[1], v506[0], v506[1], c0[0], c0[1], c0[2], c0[3], a5[0], a5[1], v838[0], v838[1]) };
																							v905 = bsl_r(v901, v904, v838);
																							if a3 {
																								v914 = bsl_r(v901, v904, v839);
																								v915 = orr_r(v837, v901);
																								(v908, v909, v910) = (v915, v905, v914);
																								break 'b225;
																							} else {
																								(v908, v909, v910) = (v837, v905, v839);
																								break 'b225;
																							}
																						} else {
																							(v908, v909, v910) = (v837, v838, v839);
																							break 'b225;
																						}
																					}
																					v911 = bic_r(v850, v908);
																					v912 = any(&v911);
																					if v912 {
																						v918 = v836.wrapping_add(1u32);
																						(v835, v836, v837, v838, v839) = (v911, v918, v908, v909, v910);
																						continue 'l184;
																					} else {
																						(v842, v843, v844) = (v908, v909, v910);
																						break 'b192;
																					}
																				} else {
																					(v842, v843, v844) = (v837, v838, v839);
																					break 'b192;
																				}
																			} else {
																				(v842, v843, v844) = (v837, v838, v839);
																				break 'b192;
																			}
																		}
																		v845 = bic_r(v806, v842);
																		v846 = bsl_r(v845, v832, v793);
																		(v792, v793, v794, v795, v796, v797) = (v845, v846, v832, v842, v843, v844);
																		continue 'l161;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														}
														v800 = bic_r(v749, v795);
														v801 = bsl_r(v800, v796, v797);
														v802 = orr_r(v795, v800);
														(v786, v787, v788) = (v802, v796, v801);
														break 'b162;
													}
												} else {
													(v786, v787, v788) = (v736, v665, v735);
													break 'b162;
												}
											}
											v789 = bic_r(v737, v786);
											v790 = any(&v789);
											if v790 {
												(v923, v924, v925, v926, v927) = (v789, 0u32, v786, v787, v788);
												'l175: loop {
													'b183: {
														v928 = any(&v923);
														if v928 {
															v937 = clt_r(splat(v924 as u32), v492);
															v938 = and_r(v923, v937);
															v939 = any(&v938);
															if v939 {
																'b189: {
																	v943 = ne64(v621, splat64(0u64 as u64));
																	v944 = and_r(v938, v943);
																	v945 = any(&v944);
																	if v945 {
																		{ let mut b = bits(&v944); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v952 = { let c0: R<2> = splat(v924 as u32); i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v938[0], v938[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], c0[0], c0[1]) };
																	v953 = ceq_r(v952, R([vdupq_n_u32(0); 2]));
																	v954 = v953;
																	v955 = bic_r(v938, v954);
																	v956 = any(&v955);
																	if v956 {
																		v958 = { let c0: R<2> = splat(v924 as u32); i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v955[0], v955[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], c0[0], c0[1]) };
																		v959 = bsl_r(v955, v958, v953);
																		v962 = v959;
																		break 'b197;
																	} else {
																		v962 = v953;
																		break 'b197;
																	}
																}
																'b203: {
																	v963 = v962;
																	v964 = bic_r(v938, v963);
																	v965 = any(&v964);
																	if v965 {
																		v967 = { let c0: R<2> = splat(v924 as u32); i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v964[0], v964[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], c0[0], c0[1]) };
																		v969 = bsl_r(v964, ceq_r(v967, R([vdupq_n_u32(0); 2])), v962);
																		v972 = v969;
																		break 'b203;
																	} else {
																		v972 = v962;
																		break 'b203;
																	}
																}
																'b209: {
																	v973 = v972;
																	v974 = bic_r(v938, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = { let c0: R<2> = splat(v924 as u32); i3663aba74405b7ba(cx, fp.wrapping_add(37376), v974[0], v974[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], c0[0], c0[1], (-1i64 as i32)) };
																		v979 = bsl_r(v974, ceq_r(v977, R([vdupq_n_u32(0); 2])), v972);
																		v982 = v979;
																		break 'b209;
																	} else {
																		v982 = v972;
																		break 'b209;
																	}
																}
																'b217: {
																	v983 = v982;
																	v984 = and_r(v938, v983);
																	v985 = bic_r(v938, v984);
																	v986 = bic_r(v985, v925);
																	v987 = any(&v986);
																	if v987 {
																		v989 = { let c0: R<2> = splat(v924 as u32); let c1: R<4> = splat64(a4 as u64); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v986[0], v986[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], v506[0], v506[1], c1[0], c1[1], c1[2], c1[3], a5[0], a5[1], v926[0], v926[1]) };
																		v990 = bsl_r(v986, v989, v926);
																		if a3 {
																			v999 = bsl_r(v986, v989, v927);
																			v1000 = orr_r(v925, v986);
																			(v993, v994, v995) = (v1000, v990, v999);
																			break 'b217;
																		} else {
																			(v993, v994, v995) = (v925, v990, v927);
																			break 'b217;
																		}
																	} else {
																		(v993, v994, v995) = (v925, v926, v927);
																		break 'b217;
																	}
																}
																v996 = bic_r(v938, v993);
																v997 = any(&v996);
																if v997 {
																	v1003 = v924.wrapping_add(1u32);
																	(v923, v924, v925, v926, v927) = (v996, v1003, v993, v994, v995);
																	continue 'l175;
																} else {
																	(v930, v931, v932) = (v993, v994, v995);
																	break 'b183;
																}
															} else {
																(v930, v931, v932) = (v925, v926, v927);
																break 'b183;
															}
														} else {
															(v930, v931, v932) = (v925, v926, v927);
															break 'b183;
														}
													}
													v933 = bic_r(v789, v930);
													v934 = bsl_r(v933, v931, v932);
													v60 = v934;
													break 'b5;
												}
											} else {
												v60 = v788;
												break 'b5;
											}
										}
									} else {
										v60 = v735;
										break 'b5;
									}
								} else {
									v60 = v666;
									break 'b5;
								}
							}
						} else {
							v60 = v539;
							break 'b5;
						}
					} else {
						v60 = v457;
						break 'b5;
					}
				} else {
					v60 = v361;
					break 'b5;
				}
			} else {
				v60 = v91;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `chains_finish`'s chunk of every lane.
pub(super) unsafe fn id4ceba07d1d07a84(cx: Cx) {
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
	iac10a0dc14d7abb8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `rr_next`, called.
pub(super) unsafe extern "C" fn id51de71e2d537073(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(40u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = i46565b7634f117c8(cx, fp.wrapping_add(1536), v0[0], v0[1], v14[0], v14[1], v14[2], v14[3], v15[0], v15[1], v15[2], v15[3], v16[0], v16[1], v16[2], v16[3], a2[0], a2[1]);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = i46565b7634f117c8(cx, fp.wrapping_add(1536), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3], v15[0], v15[1], v15[2], v15[3], v19[0], v19[1], v19[2], v19[3], a1[0], a1[1]);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i3a0e522cecf660ef(cx, fp.wrapping_add(0), v0[0], v0[1], v7, a1[0], a1[1], a2[0], a2[1]);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `merge_places`'s chunk of every lane.
pub(super) unsafe fn id55ace09b0957f09(cx: Cx) {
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
	ib72305961b3094a0(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `intern_scan_inner`, called.
pub(super) unsafe extern "C" fn id568f9df25a6db07(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v13: R<2>;
	let mut v57: bool;
	let mut v58: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v146: R<2>;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v214: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v221: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v228: u32;
	let mut v231: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v147: R<2>;
	let mut v247: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: u64;
	let mut v258: u32;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: u64;
	let mut v281: u64;
	let mut v284: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v645: u64;
	let mut v646: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: u32;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v343: R<2>;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v372: u32;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v401: R<4>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v421: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v382: u32;
	let mut v383: R<4>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v460: u32;
	let mut v461: u32;
	let mut v464: i32;
	let mut v465: u64;
	let mut v468: i32;
	let mut v472: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v499: bool;
	let mut v485: R<2>;
	let mut v487: u32;
	let mut v488: R<4>;
	let mut v490: u32;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v398: u32;
	let mut v550: R<4>;
	let mut v551: R<4>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v501: R<2>;
	let mut v589: R<2>;
	let mut v590: u32;
	let mut v564: R<2>;
	let mut v565: u32;
	let mut v566: R<2>;
	let mut v503: u32;
	let mut v504: u32;
	let mut v505: u32;
	let mut v507: i32;
	let mut v508: u64;
	let mut v511: i32;
	let mut v513: i32;
	let mut v514: u32;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v527: u32;
	let mut v528: u32;
	let mut v530: i32;
	let mut v531: u64;
	let mut v534: i32;
	let mut v536: i32;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v545: u32;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v567: bool;
	let mut v601: R<4>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: bool;
	let mut v611: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v614: R<4>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v630: R<2>;
	let mut v576: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v580: u32;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v638: R<2>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v586: u32;
	v13 = k;
	v57 = false;
	v58 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(63488);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(46592), v13[0], v13[1], v80.wrapping_sub(v81));
	v84 = fla((fp as u64).wrapping_add(8704), 176);
	v85 = (l64(v84)[first(&v13) & 7] as u64);
	core::ptr::copy((v85 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v87 = i21caf6f2fed31640(cx, fp.wrapping_add(46592), v13[0], v13[1], a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46592), v13[0], v13[1], v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v78) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v13, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words2(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((fp as u64).wrapping_add(20992), 176);
			v151 = fla((fp as u64).wrapping_add(26624), 176);
			v152 = (fp as u64).wrapping_add(26624);
			v153 = (fp as u64).wrapping_add(59392);
			i1a8189406eec8395(cx, fp.wrapping_add(46592), v13[0], v13[1], v80, v95, v98, v152.wrapping_sub(v153));
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26624), &v13, 176);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v13[0], v13[1], v80, v158);
			v160 = (fp as u64).wrapping_add(32256);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (fp as u64).wrapping_add(32264);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v168 = (((v160.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v170 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v171 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v13[0], v13[1], v80, v170);
			v173 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v174 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v13[0], v13[1], v80, v173);
			v175 = fla((fp as u64).wrapping_add(21016), 176);
			v176 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v178 = lda_u32_o(add64(v176, splat64(332u64 as u64)), v13);
			v181 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v182 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v183 = sub_r(v178, splat(1u32 as u32));
			v184 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 176)) as *const u64).read_unaligned();
			v185 = (fp as u64).wrapping_add(34304);
			v186 = (fp as u64).wrapping_add(49152);
			i84fd98f5330245fa(cx, fp.wrapping_add(46592), v13[0], v13[1], v184, v183[0], v183[1], v185.wrapping_sub(v186));
			v189 = fla((fp as u64).wrapping_add(34304), 24);
			v190 = i2d00baf51ee00cac(cx, fp.wrapping_add(46592), v13[0], v13[1], v189[0], v189[1], v189[2], v189[3]);
			v191 = { let c0: R<4> = splat64(v160 as u64); if3e5561f28ba5938(cx, fp.wrapping_add(46592), v13[0], v13[1], c0[0], c0[1], c0[2], c0[3], v189[0], v189[1], v189[2], v189[3], v190[0], v190[1], v190[2], v190[3]) };
			v193 = ceq_r(v191, splat(4294967295u32 as u32));
			v194 = bic_r(v13, v193);
			v195 = bsl_r(v194, splat(0u32 as u32), v178);
			v196 = add_r(v195, splat(2u32 as u32));
			v198 = add_r(v196, mul_r(splat(2u32 as u32), v181));
			v199 = (fp as u64).wrapping_add(46592);
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v201 = (((v199 as u64)) as *const u64).read_unaligned();
			v202 = (fp as u64).wrapping_add(46600);
			v203 = (((v202 as u64)) as *const u32).read_unaligned();
			v207 = (((v201.wrapping_add(((v203.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v209 = (((v199 as u64)) as *const u64).read_unaligned();
			v210 = (((v202 as u64)) as *const u32).read_unaligned();
			v214 = (((v209.wrapping_add(((v210.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v216 = (((v199 as u64)) as *const u64).read_unaligned();
			v217 = (((v202 as u64)) as *const u32).read_unaligned();
			v221 = (((v216.wrapping_add(((v217.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v223 = (((v199 as u64)) as *const u64).read_unaligned();
			v224 = (((v202 as u64)) as *const u32).read_unaligned();
			v228 = (((v223.wrapping_add(((v224.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v231 = v228.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v235 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v239 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v241, v242, v243, v244, v245, v246) = (v13, 0u32, splat(if v57 { u32::MAX } else { 0 }), splat(if v57 { u32::MAX } else { 0 }), splat(v58 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v247 = any(&v241);
					if v247 {
						v251 = clt_r(splat(v242 as u32), v198);
						v252 = and_r(v241, v251);
						v253 = any(&v252);
						if v253 {
							'b24: {
								v256 = i82ce1e9af253c30d(cx, fp.wrapping_add(46592), v252[0], v252[1], v150[0], v150[1], v150[2], v150[3], v171, v195[0], v195[1], v198[0], v198[1], v242, v239, a30[0], a30[1], a31, a27);
								v258 = (v256.wrapping_shr(32u64 as u32) as u32);
								v261 = clt_r(a30, splat(((v256 as u32)) as u32));
								v262 = and_r(v252, v261);
								v263 = bic_r(v252, v261);
								v265 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v267 = ld_u32(base_on(&v262, 0u64.wrapping_add((v239 as u64))), ix_on(v262, a30), 4);
								v268 = bsl_r(v263, splat(4294967295u32 as u32), v267);
								v269 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v243);
								v270 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v244);
								v271 = bsl_r(v252, splat(4294967295u32 as u32), v245);
								v273 = cne_r(v268, splat(4294967295u32 as u32));
								v274 = and_r(v252, v273);
								v275 = any(&v274);
								if v275 {
									v278 = fla((fp as u64).wrapping_add(38656), 32);
									v279 = fla((fp as u64).wrapping_add(39680), 32);
									v280 = (fp as u64).wrapping_add(39680);
									v281 = (fp as u64).wrapping_add(54272);
									i3756fbad0bcd61ab(cx, fp.wrapping_add(46592), v274[0], v274[1], v150[0], v150[1], v150[2], v150[3], v171, v174, v195[0], v195[1], v268[0], v268[1], v280.wrapping_sub(v281));
									v284 = add64(v278, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(38656).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(39680).wrapping_add(0u64), iota(0), 32), &v274, 24);
									v288 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v290 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v292 = ld_u32(((fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v293 = bsl_r(v274, v288, v269);
									v294 = bsl_r(v274, v290, v270);
									v295 = bsl_r(v274, v292, v271);
									(v298, v299, v300) = (v293, v294, v295);
									break 'b24;
								} else {
									(v298, v299, v300) = (v269, v270, v271);
									break 'b24;
								}
							}
							'b27: {
								v301 = v298;
								v302 = and_r(v252, v301);
								v303 = bic_r(v252, v301);
								v304 = any(&v302);
								if v304 {
									v306 = fla((fp as u64).wrapping_add(38656), 32);
									v307 = i2d00baf51ee00cac(cx, fp.wrapping_add(46592), v302[0], v302[1], v306[0], v306[1], v306[2], v306[3]);
									v310 = v307;
									break 'b27;
								} else {
									v310 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v311 = bsl_w(v303, splat64(0u64 as u64), v310);
								if v304 {
									v313 = fla((fp as u64).wrapping_add(38656), 32);
									v314 = { let c0: R<4> = splat64(v160 as u64); if3e5561f28ba5938(cx, fp.wrapping_add(46592), v302[0], v302[1], c0[0], c0[1], c0[2], c0[3], v313[0], v313[1], v313[2], v313[3], v311[0], v311[1], v311[2], v311[3]) };
									v317 = v314;
									break 'b30;
								} else {
									v317 = splat(v58 as u32);
									break 'b30;
								}
							}
							v318 = bsl_r(v303, splat(4294967295u32 as u32), v317);
							v319 = and_r(v298, v299);
							v320 = ceq_r(v318, splat(4294967295u32 as u32));
							v321 = and_r(v319, v320);
							v322 = mul_r(splat(2u32 as u32), a30);
							v325 = add64(splat64(a28 as u64), mul64(cat_w(v322, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v326 = v321;
							v327 = bic_r(v252, v326);
							{ let i = words2(v322); stj_u32(v252, bsl_r(v327, splat(4294967295u32 as u32), v268), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v330 = add_r(v322, splat(1u32 as u32));
							v333 = add64(splat64(a28 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v334 = lo::<2, 4>(v311);
							{ let i = words2(v330); stj_u32(v252, v334, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v338, v339, v340) = (v252, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v341 = any(&v338);
									if v341 {
										v352 = and_r(v321, clt_r(splat(v339 as u32), a30));
										v355 = and_r(v352, ceq_r(v340, splat(4294967295u32 as u32)));
										v356 = and_r(v338, v355);
										v357 = any(&v356);
										if v357 {
											'b41: {
												v360 = 2u32.wrapping_mul(v339);
												v363 = a28.wrapping_add((((v360 as u64)).wrapping_mul(4u64)));
												v364 = (((v363 as u64)) as *const u32).read_unaligned();
												v365 = (v364 != 4294967295u32);
												if v365 {
													v372 = (((a28.wrapping_add((((v360.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v374 = bsl_r(v356, ceq_r(splat(v372 as u32), v334), splat(if v365 { u32::MAX } else { 0 }));
													v377 = v374;
													break 'b41;
												} else {
													v377 = splat(if v365 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v378 = v377;
												v379 = and_r(v356, v378);
												v380 = any(&v379);
												if v380 {
													v382 = (((v363 as u64)) as *const u32).read_unaligned();
													v383 = fla((fp as u64).wrapping_add(41984), 32);
													v384 = (fp as u64).wrapping_add(41984);
													v385 = (fp as u64).wrapping_add(54272);
													{ let c0: R<2> = splat(v382 as u32); i3756fbad0bcd61ab(cx, fp.wrapping_add(46592), v379[0], v379[1], v150[0], v150[1], v150[2], v150[3], v171, v174, v195[0], v195[1], c0[0], c0[1], v384.wrapping_sub(v385)) };
													v388 = fla((fp as u64).wrapping_add(38656), 32);
													v389 = ib37406516e621ac1(cx, fp.wrapping_add(46592), v379[0], v379[1], v383[0], v383[1], v383[2], v383[3], v388[0], v388[1], v388[2], v388[3]);
													v390 = bsl_r(v379, v389, v377);
													v393 = v390;
													break 'b47;
												} else {
													v393 = v377;
													break 'b47;
												}
											}
											v394 = v393;
											v395 = and_r(v356, v394);
											v396 = bsl_r(v395, splat(v339 as u32), v340);
											if v357 {
												v398 = v339.wrapping_add(1u32);
												(v338, v339, v340) = (v356, v398, v396);
												continue 'l31;
											} else {
												v343 = v396;
												break 'b36;
											}
										} else {
											v343 = v340;
											break 'b36;
										}
									} else {
										v343 = v340;
										break 'b36;
									}
								}
								'b42: {
									v345 = and_r(v321, ceq_r(v343, splat(4294967295u32 as u32)));
									v346 = v345;
									v347 = and_r(v252, v346);
									v348 = bic_r(v252, v346);
									v349 = any(&v347);
									if v349 {
										v401 = fla((fp as u64).wrapping_add(38656), 32);
										v402 = i32eeb65ce33452ec(cx, fp.wrapping_add(46592), v347[0], v347[1], v401[0], v401[1], v401[2], v401[3]);
										v405 = v402;
										break 'b42;
									} else {
										v405 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b49: {
									v406 = bsl_r(v348, splat(0u32 as u32), v405);
									v407 = bsl_r(v348, splat(0u32 as u32), splat(1u32 as u32));
									v408 = (fp as u64).wrapping_add(42240);
									v409 = (fp as u64).wrapping_add(49664);
									i7f14204c8602f79f(cx, fp.wrapping_add(46592), v252[0], v252[1], v407[0], v407[1], a30[0], a30[1], a31, a27, v408.wrapping_sub(v409));
									v412 = (fp as u64).wrapping_add(42752);
									i7f14204c8602f79f(cx, fp.wrapping_add(46592), v252[0], v252[1], v406[0], v406[1], a30[0], a30[1], a31, a27, v412.wrapping_sub(v409));
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v416 = (((v199 as u64)) as *const u64).read_unaligned();
									v417 = (((v202 as u64)) as *const u32).read_unaligned();
									v421 = (((v416.wrapping_add(((v417.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v423 = (((v199 as u64)) as *const u64).read_unaligned();
									v424 = (((v202 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v430 = (((v199 as u64)) as *const u64).read_unaligned();
									v431 = (((v202 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v436 = fla((fp as u64).wrapping_add(42240), 8);
									v437 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v440 = and_r(v345, clt_r(add_r(splat(v421 as u32), v437), splat(v214 as u32)));
									v441 = v440;
									v442 = and_r(v252, v441);
									v443 = fla((fp as u64).wrapping_add(42752), 8);
									v444 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v448 = and_r(v440, cle_r(add_r(add_r(splat(v428 as u32), v444), v406), splat(v221 as u32)));
									v449 = v448;
									v450 = and_r(v252, v449);
									v451 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v455 = and_r(v448, clt_r(add_r(splat(v435 as u32), v451), splat(v231 as u32)));
									v456 = and_r(v252, v455);
									v457 = any(&v456);
									if v457 {
										core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
										v460 = (((v202 as u64)) as *const u32).read_unaligned();
										v461 = v460.wrapping_add(88u32);
										v464 = (((v461 & ((!0u32)))) as i32);
										v465 = (((v199 as u64)) as *const u64).read_unaligned();
										v468 = (((v465.wrapping_add(((v461 as u64))) as u64)) as *const i32).read_unaligned();
										v472 = ((v464.wrapping_add(v468.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v428);
										v473 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v474 = add_r(splat(v472 as u32), v473);
										v475 = fla((fp as u64).wrapping_add(44800), 4);
										v476 = fla((fp as u64).wrapping_add(38664), 32);
										v477 = ld_u32(((fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let p = ((fp as u64).wrapping_add(44800)) as *mut u32; let v: R<2> = v477; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v456.0[r], v.0[r], o)); } }
										(v496, v497, v498) = (v456, v246, v474);
										'l48: loop {
											'b58: {
												v499 = any(&v496);
												if v499 {
													v550 = fla((fp as u64).wrapping_add(38656), 32);
													v551 = fla((fp as u64).wrapping_add(45056), 4);
													v552 = i1894aefb19cf4cdc(cx, fp.wrapping_add(46592), v496[0], v496[1], v550[0], v550[1], v550[2], v550[3], v475[0], v475[1], v475[2], v475[3], v551[0], v551[1], v551[2], v551[3]);
													v553 = bsl_r(v496, v552, v497);
													v554 = cne_r(v552, splat(0u32 as u32));
													v557 = and_r(v554, cne_r(v553, splat(4294967295u32 as u32)));
													v558 = and_r(v496, v557);
													v559 = any(&v558);
													if v559 {
														(v564, v565, v566) = (v558, 0u32, v498);
														'l60: loop {
															v567 = any(&v564);
															if v567 {
																v570 = clt_r(splat(v565 as u32), v553);
																v571 = and_r(v564, v570);
																v572 = any(&v571);
																if v572 {
																	v576 = bsl_r(v571, add_r(v566, splat(1u32 as u32)), v566);
																	v578 = add64(splat64(v168 as u64), cat_w(v566, R([vdupq_n_u32(0); 2])));
																	v579 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v580 = 8u32.wrapping_mul(v565);
																	{ let i = words2(v566); stj_u8(v571, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v579.0[r], vdupq_n_s32(-(((v580 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0xff)), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v572 {
																		v586 = v565.wrapping_add(1u32);
																		(v564, v565, v566) = (v571, v586, v576);
																		continue 'l60;
																	} else {
																		(v496, v497, v498) = (v558, v553, v576);
																		continue 'l48;
																	}
																} else {
																	(v496, v497, v498) = (v558, v553, v566);
																	continue 'l48;
																}
															} else {
																(v496, v497, v498) = (v558, v553, v566);
																continue 'l48;
															}
														}
													} else {
														v501 = v553;
														break 'b58;
													}
												} else {
													v501 = v497;
													break 'b58;
												}
											}
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v503 = (((v202 as u64)) as *const u32).read_unaligned();
											v504 = v503.wrapping_add(64u32);
											v505 = (!7u32);
											v507 = (((v504 & v505)) as i32);
											v508 = (((v199 as u64)) as *const u64).read_unaligned();
											v511 = (((v508.wrapping_add(((v504 as u64))) as u64)) as *const i32).read_unaligned();
											v513 = v507.wrapping_add(v511.wrapping_mul((8i64 as i32)));
											v514 = (v513 as u32);
											v515 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v518 = add_r(splat(v514 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v515)));
											v520 = add64(splat64(v168 as u64), cat_w(v518, R([vdupq_n_u32(0); 2])));
											v521 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words2(v518); stj_u64(v456, cat_w(add_r(add_r(splat(v428 as u32), v521), v406), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v527 = (((v202 as u64)) as *const u32).read_unaligned();
											v528 = v527.wrapping_add(72u32);
											v530 = (((v528 & v505)) as i32);
											v531 = (((v199 as u64)) as *const u64).read_unaligned();
											v534 = (((v531.wrapping_add(((v528 as u64))) as u64)) as *const i32).read_unaligned();
											v536 = v530.wrapping_add(v534.wrapping_mul((8i64 as i32)));
											v537 = (v536 as u32);
											v538 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v541 = add_r(splat(v537 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v538)));
											{ let i = words2(v541); stj_u64(v456, v311, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v545 = v207.wrapping_add(v421);
											v546 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v548 = bsl_r(v456, add_r(splat(v545 as u32), v546), splat(4294967295u32 as u32));
											(v481, v482) = (v548, v501);
											break 'b49;
										}
									} else {
										(v481, v482) = (splat(4294967295u32 as u32), v246);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v252, v481, |j| ((0u64.wrapping_add((v235 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v485 = bic_r(v252, v455);
									v487 = { let c0: R<2> = bsl_r(v485, splat(0u32 as u32), splat(1u32 as u32)); ie37235c5b47f07a6(cx, fp.wrapping_add(46592), v252[0], v252[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
									v488 = fla((fp as u64).wrapping_add(44800), 4);
									v490 = { let c0: R<2> = bsl_r(v485, splat(0u32 as u32), v406); ie37235c5b47f07a6(cx, fp.wrapping_add(46592), v252[0], v252[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
									{ let p = ((fp as u64).wrapping_add(44800)) as *mut u32; let v: R<2> = splat(v490 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v252.0[r], v.0[r], o)); } }
									v493 = and_r(v252, v109);
									v494 = any(&v493);
									if v494 {
										v589 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(44800)) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v590 = (((fp as u64).wrapping_add(44800).wrapping_add(first(&v493) as u64 * 4)) as *const u32).read_unaligned();
										ib3fd177f7ebf67ee(cx, fp.wrapping_add(46592), v493[0], v493[1], v160, v207, v421, v487, v435, v428, v590);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v597 = and_r(v298, cne_r(v300, splat(4294967295u32 as u32)));
									v598 = and_r(v252, v597);
									v599 = any(&v598);
									if v599 {
										'b70: {
											v601 = fla((fp as u64).wrapping_add(45056), 4);
											{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<2> = v318; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v598.0[r], v.0[r], o)); } }
											v605 = and_r(ceq_r(v299, R([vdupq_n_u32(0); 2])), v320);
											v606 = and_r(v598, v605);
											v607 = bic_r(v598, v605);
											v608 = any(&v606);
											if v608 {
												v614 = fla((fp as u64).wrapping_add(38656), 32);
												v615 = { let c0: R<4> = splat64(v160 as u64); if3e5561f28ba5938(cx, fp.wrapping_add(46592), v606[0], v606[1], c0[0], c0[1], c0[2], c0[3], v614[0], v614[1], v614[2], v614[3], v311[0], v311[1], v311[2], v311[3]) };
												v616 = cne_r(v615, splat(4294967295u32 as u32));
												v617 = v616;
												v618 = and_r(v606, v617);
												v619 = v207.wrapping_add(v421);
												v620 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v624 = and_r(v616, clt_r(v615, add_r(splat(v619 as u32), v620)));
												v625 = bic_r(v606, v624);
												{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<2> = bsl_r(v625, splat(0u32 as u32), v615); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v606.0[r], v.0[r], o)); } }
												v630 = v615;
												break 'b70;
											} else {
												v630 = v482;
												break 'b70;
											}
										}
										v631 = and_r(v607, v346);
										v632 = bic_r(v607, v346);
										{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<2> = v481; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v631.0[r], v.0[r], o)); } }
										v634 = and_r(v632, v326);
										v638 = ld_u32(base_on(&v634, 0u64.wrapping_add((v235 as u64))), ix_on(v634, v343), 4);
										{ let p = ((fp as u64).wrapping_add(45056)) as *mut u32; let v: R<2> = v638; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v634.0[r], v.0[r], o)); } }
										v641 = add64(splat64(v171 as u64), cat_w(v300, R([vdupq_n_u32(0); 2])));
										v642 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let i = words2(v300); stj_u32(v598, v642, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v611 = v630;
										break 'b67;
									} else {
										v611 = v482;
										break 'b67;
									}
								}
								(v241, v242, v243, v244, v245, v246) = (v252, v258, v298, v299, v300, v611);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v645 = v106.wrapping_add(380u64);
					v646 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 176)) as *const u32).read_unaligned();
					(((v645 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v646)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `phase_bloom_open`, called.
pub(super) unsafe extern "C" fn id5825daf0133601a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v77: u32;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v17 = add64(a0, splat64(184u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = i0a29032f14c1f890(cx, fp.wrapping_add(18432), v0[0], v0[1], v18[0], v18[1], v18[2], v18[3]);
	(v21, v22, v23) = (v0, 0u32, v7);
	'l1: loop {
		v24 = any(&v21);
		if v24 {
			v27 = clt_r(splat(v22 as u32), v19);
			v28 = and_r(v21, v27);
			v29 = any(&v28);
			if v29 {
				v33 = lda_u32(add64(a2, splat64(24u64 as u64)), v28);
				v36 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
				(v39, v40) = (v28, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v41 = any(&v39);
						if v41 {
							v56 = clt_r(v40, v36);
							v57 = and_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, mul_r(v40, splat(2u32 as u32)), v40);
								(v39, v40) = (v57, v62);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v43 = ia93618731c43fd51(cx, fp.wrapping_add(18432), v28[0], v28[1], a3, 1u32, 64u32, 64u32);
						v45 = { let c0: R<2> = mul_r(splat(8u32 as u32), v40); i4ea2373f728da1bc(cx, fp.wrapping_add(18432), v28[0], v28[1], a3, 1u32, c0[0], c0[1], 64u32) };
						v46 = ceq_r(v43, splat(4294967295u32 as u32));
						v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
						v50 = and_r(v28, v49);
						v51 = orr_r(v23, v50);
						v52 = bic_r(v28, v51);
						v53 = any(&v52);
						if v53 {
							i0742a80cc31d8fe5(cx, fp.wrapping_add(18432), v52[0], v52[1], a1, v43[0], v43[1], v45[0], v45[1], v40[0], v40[1], 8u32);
							v66 = lda_u64(v17, v52);
							v67 = { let c0: R<2> = splat(v22 as u32); i412eecac046176e0(cx, fp.wrapping_add(18432), v52[0], v52[1], v66[0], v66[1], v66[2], v66[3], c0[0], c0[1]) };
							v69 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v67));
							v71 = add64(splat64(a1 as u64), cat_w(v69, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v69); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v53 {
						v77 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v52, v77, v51);
						continue 'l1;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_tg_reduce64`, called.
pub(super) unsafe extern "C" fn id59615716ce1439a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v41: R<4>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: u32;
	let mut v66: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v85: u32;
	let mut v87: u64;
	let mut v89: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v111: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v116: u64;
	let mut v123: u64;
	let mut v118: i64;
	let mut v120: bool;
	let mut v131: u32;
	v3 = k;
	v14 = and_r(a2, splat(7));
	v15 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v16 = a3.checked_div(8u32).unwrap_or(0);
	(v18, v19) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v20 = lo::<2, 4>(v18);
			v21 = (v19 & 7u32);
			v22 = { let (_d, _v, _k) = ((v21) as u32, v20, v3); match _d { 1 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_v.0[r]); r += 1; } R(_o) }), 2 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_v.0[r]); r += 1; } R(_o) }), 4 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _k.0[r ^ 1]; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _v.0[r ^ 1]; r += 1; } R(_o) }), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v25 = { let (_d, _v, _k) = ((v21) as u32, (lo::<2, 4>(shr64(v18, (32u64 as u32) % 64))), v3); match _d { 1 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor1_u32(_v.0[r]); r += 1; } R(_o) }), 2 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_k.0[r]); r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshuf_xor2_u32(_v.0[r]); r += 1; } R(_o) }), 4 => and_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _k.0[r ^ 1]; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = _v.0[r ^ 1]; r += 1; } R(_o) }), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v27 = shl64(cat_w(v25, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v29 = orr_r(v27, cat_w(v22, R([vdupq_n_u32(0); 2])));
			v30 = (a0 == 0u32);
			if v30 {
				v34 = add64(v18, v29);
				v41 = v34;
				break 'b4;
			} else {
				v36 = v18;
				v38 = lt64s(v36, v29);
				if ((a0 == 1u32)) {
					v44 = v38;
					v45 = bic_r(v3, v44);
					v46 = bsl_w(v45, v29, v18);
					v41 = v46;
					break 'b4;
				} else {
					v48 = v38;
					v49 = bic_r(v3, v48);
					v50 = bsl_w(v49, v18, v29);
					v41 = v50;
					break 'b4;
				}
			}
		}
		'b11: {
			v42 = any(&v3);
			if v42 {
				v52 = v19.wrapping_shl(1u32 as u32);
				if v42 {
					if ((v52 < 8u32)) {
						(v18, v19) = (v41, v52);
						continue 'l1;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			} else {
				break 'b11;
			}
		}
		'b16: {
			if ((v16 <= 1u32)) {
				v66 = v41;
				break 'b16;
			} else {
				'b19: {
					v62 = ceq_r(v14, splat(0u32 as u32));
					v63 = and_r(v3, v62);
					v64 = any(&v63);
					if v64 {
						v68 = mul_r(splat(2u32 as u32), v15);
						v71 = add64(splat64(a4 as u64), mul64(cat_w(v68, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						stg_u32_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v68, 4, v63, (lo::<2, 4>(v41)));
						v74 = add_r(v68, splat(1u32 as u32));
						v77 = add64(splat64(a4 as u64), mul64(cat_w(v74, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						stg_u32_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v74, 4, v63, (lo::<2, 4>(shr64(v41, (32u64 as u32) % 64))));
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b23: {
					v85 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v87 = ((v85 as u64)).wrapping_shl(32u64 as u32);
					v89 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v91 = (v87 | ((v89 as u64)));
					if ((1u32 < v16)) {
						(v94, v95) = (v91, 1u32);
						'l22: loop {
							'b26: {
								v96 = 2u32.wrapping_mul(v95);
								v101 = (((a4.wrapping_add((((v96.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v103 = ((v101 as u64)).wrapping_shl(32u64 as u32);
								v107 = (((a4.wrapping_add((((v96 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v109 = (v103 | ((v107 as u64)));
								if v30 {
									v116 = v94.wrapping_add(v109);
									v123 = v116;
									break 'b26;
								} else {
									v118 = (v94 as i64);
									v120 = (v118 < ((v109 as i64)));
									if ((a0 == 1u32)) {
										if v120 {
											v123 = v94;
											break 'b26;
										} else {
											v123 = v109;
											break 'b26;
										}
									} else {
										if v120 {
											v123 = v109;
											break 'b26;
										} else {
											v123 = v94;
											break 'b26;
										}
									}
								}
							}
							if v42 {
								v131 = v95.wrapping_add(1u32);
								if v42 {
									if ((v131 < v16)) {
										(v94, v95) = (v123, v131);
										continue 'l22;
									} else {
										v111 = v123;
										break 'b23;
									}
								} else {
									v111 = v123;
									break 'b23;
								}
							} else {
								v111 = v123;
								break 'b23;
							}
						}
					} else {
						v111 = v91;
						break 'b23;
					}
				}
				v66 = splat64(v111 as u64);
				break 'b16;
			}
		}
		return v66;
	}
}

/// `k0_index_for`, called.
pub(super) unsafe extern "C" fn id59983f382817166(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

