//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic93f7519037c6907(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v384: bool;
	let mut v443: R<2>;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<2>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v173: u64;
	let mut v174: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v484: R<2>;
	let mut v485: u64;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v492: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v407: R<1>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v518: u64;
	let mut v519: u64;
	let mut v493: R<2>;
	let mut v495: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v212: u64;
	let mut v213: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v419: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: u64;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v231: bool;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v552: u64;
	let mut v553: u64;
	let mut v557: u64;
	let mut v558: u64;
	let mut v621: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v440: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v632: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v570: bool;
	let mut v635: R<2>;
	let mut v636: u64;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v633: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v255: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v643: u64;
	let mut v644: u64;
	let mut v648: u64;
	let mut v649: u64;
	let mut v662: bool;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v683: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v314: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v692: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v745: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v618: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v752: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v707: R<1>;
	let mut v760: R<2>;
	let mut v761: u64;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: bool;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: bool;
	let mut v768: u64;
	let mut v769: u64;
	let mut v773: u64;
	let mut v774: u64;
	let mut v783: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v798: bool;
	let mut v789: R<1>;
	let mut v790: bool;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v923: R<1>;
	let mut v924: u32;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v728: R<1>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: u64;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v928: bool;
	let mut v819: u64;
	let mut v820: u64;
	let mut v824: u64;
	let mut v825: u64;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v835: R<1>;
	let mut v836: u32;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v840: bool;
	let mut v949: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: bool;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v861: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v967: R<1>;
	let mut v969: R<1>;
	let mut v972: R<1>;
	let mut v872: R<1>;
	let mut v874: R<1>;
	let mut v877: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v882: R<1>;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: bool;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v989: R<1>;
	let mut v990: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1003: u32;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v911: R<1>;
	let mut v912: bool;
	let mut v918: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v32 = add64(a0, splat64(184u64 as u64));
		v33 = lda_u64(v32, v3);
		v34 = add64(a0, splat64(176u64 as u64));
		v35 = lda_u64(v34, v3);
		v39 = lda_u32_o(add64(v35, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v40 = idebbd5fad8a1e61e(cx, fp.wrapping_add(37376), v3, v33, v39);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v47 = lda_u64(v34, v44);
				v49 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32_o(add64(v47, v49), v44);
				v55 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(R([{ let r = 0usize; vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
						v80 = i83eeb6bbc168058a(cx, fp.wrapping_add(37376), v56, a0, a1, v40, v66, v78);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(37376), v56, v81, v82, v40);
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
									v108 = i5bd5847038851d74(cx, fp.wrapping_add(37376), v98, a0, a1, a2, v83, a3, splat64(a4 as u64), splat(a5 as u32), splat(0u32 as u32));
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
						v121 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
						v122 = lda_u64(v32, v105);
						v129 = lda_u32_o(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v105);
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
												i65e65f30ed254d82(cx, fp.wrapping_add(46592), v147, a0, v129, v173.wrapping_sub(v174));
												break 'b45;
											} else {
												v178 = (fp as u64).wrapping_add(43264);
												v179 = (fp as u64).wrapping_add(55296);
												i74545e635a39fc7e(cx, fp.wrapping_add(46592), v147, v166, v129, v178.wrapping_sub(v179));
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
								v154 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(37376), v136, v153, v82, v40);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v187 = lda_u64(v67, v162);
									v188 = lda_u64(v67, v162);
									v190 = lda_u32_o(add64(v188, splat64(324u64 as u64)), v162);
									v197 = lda_u32_o(add64(v187, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v162);
									v200 = bsl_r(v162, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v160);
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
									ic37d843eea7eb416(cx, fp.wrapping_add(37376), v136, a0, a1, a2, v40, v80, v212.wrapping_sub(v213));
									break 'b58;
								} else {
									v217 = (fp as u64).wrapping_add(24320);
									v218 = (fp as u64).wrapping_add(72192);
									i44a1194d29c2392e(cx, fp.wrapping_add(37376), v136, v206, a1, a2, v40, v80, v217.wrapping_sub(v218));
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							ifedd88c1629030f6(cx, fp.wrapping_add(37376), v136, a0, a1, v204, v40, v154);
							v224 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v136, v204);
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
															v262 = ieeeea5f808201476(cx, fp.wrapping_add(37376), v251, a0, v129, v227);
															v264 = bsl_r(v251, ceq_r(v262, R([vdupq_n_u32(0); 1])), v249);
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
													v270 = i79bfff2d63836882(cx, fp.wrapping_add(37376), v259, a0, a1, a2, v40, v80, v227);
													v272 = ceq_r(v270, R([vdupq_n_u32(0); 1]));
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
																v293 = i420db4b00f71b111(cx, fp.wrapping_add(37376), v288, a0, v292, v82, v40, v154, v80, v227, v203);
																v295 = bsl_r(v288, ceq_r(v293, R([vdupq_n_u32(0); 1])), v286);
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
															v306 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v303, a0, a1, a2, v227, splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v229);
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
												v314 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v283, v204);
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
											v324 = i5bd5847038851d74(cx, fp.wrapping_add(37376), v319, a0, a1, a2, v154, a3, splat64(a4 as u64), splat(a5 as u32), v234);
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
					v334 = i06eb4fff08c6e271(cx, fp.wrapping_add(37376), v93, v332, v333, v40);
					v336 = cne_r(v334, splat(4294967295u32 as u32));
					v337 = and_r(v93, v336);
					v338 = any(&v337);
					if v338 {
						v341 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v337, 56);
						v343 = fla((fp as u64).wrapping_add(37384), 56);
						v344 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v349 = lda_u32_o(add64(v344, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v334)), R([vdupq_n_u32(0); 1]))), v337);
						v350 = i912142b582c92c20(cx, fp.wrapping_add(37376), v337, v333, v334);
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
							v375 = lda_u32_o(add64(v368, mul64(cat_w(add_r(v370, v334), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v356);
							v376 = i1a9b9e697edaab4d(cx, fp.wrapping_add(45568), v356, a0, v375);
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
												v399 = i7078b09201ec8cd3(cx, fp.wrapping_add(37376), v395, a0);
												v401 = ne64(v399, splat64(0u64 as u64));
												v402 = and_r(v395, v401);
												v403 = any(&v402);
												if v403 {
													{ let mut b = bits(&v402); if b != 0 { let a = l64(add64(v399, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v410 = if5d2bb425b5f4d96(cx, fp.wrapping_add(37376), v395, a0, a1, a2, v376, v380);
												v412 = ceq_r(v410, R([vdupq_n_u32(0); 1]));
												v413 = and_r(v395, v412);
												v414 = bic_r(v395, v413);
												v415 = bic_r(v414, v381);
												v416 = any(&v415);
												if v416 {
													v419 = lda_u64(add64(v376, splat64(600u64 as u64)), v415);
													v425 = lda_u32(add64(v376, add64(v419, cat_w(mul_r(splat(4u32 as u32), v380), R([vdupq_n_u32(0); 1])))), v415);
													v426 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v415, a0, a1, a2, v380, v425, splat64(a4 as u64), splat(a5 as u32), v382);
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
					v455 = ceq_r(orr_r(v447, ceq_r(v451, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v456 = and_r(v363, v455);
					v457 = bsl_r(v456, splat(0u32 as u32), v361);
					v458 = orr_r(v360, v456);
					v459 = bic_r(v363, v458);
					v460 = any(&v459);
					if v460 {
						'b51: {
							v463 = lda_u64(v32, v459);
							v464 = mul_r(splat(8u32 as u32), v40);
							v470 = lda_u32_o(add64(v463, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v459);
							v471 = lda_u64(v32, v459);
							v477 = lda_u32_o(add64(v471, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v459);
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
										i65e65f30ed254d82(cx, fp.wrapping_add(46592), v480, a0, v470, v513.wrapping_sub(v514));
										break 'b55;
									} else {
										v518 = (fp as u64).wrapping_add(43264);
										v519 = (fp as u64).wrapping_add(55296);
										i74545e635a39fc7e(cx, fp.wrapping_add(46592), v480, v485, v470, v518.wrapping_sub(v519));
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
							v499 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v495.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
							v500 = bic_r(v459, v499);
							v502 = bsl_r(v500, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v503 = i255f2cd8f659a241(cx, fp.wrapping_add(37376), v459, a0, a1);
							v504 = v502;
							v505 = i14fbdaee46a13fb4(cx, fp.wrapping_add(37376), v459, v333, v504, v503);
							v506 = sub_r(R([vdupq_n_u32(0); 1]), v504);
							v507 = i14fbdaee46a13fb4(cx, fp.wrapping_add(37376), v459, v333, v506, v503);
							v509 = ceq_r(v477, splat(4294967295u32 as u32));
							v510 = and_r(v459, v509);
							v511 = any(&v510);
							if v511 {
								v529 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 1])));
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
											ia388d1c4fd47638b(cx, fp.wrapping_add(37376), v533, a0, v470, v552.wrapping_sub(v553));
											break 'b76;
										} else {
											v557 = (fp as u64).wrapping_add(24576);
											v558 = (fp as u64).wrapping_add(55296);
											ia4566d0e3873dd41(cx, fp.wrapping_add(37376), v533, v545, v470, v557.wrapping_sub(v558));
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v533, 368);
									v563 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v533, v543);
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
														v585 = i79bfff2d63836882(cx, fp.wrapping_add(37376), v581, a0, a1, a2, v40, v470, v566);
														v586 = ceq_r(v585, R([vdupq_n_u32(0); 1]));
														v587 = v586;
														v588 = bic_r(v581, v587);
														v589 = any(&v588);
														if v589 {
															v592 = i8ada32259bb4ce8e(cx, fp.wrapping_add(37376), v588, a0, a1, a2, v40, v566, (-1i64 as i32));
															v594 = bsl_r(v588, ceq_r(v592, R([vdupq_n_u32(0); 1])), v586);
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
															v604 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v601, a0, a1, a2, v566, v506, splat64(a4 as u64), splat(a5 as u32), v568);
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
														v618 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v611, v543);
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
								v621 = i7078b09201ec8cd3(cx, fp.wrapping_add(37376), v540, a0);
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
												i65e65f30ed254d82(cx, fp.wrapping_add(46592), v628, a0, v477, v643.wrapping_sub(v644));
												break 'b103;
											} else {
												v648 = (fp as u64).wrapping_add(43264);
												v649 = (fp as u64).wrapping_add(55296);
												i74545e635a39fc7e(cx, fp.wrapping_add(46592), v628, v636, v477, v648.wrapping_sub(v649));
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
													{ let mut b = bits(&v678); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v686 = ieeeea5f808201476(cx, fp.wrapping_add(37376), v672, a0, v477, v658);
												v687 = ceq_r(v686, R([vdupq_n_u32(0); 1]));
												v688 = v687;
												v689 = bic_r(v672, v688);
												v690 = any(&v689);
												if v690 {
													v692 = i79bfff2d63836882(cx, fp.wrapping_add(37376), v689, a0, a1, a2, v40, v477, v658);
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 1])), v687);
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
													v702 = i8ada32259bb4ce8e(cx, fp.wrapping_add(37376), v699, a0, a1, a2, v40, v658, (1i64 as i32));
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 1])), v697);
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
													v714 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v711, a0, a1, a2, v658, v504, splat64(a4 as u64), splat(a5 as u32), v660);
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
									v733 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 1])));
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
																i65e65f30ed254d82(cx, fp.wrapping_add(37376), v756, a0, v744, v768.wrapping_sub(v769));
																break 'b160;
															} else {
																v773 = (fp as u64).wrapping_add(13312);
																v774 = (fp as u64).wrapping_add(46080);
																i74545e635a39fc7e(cx, fp.wrapping_add(37376), v756, v761, v744, v773.wrapping_sub(v774));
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
																			i65e65f30ed254d82(cx, fp.wrapping_add(37376), v806, a0, v793, v819.wrapping_sub(v820));
																			break 'b180;
																		} else {
																			v824 = (fp as u64).wrapping_add(15872);
																			v825 = (fp as u64).wrapping_add(46080);
																			i74545e635a39fc7e(cx, fp.wrapping_add(37376), v806, v812, v793, v824.wrapping_sub(v825));
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v806, 80);
																	v831 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v832 = bsl_r(v806, v831, v794);
																	v833 = i13888049e247ea3d(cx, fp.wrapping_add(37376), v806, v810);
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
																							{ let mut b = bits(&v856); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v864 = i3b70be8b9d264fa5(cx, fp.wrapping_add(37376), v850, a0, v810, splat(v836 as u32));
																						v865 = ceq_r(v864, splat(4294967295u32 as u32));
																						v867 = orr_r(v865, cge_r(v864, v492));
																						v868 = v867;
																						v869 = bic_r(v850, v868);
																						v870 = any(&v869);
																						if v870 {
																							v872 = ieeeea5f808201476(cx, fp.wrapping_add(37376), v869, a0, v832, v864);
																							v874 = bsl_r(v869, ceq_r(v872, R([vdupq_n_u32(0); 1])), v867);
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
																							v882 = i79bfff2d63836882(cx, fp.wrapping_add(37376), v879, a0, a1, a2, v40, v470, v864);
																							v884 = bsl_r(v879, ceq_r(v882, R([vdupq_n_u32(0); 1])), v877);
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
																							v892 = i8ada32259bb4ce8e(cx, fp.wrapping_add(37376), v889, a0, a1, a2, v40, v864, (-1i64 as i32));
																							v894 = bsl_r(v889, ceq_r(v892, R([vdupq_n_u32(0); 1])), v887);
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
																							v904 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v901, a0, a1, a2, v864, v506, splat64(a4 as u64), splat(a5 as u32), v838);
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
																		{ let mut b = bits(&v944); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v952 = ieeeea5f808201476(cx, fp.wrapping_add(37376), v938, a0, v470, splat(v924 as u32));
																	v953 = ceq_r(v952, R([vdupq_n_u32(0); 1]));
																	v954 = v953;
																	v955 = bic_r(v938, v954);
																	v956 = any(&v955);
																	if v956 {
																		v958 = ieeeea5f808201476(cx, fp.wrapping_add(37376), v955, a0, v477, splat(v924 as u32));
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
																		v967 = i79bfff2d63836882(cx, fp.wrapping_add(37376), v964, a0, a1, a2, v40, v470, splat(v924 as u32));
																		v969 = bsl_r(v964, ceq_r(v967, R([vdupq_n_u32(0); 1])), v962);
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
																		v977 = i8ada32259bb4ce8e(cx, fp.wrapping_add(37376), v974, a0, a1, a2, v40, splat(v924 as u32), (-1i64 as i32));
																		v979 = bsl_r(v974, ceq_r(v977, R([vdupq_n_u32(0); 1])), v972);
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
																		v989 = id09d285dfbe573e3(cx, fp.wrapping_add(37376), v986, a0, a1, a2, splat(v924 as u32), v506, splat64(a4 as u64), splat(a5 as u32), v926);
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

/// `ch_reads_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic974b4208501f764(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	'b5: {
		v2 = k;
		v5 = (l64(a0)[first(&v2) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v2, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u32(add64(a0, splat64(436u64 as u64)), v2);
			v14 = eq64(a1, cat_w(v12, R([vdupq_n_u32(0); 1])));
			v15 = v14;
			v16 = bic_r(v2, v15);
			v17 = any(&v16);
			if v17 {
				v24 = lda_u32(add64(a0, splat64(440u64 as u64)), v16);
				v27 = bsl_r(v16, eq64(a1, cat_w(v24, R([vdupq_n_u32(0); 1]))), v14);
				v21 = v27;
				break 'b5;
			} else {
				v21 = v14;
				break 'b5;
			}
		} else {
			v19 = i52b4a07ff3b4ea73(cx, fp.wrapping_add(0), v2, v5, a1);
			v21 = v19;
			break 'b5;
		}
	}
	return v21;
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic98723295cd77465(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = i3da52405010071fc(cx, fp.wrapping_add(20480), v98, v48, v102);
				i83043dc7b5b1af72(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(8u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic994982f6fc7e67b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<1>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
		v11 = (words1(v10)[first(&v3) & 7] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); if b != 0 { let x = (v12.wrapping_sub(v21) as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9ac3604dd349e01(cx: Cx) {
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
	idf550c2c6d77409f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c484560956f021(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>, a5: u64) {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	'b3: {
		v0 = k;
		v15 = mul_r(splat(8u32 as u32), a2);
		v21 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v23 = i1a9b9e697edaab4d(cx, fp.wrapping_add(23552), v0, a0, (lo::<1, 2>(v21)));
		v29 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v35 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v37 = i1a9b9e697edaab4d(cx, fp.wrapping_add(23552), v0, a0, (lo::<1, 2>(v35)));
		v43 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v49 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v55 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v57 = i1a9b9e697edaab4d(cx, fp.wrapping_add(23552), v0, a0, (lo::<1, 2>(v55)));
		v58 = (l64(v23)[first(&v0) & 7] as u64);
		v60 = eq64(v23, splat64(v58 as u64));
		v61 = bic_r(v0, v60);
		v62 = (l64(v37)[first(&v0) & 7] as u64);
		v64 = eq64(v37, splat64(v62 as u64));
		v65 = bic_r(v0, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(v57)[first(&v0) & 7] as u64);
		v69 = eq64(v57, splat64(v67 as u64));
		v70 = bic_r(v0, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a3)[first(&v0) & 7] as u64);
		v74 = eq64(a3, splat64(v72 as u64));
		v75 = bic_r(v0, v74);
		v76 = orr_r(v71, v75);
		v77 = any(&v76);
		if v77 {
			v79 = (fp as u64).wrapping_add(6656);
			v80 = (fp as u64).wrapping_add(31232);
			i4bd902fb9536e9ec(cx, fp.wrapping_add(23552), v0, v23, v29, v37, v43, v49, v57, a3, v79.wrapping_sub(v80));
			break 'b3;
		} else {
			v84 = (fp as u64).wrapping_add(6656);
			v85 = (fp as u64).wrapping_add(31232);
			if51a30e0951d87b8(cx, fp.wrapping_add(23552), v0, v58, v29, v62, v43, v49, v67, v72, v84.wrapping_sub(v85));
			break 'b3;
		}
	}
	v89 = fla((fp as u64).wrapping_add(6688), 176);
	stj_u64(v0, a4, |j| (((fp as u64).wrapping_add(6688)).wrapping_add(j as u64 * 176)) as *mut u8);
	v91 = fla((fp as u64).wrapping_add(6656), 176);
	v92 = fla((fp as u64).wrapping_add(17920), 176);
	cpyb((fp as u64).wrapping_add(17920).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 176);
	return ;
}

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica005f69ee6ccaf2(cx: Cx) {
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
	i73034d251428c14e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica071c308dd8474e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<1, 2>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<1, 2>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i9956ea2efa0fd20d(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i7d75390afe33e9a3(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `change_rows_change`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica564f4eeaa348c7(cx: Cx) {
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
	i3baa523ef349cd83(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica7f1b1a514bb6ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = iaadc88d09790bfe9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab006c3ae76c5e8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i366e7bb7bec26e91(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `ukl_tg_exclusive_sum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icabe9f72f5ce9c33(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64, a4: u64) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v110: u32;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v98: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: u32;
	let mut v121: u32;
	v1 = k;
	v11 = and_r(a1, splat(7));
	v12 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-3)) }]);
	v13 = a2.checked_div(8u32).unwrap_or(0);
	if ((v13 <= 1u32)) {
		v16 = fla((fp as u64).wrapping_add(2048), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v18 = i78456db420fd9997(cx, fp.wrapping_add(6144), v1, a0, v11);
		v19 = { let (mut _a, mut _ka) = ([0u32; 8], [0u32; 8]); vst1q_u32(_a.as_mut_ptr(), v18.0[0]); vst1q_u32(_ka.as_mut_ptr(), v1.0[0]); splat(if _ka[7] != 0 { _a[7] } else { 0 }) };
		{ let v = v19; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v21 = fla((fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v18, a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v24 = fla((fp as u64).wrapping_add(1796), 8);
		v25 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(8 * r)) }]);
		stj_u32(v1, v25, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v31 = fla((fp as u64).wrapping_add(2048), 4);
			v32 = i78456db420fd9997(cx, fp.wrapping_add(4608), v1, a0, v11);
			{ let v = v32; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v35 = ceq_r(v11, splat(7u32 as u32));
			v36 = and_r(v1, v35);
			v37 = any(&v36);
			if v37 {
				v41 = add64(splat64(a3 as u64), mul64(cat_w(v12, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				{ let i = words1(v12); stj_u32(v36, v42, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v13 <= 8u32)) {
				v50 = clt_r(v11, splat(v13 as u32));
				v51 = and_r(v1, v50);
				v52 = bic_r(v1, v50);
				v56 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v11.0[r], v51.0[r]) }]);
				v57 = bsl_r(v52, splat(0u32 as u32), v56);
				v58 = i78456db420fd9997(cx, fp.wrapping_add(4608), v1, v57, v11);
				v59 = fla((fp as u64).wrapping_add(1792), 8);
				v60 = sub_r(v58, v57);
				v62 = { let v = words1(v60); let l = words1(and_r(v12, splat(7u32 as u32))); let b = bits(&v1); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
				v63 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				stj_u32(v1, sub_r(add_r(v62, v63), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v67 = fla((fp as u64).wrapping_add(1796), 8);
				v68 = { let (mut _a, mut _ka) = ([0u32; 8], [0u32; 8]); vst1q_u32(_a.as_mut_ptr(), v58.0[0]); vst1q_u32(_ka.as_mut_ptr(), v1.0[0]); splat(if _ka[7] != 0 { _a[7] } else { 0 }) };
				stj_u32(v1, v68, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				'b13: {
					v72 = ceq_r(a1, splat(0u32 as u32));
					v73 = and_r(v1, v72);
					v74 = any(&v73);
					if v74 {
						'b16: {
							if v74 {
								if ((0u32 < v13)) {
									(v101, v102) = (0u32, 0u32);
									'l17: loop {
										v105 = a3.wrapping_add((((v101 as u64)).wrapping_mul(4u64)));
										v106 = (((v105 as u64)) as *const u32).read_unaligned();
										(((v105 as u64)) as *mut u32).write_unaligned(v102);
										v108 = v102.wrapping_add(v106);
										if v74 {
											v121 = v101.wrapping_add(1u32);
											if v74 {
												if ((v121 < v13)) {
													(v101, v102) = (v121, v108);
													continue 'l17;
												} else {
													v110 = v108;
													break 'b16;
												}
											} else {
												v110 = v108;
												break 'b16;
											}
										} else {
											v110 = v108;
											break 'b16;
										}
									}
								} else {
									v110 = 0u32;
									break 'b16;
								}
							} else {
								v110 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v110);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v85 = fla((fp as u64).wrapping_add(1792), 8);
				v89 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v12.0[r], v1.0[r]) }]);
				v90 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				stj_u32(v1, sub_r(add_r(v89, v90), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v94 = fla((fp as u64).wrapping_add(1796), 8);
				v98 = (((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v98 as u32), |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v77 = fla((fp as u64).wrapping_add(1792), 8);
		v78 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb298f4cad27431f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: u32;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v204: u64;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(82944);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(66048), v5, v55.wrapping_sub(v56));
	v59 = fla((fp as u64).wrapping_add(7936), 176);
	v60 = (l64(v59)[first(&v5) & 7] as u64);
	core::ptr::copy((v60 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(66048), v5, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(66048), v5, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v53) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v5, v103);
			v105 = bic_r(v5, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(86016);
					i141ad6184d17b940(cx, fp.wrapping_add(66048), v105, v55, v70, v73, false, v109.wrapping_sub(v110));
					v114 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = v70.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(66048), v105, v55, v116);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = (fp as u64).wrapping_add(33792);
					v120 = (fp as u64).wrapping_add(69120);
					i4cdf4086ec01e68d(cx, fp.wrapping_add(66048), v105, v117, v114, v119.wrapping_sub(v120));
					v124 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v126 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v128 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v129 = (((v115 as u64)) as *const u32).read_unaligned();
					v130 = i3da52405010071fc(cx, fp.wrapping_add(66048), v105, v55, v129);
					v132 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v133 = i3da52405010071fc(cx, fp.wrapping_add(66048), v105, v55, v132);
					v134 = fla((fp as u64).wrapping_add(66048), 64);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v136 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v138 = lda_u32_o(add64(v136, splat64(4u64 as u64)), v105);
					v139 = fla((fp as u64).wrapping_add(38144), 104);
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79872);
					i3507edff0aca6a98(cx, fp.wrapping_add(66048), v105, splat64(v133 as u64), v108, v138, v140.wrapping_sub(v141));
					v145 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v147 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v105, 64);
					v151 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v153 = lda_u32_o(add64(v151, splat64(0u64 as u64)), v105);
					v155 = lda_u32_o(add64(v124, splat64(24u64 as u64)), v105);
					v157 = clt_r(v155, v153);
					v158 = bic_r(v105, v157);
					v159 = bsl_r(v158, splat(0u32 as u32), v153);
					v161 = clt_r(v96, v159);
					v162 = and_r(v105, v161);
					v163 = bic_r(v105, v161);
					v164 = any(&v162);
					if v164 {
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v168 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v169 = fla((fp as u64).wrapping_add(66072), 64);
						v170 = ld_u32(((fp as u64).wrapping_add(66072)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(66092), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(66092)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(68608), 16);
						stj_u64(v162, v168, |j| (((fp as u64).wrapping_add(68608).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v170, |j| (((fp as u64).wrapping_add(68608).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v162, v172, |j| (((fp as u64).wrapping_add(68608).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(45056), 16);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(68608), &v162, 16);
						cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v162, 64);
						v183 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
						v185 = lda_u32_o(add64(v183, splat64(0u64 as u64)), v162);
						v186 = (((fp as u64).wrapping_add(33792).wrapping_add(16u64).wrapping_add(first(&v162) as u64 * 64)) as *const u32).read_unaligned();
						i8552b170402982d9(cx, fp.wrapping_add(66048), v162, v180, v124, 24u32, v124, v186, v128, v185, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v163);
				if v190 {
					v192 = fla((fp as u64).wrapping_add(54784), 288);
					v193 = (fp as u64).wrapping_add(54784);
					v194 = (fp as u64).wrapping_add(91136);
					i7ad71fba7295f190(cx, fp.wrapping_add(66048), v163, v108, splat64(v130 as u64), v193.wrapping_sub(v194));
					v197 = fla((fp as u64).wrapping_add(45568), 288);
					v198 = (fp as u64).wrapping_add(45568);
					v199 = (fp as u64).wrapping_add(88064);
					ie6f33e72848d5d5b(cx, fp.wrapping_add(66048), v163, v139, v192, splat64(v130 as u64), v198.wrapping_sub(v199));
					v202 = fla((fp as u64).wrapping_add(64000), 20);
					v203 = (fp as u64).wrapping_add(64000);
					v204 = (fp as u64).wrapping_add(75776);
					if99bbad6d82e66d7(cx, fp.wrapping_add(66048), v163, v108, v203.wrapping_sub(v204));
					v207 = ld_u32(((fp as u64).wrapping_add(64000)) as *const u8, iota(0), 20);
					v208 = fla((fp as u64).wrapping_add(64768), 20);
					v209 = (fp as u64).wrapping_add(64768);
					if99bbad6d82e66d7(cx, fp.wrapping_add(66048), v163, v108, v209.wrapping_sub(v204));
					v213 = ld_u32(((fp as u64).wrapping_add(64768).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v214 = add_r(v207, v213);
					cpyb((fp as u64).wrapping_add(66048), (fp as u64).wrapping_add(33792), &v163, 64);
					v216 = ld_u64(((fp as u64).wrapping_add(66048)) as *const u8, iota(0), 64);
					v218 = lda_u32_o(add64(v216, splat64(4u64 as u64)), v163);
					v219 = mul_r(v214, v218);
					i069fbf9da35d0074(cx, fp.wrapping_add(66048), v163, v197, v124, 32u32, v145, v147, v149, v219, sub_r(v96, v159));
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

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb703d7b27cbd813(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = if4b5d0c3882698eb(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb0410afcbb56a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = add64(a0, splat64(8u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v25 = add64(a0, splat64(52u64 as u64));
		v26 = lda_u32(v25, v0);
		v27 = ceq_r(v26, splat(4u32 as u32));
		v28 = v27;
		v29 = and_r(v0, v28);
		v31 = lda_u32(add64(a0, splat64(44u64 as u64)), v29);
		v34 = and_r(v27, ceq_r(v31, splat(1u32 as u32)));
		v35 = and_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ceq_r(v24, splat(1u32 as u32));
			v39 = v38;
			v40 = and_r(v35, v39);
			v41 = lda_u64(v16, v40);
			v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v40);
			v49 = lda_u32(add64(a0, splat64(48u64 as u64)), v40);
			v51 = and_r(v38, ceq_r(v47, v49));
			(v54, v55) = (v35, v51);
			break 'b3;
		} else {
			(v54, v55) = (v9, splat(if v13 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	v56 = bic_r(v0, v54);
	v57 = lda_u32(v25, v56);
	v59 = ceq_r(v57, splat(4u32 as u32));
	v60 = and_r(v56, v59);
	v62 = bsl_r(v60, ceq_r(v24, splat(3u32 as u32)), v55);
	v63 = orr_r(v54, v60);
	v64 = bic_r(v56, v63);
	return bsl_r(v64, ceq_r(v24, splat(0u32 as u32)), v62);
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbca61ba59d940f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i4710580829d1829c(cx, fp.wrapping_add(1536), v0, a0, v7, v15, a2);
	return v16;
}

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc69de5761a772c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v38: R<1>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v93: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = ife913d4da3a26e43(cx, fp.wrapping_add(3584), v2, a1, a2, v25, 64u32);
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
							{ let i = words1(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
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
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 1])));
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
			v84 = i117433da57ee1409(cx, fp.wrapping_add(3584), v30, a6);
			i460f3afd682a129f(cx, fp.wrapping_add(3584), v30, a0, v82, v83, a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			i460f3afd682a129f(cx, fp.wrapping_add(3584), v30, a0, v89, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v86, 1u32, 6u32);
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

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc7e84f709b4b762(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i3da52405010071fc(cx, fp.wrapping_add(17920), v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i3da52405010071fc(cx, fp.wrapping_add(17920), v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i3da52405010071fc(cx, fp.wrapping_add(17920), v0, a0, ((v54 as u32)));
	v57 = fla((fp as u64).wrapping_add(6400), 176);
	v58 = (fp as u64).wrapping_add(6400);
	v59 = (fp as u64).wrapping_add(25600);
	id57b81e3a6ecee75(cx, fp.wrapping_add(17920), v0, v22, v28, v36, v42, v48, v56, a2, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 176);
	return ;
}

