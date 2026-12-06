//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibde127a5d9addee7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4: u64, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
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
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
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
	let mut v337: R<4>;
	let mut v339: R<4>;
	let mut v340: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v380: bool;
	let mut v439: R<4>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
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
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v174: R<4>;
	let mut v178: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v395: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v480: R<4>;
	let mut v481: u64;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v488: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: u64;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v403: R<2>;
	let mut v510: R<4>;
	let mut v514: R<4>;
	let mut v489: R<4>;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v211: R<4>;
	let mut v215: R<4>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v415: R<4>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v537: R<4>;
	let mut v538: R<4>;
	let mut v539: u64;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v227: bool;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v547: R<4>;
	let mut v551: R<4>;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v436: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v624: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v562: bool;
	let mut v627: R<4>;
	let mut v628: u64;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v625: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v636: R<4>;
	let mut v640: R<4>;
	let mut v652: bool;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v584: R<2>;
	let mut v586: R<2>;
	let mut v589: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: bool;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v673: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v310: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v687: R<2>;
	let mut v735: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v610: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v742: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v750: R<4>;
	let mut v751: u64;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: bool;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: bool;
	let mut v759: R<4>;
	let mut v763: R<4>;
	let mut v771: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v786: bool;
	let mut v777: R<2>;
	let mut v778: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: bool;
	let mut v909: R<2>;
	let mut v910: u32;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v718: R<2>;
	let mut v798: R<4>;
	let mut v799: R<4>;
	let mut v800: u64;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v914: bool;
	let mut v808: R<4>;
	let mut v812: R<4>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: u32;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: bool;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v826: bool;
	let mut v935: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: bool;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v847: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: bool;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: bool;
	let mut v953: R<2>;
	let mut v955: R<2>;
	let mut v958: R<2>;
	let mut v858: R<2>;
	let mut v860: R<2>;
	let mut v863: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: bool;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v968: R<2>;
	let mut v868: R<2>;
	let mut v870: R<2>;
	let mut v873: R<2>;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: bool;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v883: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v982: R<2>;
	let mut v983: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v989: u32;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v904: u32;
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
				v55 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
						v80 = i879f1464a1caa720(cx, fp.wrapping_add(37376), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v40[0], v40[1], v66[0], v66[1], v78[0], v78[1]);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = if2e5b3f654d161ee(cx, fp.wrapping_add(37376), v56[0], v56[1], v81[0], v81[1], v81[2], v81[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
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
									v108 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); let c2: R<2> = splat(0u32 as u32); ibed7b7f8e28342ba(cx, fp.wrapping_add(37376), v98[0], v98[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v83[0], v83[1], a3, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c2[0], c2[1]) };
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
						v121 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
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
												i12cad7b607542d85(cx, fp.wrapping_add(46592), v147[0], v147[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1]);
												v174 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											} else {
												i4ef657b8f2763438(cx, fp.wrapping_add(46592), v147[0], v147[1], v166, v129[0], v129[1]);
												v178 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											}
										}
										v182 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v183 = bsl_r(v147, v182, splat(0u32 as u32));
										v151 = v183;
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
								v154 = if2e5b3f654d161ee(cx, fp.wrapping_add(37376), v136[0], v136[1], v153[0], v153[1], v153[2], v153[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v185 = lda_u64(v67, v162);
									v186 = lda_u64(v67, v162);
									v188 = lda_u32_o(add64(v186, splat64(324u64 as u64)), v162);
									v195 = lda_u32_o(add64(v185, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v188, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v162);
									v198 = bsl_r(v162, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v195.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v160);
									v201 = v198;
									break 'b46;
								} else {
									v201 = v160;
									break 'b46;
								}
							}
							'b58: {
								v202 = fla((fp as u64).wrapping_add(12544), 368);
								v203 = fla((fp as u64).wrapping_add(24320), 368);
								v204 = (l64(a0)[first(&v136) & 7] as u64);
								v206 = eq64(a0, splat64(v204 as u64));
								v207 = bic_r(v136, v206);
								v208 = any(&v207);
								if v208 {
									i8f2be2e6c4c9a7ad(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1]);
									v211 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								} else {
									i75a93c5e99a73ead(cx, fp.wrapping_add(37376), v136[0], v136[1], v204, a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1]);
									v215 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							i5869af68183b4f48(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v202[0], v202[1], v202[2], v202[3], v40[0], v40[1], v154[0], v154[1]);
							v220 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v136[0], v136[1], v202[0], v202[1], v202[2], v202[3]);
							(v222, v223, v224, v225, v226) = (v136, v220, v135, splat(0u32 as u32), v134);
							'l64: loop {
								'b81: {
									v227 = any(&v222);
									if v227 {
										v236 = cne_r(v223, splat(4294967295u32 as u32));
										v237 = and_r(v222, v236);
										v238 = any(&v237);
										if v238 {
											'b97: {
												v241 = and_r(v237, v140);
												v242 = any(&v241);
												if v242 {
													'b106: {
														v245 = cge_r(v223, v152);
														v246 = v245;
														v247 = bic_r(v241, v246);
														v248 = any(&v247);
														if v248 {
															v258 = ic8c7f06f45bb23d9(cx, fp.wrapping_add(37376), v247[0], v247[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v223[0], v223[1]);
															v260 = bsl_r(v247, ceq_r(v258, R([vdupq_n_u32(0); 2])), v245);
															v263 = v260;
															break 'b106;
														} else {
															v263 = v245;
															break 'b106;
														}
													}
													v264 = bsl_r(v241, v263, v121);
													v251 = v264;
													break 'b97;
												} else {
													v251 = v121;
													break 'b97;
												}
											}
											'b117: {
												v252 = v251;
												v253 = and_r(v237, v252);
												v254 = bic_r(v237, v253);
												v255 = bic_r(v254, v224);
												v256 = any(&v255);
												if v256 {
													v266 = i8e99bea60e4bc6c4(cx, fp.wrapping_add(37376), v255[0], v255[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v223[0], v223[1]);
													v268 = ceq_r(v266, R([vdupq_n_u32(0); 2]));
													v269 = and_r(v255, v268);
													v270 = orr_r(v253, v269);
													v271 = bic_r(v255, v270);
													v272 = bic_r(v271, v224);
													v273 = any(&v272);
													if v273 {
														'b132: {
															v282 = cne_r(v154, splat(4294967295u32 as u32));
															v283 = v282;
															v284 = and_r(v272, v283);
															v285 = any(&v284);
															if v285 {
																v288 = lda_u64(v32, v284);
																v289 = i8f23222357875a9e(cx, fp.wrapping_add(37376), v284[0], v284[1], a0[0], a0[1], a0[2], a0[3], v288[0], v288[1], v288[2], v288[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1], v154[0], v154[1], v80[0], v80[1], v223[0], v223[1], v201[0], v201[1]);
																v291 = bsl_r(v284, ceq_r(v289, R([vdupq_n_u32(0); 2])), v282);
																v294 = v291;
																break 'b132;
															} else {
																v294 = v282;
																break 'b132;
															}
														}
														v295 = v294;
														v296 = and_r(v272, v295);
														v297 = orr_r(v270, v296);
														v298 = bic_r(v272, v297);
														v299 = bic_r(v298, v224);
														v300 = any(&v299);
														if v300 {
															v302 = { let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<4> = splat64(a4 as u64); let c2: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v299[0], v299[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v223[0], v223[1], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v225[0], v225[1]) };
															v303 = bsl_r(v299, v302, v225);
															if a3 {
																v306 = bsl_r(v299, v302, v226);
																v307 = orr_r(v224, v299);
																(v276, v277, v278) = (v307, v303, v306);
																break 'b117;
															} else {
																(v276, v277, v278) = (v224, v303, v226);
																break 'b117;
															}
														} else {
															(v276, v277, v278) = (v224, v225, v226);
															break 'b117;
														}
													} else {
														(v276, v277, v278) = (v224, v225, v226);
														break 'b117;
													}
												} else {
													(v276, v277, v278) = (v224, v225, v226);
													break 'b117;
												}
											}
											v279 = bic_r(v237, v276);
											v280 = any(&v279);
											if v280 {
												v310 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v279[0], v279[1], v202[0], v202[1], v202[2], v202[3]);
												(v222, v223, v224, v225, v226) = (v279, v310, v276, v277, v278);
												continue 'l64;
											} else {
												(v229, v230, v231) = (v276, v277, v278);
												break 'b81;
											}
										} else {
											(v229, v230, v231) = (v224, v225, v226);
											break 'b81;
										}
									} else {
										(v229, v230, v231) = (v224, v225, v226);
										break 'b81;
									}
								}
								v232 = bic_r(v136, v229);
								v233 = any(&v232);
								if v233 {
									'b109: {
										v314 = cne_r(v154, splat(4294967295u32 as u32));
										v315 = and_r(v232, v314);
										v316 = bic_r(v232, v314);
										v317 = any(&v315);
										if v317 {
											v320 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); ibed7b7f8e28342ba(cx, fp.wrapping_add(37376), v315[0], v315[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v154[0], v154[1], a3, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v230[0], v230[1]) };
											v323 = v320;
											break 'b109;
										} else {
											v323 = splat(v15 as u32);
											break 'b109;
										}
									}
									v325 = bsl_r(v232, bsl_r(v316, v230, v323), v231);
									v326 = orr_r(v229, v232);
									(v90, v91, v92) = (v326, v325, v230);
									break 'b8;
								} else {
									(v90, v91, v92) = (v229, v231, v230);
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
					v328 = lda_u64(v32, v93);
					v329 = add64(a0, splat64(200u64 as u64));
					v330 = ie18e90173722f3c3(cx, fp.wrapping_add(37376), v93[0], v93[1], v328[0], v328[1], v328[2], v328[3], v329[0], v329[1], v329[2], v329[3], v40[0], v40[1]);
					v332 = cne_r(v330, splat(4294967295u32 as u32));
					v333 = and_r(v93, v332);
					v334 = any(&v333);
					if v334 {
						v337 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v333, 56);
						v339 = fla((fp as u64).wrapping_add(37384), 56);
						v340 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v345 = lda_u32_o(add64(v340, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v330)), R([vdupq_n_u32(0); 2]))), v333);
						v346 = id2ebeb2a956237c6(cx, fp.wrapping_add(37376), v333[0], v333[1], v329[0], v329[1], v329[2], v329[3], v330[0], v330[1]);
						v348 = cge_r(v345, v346);
						v349 = and_r(v333, v348);
						v350 = bsl_r(v349, splat(0u32 as u32), v91);
						v351 = orr_r(v90, v349);
						v352 = bic_r(v333, v351);
						v353 = any(&v352);
						if v353 {
							v362 = fla((fp as u64).wrapping_add(43008), 56);
							cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v329), &v352, 56);
							v364 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v365 = fla((fp as u64).wrapping_add(43040), 56);
							v366 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v371 = lda_u32_o(add64(v364, mul64(cat_w(add_r(v366, v330), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v352);
							v372 = i7dded5eff5cf47b4(cx, fp.wrapping_add(45568), v352[0], v352[1], a0[0], a0[1], a0[2], a0[3], v371[0], v371[1]);
							(v375, v376, v377, v378, v379) = (v352, v345, v351, v92, v350);
							'l26: loop {
								'b42: {
									v380 = any(&v375);
									if v380 {
										v390 = clt_r(v376, v346);
										v391 = and_r(v375, v390);
										v392 = any(&v391);
										if v392 {
											'b54: {
												v395 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v391[0], v391[1], a0[0], a0[1], a0[2], a0[3]);
												v397 = ne64(v395, splat64(0u64 as u64));
												v398 = and_r(v391, v397);
												v399 = any(&v398);
												if v399 {
													{ let a = l64(add64(v395, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v398); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v406 = i05d2e6cbb6514748(cx, fp.wrapping_add(37376), v391[0], v391[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v372[0], v372[1], v372[2], v372[3], v376[0], v376[1]);
												v408 = ceq_r(v406, R([vdupq_n_u32(0); 2]));
												v409 = and_r(v391, v408);
												v410 = bic_r(v391, v409);
												v411 = bic_r(v410, v377);
												v412 = any(&v411);
												if v412 {
													v415 = lda_u64(add64(v372, splat64(600u64 as u64)), v411);
													v421 = lda_u32(add64(v372, add64(v415, cat_w(mul_r(splat(4u32 as u32), v376), R([vdupq_n_u32(0); 2])))), v411);
													v422 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v411[0], v411[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v376[0], v376[1], v421[0], v421[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v378[0], v378[1]) };
													v423 = bsl_r(v411, v422, v378);
													if a3 {
														v432 = bsl_r(v411, v422, v379);
														v433 = orr_r(v377, v411);
														(v426, v427, v428) = (v433, v423, v432);
														break 'b67;
													} else {
														(v426, v427, v428) = (v377, v423, v379);
														break 'b67;
													}
												} else {
													(v426, v427, v428) = (v377, v378, v379);
													break 'b67;
												}
											}
											v429 = bic_r(v391, v426);
											v430 = any(&v429);
											if v430 {
												v436 = add_r(v376, splat(1u32 as u32));
												(v375, v376, v377, v378, v379) = (v429, v436, v426, v427, v428);
												continue 'l26;
											} else {
												(v382, v383, v384) = (v426, v427, v428);
												break 'b42;
											}
										} else {
											(v382, v383, v384) = (v377, v378, v379);
											break 'b42;
										}
									} else {
										(v382, v383, v384) = (v377, v378, v379);
										break 'b42;
									}
								}
								v385 = bic_r(v352, v382);
								v386 = bsl_r(v385, v383, v384);
								v387 = orr_r(v382, v385);
								(v356, v357, v358) = (v387, v386, v383);
								break 'b23;
							}
						} else {
							(v356, v357, v358) = (v351, v350, v92);
							break 'b23;
						}
					} else {
						(v356, v357, v358) = (v90, v91, v92);
						break 'b23;
					}
				}
				v359 = bic_r(v93, v356);
				v360 = any(&v359);
				if v360 {
					v439 = fla((fp as u64).wrapping_add(37376), 56);
					cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v359, 56);
					v441 = fla((fp as u64).wrapping_add(37416), 56);
					v442 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v443 = cle_r(v442, splat(1u32 as u32));
					v444 = v443;
					v445 = bic_r(v359, v444);
					v446 = fla((fp as u64).wrapping_add(37420), 56);
					v447 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v451 = ceq_r(orr_r(v443, ceq_r(v447, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v452 = and_r(v359, v451);
					v453 = bsl_r(v452, splat(0u32 as u32), v357);
					v454 = orr_r(v356, v452);
					v455 = bic_r(v359, v454);
					v456 = any(&v455);
					if v456 {
						'b51: {
							v459 = lda_u64(v32, v455);
							v460 = mul_r(splat(8u32 as u32), v40);
							v466 = lda_u32_o(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v460, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v455);
							v467 = lda_u64(v32, v455);
							v473 = lda_u32_o(add64(v467, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v460, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v455);
							v474 = ceq_r(v466, splat(4294967295u32 as u32));
							v475 = v474;
							v476 = bic_r(v455, v475);
							v477 = any(&v476);
							if v477 {
								'b55: {
									v480 = fla((fp as u64).wrapping_add(43264), 80);
									v481 = (l64(a0)[first(&v476) & 7] as u64);
									v483 = eq64(a0, splat64(v481 as u64));
									v484 = bic_r(v476, v483);
									v485 = any(&v484);
									if v485 {
										i12cad7b607542d85(cx, fp.wrapping_add(46592), v476[0], v476[1], a0[0], a0[1], a0[2], a0[3], v466[0], v466[1]);
										v510 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									} else {
										i4ef657b8f2763438(cx, fp.wrapping_add(46592), v476[0], v476[1], v481, v466[0], v466[1]);
										v514 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									}
								}
								v518 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v519 = bsl_r(v476, v518, splat(0u32 as u32));
								v488 = v519;
								break 'b51;
							} else {
								v488 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b63: {
							v489 = lda_u64(v34, v455);
							v491 = lda_u32_o(add64(v489, v49), v455);
							v495 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v491.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v496 = bic_r(v455, v495);
							v498 = bsl_r(v496, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v499 = i7302998d7540fbc6(cx, fp.wrapping_add(37376), v455[0], v455[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
							v500 = v498;
							v501 = i833aa001877b27a4(cx, fp.wrapping_add(37376), v455[0], v455[1], v329[0], v329[1], v329[2], v329[3], v500[0], v500[1], v499[0], v499[1]);
							v502 = sub_r(R([vdupq_n_u32(0); 2]), v500);
							v503 = i833aa001877b27a4(cx, fp.wrapping_add(37376), v455[0], v455[1], v329[0], v329[1], v329[2], v329[3], v502[0], v502[1], v499[0], v499[1]);
							v505 = ceq_r(v473, splat(4294967295u32 as u32));
							v506 = and_r(v455, v505);
							v507 = any(&v506);
							if v507 {
								v523 = orr_r(v474, ceq_r(v503, R([vdupq_n_u32(0); 2])));
								v524 = and_r(v506, v523);
								v525 = bsl_r(v524, splat(0u32 as u32), v453);
								v526 = orr_r(v454, v524);
								v527 = bic_r(v506, v526);
								v528 = any(&v527);
								if v528 {
									'b76: {
										v537 = fla((fp as u64).wrapping_add(12800), 368);
										v538 = fla((fp as u64).wrapping_add(24576), 368);
										v539 = (l64(a0)[first(&v527) & 7] as u64);
										v541 = eq64(a0, splat64(v539 as u64));
										v542 = bic_r(v527, v541);
										v543 = any(&v542);
										if v543 {
											i9de714c5cdc11f9d(cx, fp.wrapping_add(37376), v527[0], v527[1], a0[0], a0[1], a0[2], a0[3], v466[0], v466[1]);
											v547 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										} else {
											i96dfc4286e812e5a(cx, fp.wrapping_add(37376), v527[0], v527[1], v539, v466[0], v466[1]);
											v551 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v527, 368);
									v555 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v527[0], v527[1], v537[0], v537[1], v537[2], v537[3]);
									(v557, v558, v559, v560, v561) = (v527, v555, v526, v358, v525);
									'l82: loop {
										'b102: {
											v562 = any(&v557);
											if v562 {
												v572 = cne_r(v558, splat(4294967295u32 as u32));
												v573 = and_r(v557, v572);
												v574 = any(&v573);
												if v574 {
													'b118: {
														v577 = i8e99bea60e4bc6c4(cx, fp.wrapping_add(37376), v573[0], v573[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v466[0], v466[1], v558[0], v558[1]);
														v578 = ceq_r(v577, R([vdupq_n_u32(0); 2]));
														v579 = v578;
														v580 = bic_r(v573, v579);
														v581 = any(&v580);
														if v581 {
															v584 = i59b32232ab4d711e(cx, fp.wrapping_add(37376), v580[0], v580[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v558[0], v558[1], (-1i64 as i32));
															v586 = bsl_r(v580, ceq_r(v584, R([vdupq_n_u32(0); 2])), v578);
															v589 = v586;
															break 'b118;
														} else {
															v589 = v578;
															break 'b118;
														}
													}
													'b135: {
														v590 = v589;
														v591 = and_r(v573, v590);
														v592 = bic_r(v573, v591);
														v593 = bic_r(v592, v559);
														v594 = any(&v593);
														if v594 {
															v596 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v593[0], v593[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v558[0], v558[1], v502[0], v502[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v560[0], v560[1]) };
															v597 = bsl_r(v593, v596, v560);
															if a3 {
																v606 = bsl_r(v593, v596, v561);
																v607 = orr_r(v559, v593);
																(v600, v601, v602) = (v607, v597, v606);
																break 'b135;
															} else {
																(v600, v601, v602) = (v559, v597, v561);
																break 'b135;
															}
														} else {
															(v600, v601, v602) = (v559, v560, v561);
															break 'b135;
														}
													}
													v603 = bic_r(v573, v600);
													v604 = any(&v603);
													if v604 {
														v610 = id33b2954500c4a91(cx, fp.wrapping_add(37376), v603[0], v603[1], v537[0], v537[1], v537[2], v537[3]);
														(v557, v558, v559, v560, v561) = (v603, v610, v600, v601, v602);
														continue 'l82;
													} else {
														(v564, v565, v566) = (v600, v601, v602);
														break 'b102;
													}
												} else {
													(v564, v565, v566) = (v559, v560, v561);
													break 'b102;
												}
											} else {
												(v564, v565, v566) = (v559, v560, v561);
												break 'b102;
											}
										}
										v567 = bic_r(v527, v564);
										v568 = bsl_r(v567, v565, v566);
										v569 = orr_r(v564, v567);
										(v531, v532, v533) = (v569, v565, v568);
										break 'b63;
									}
								} else {
									(v531, v532, v533) = (v526, v358, v525);
									break 'b63;
								}
							} else {
								(v531, v532, v533) = (v454, v358, v453);
								break 'b63;
							}
						}
						v534 = bic_r(v455, v531);
						v535 = any(&v534);
						if v535 {
							'b85: {
								v613 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v534[0], v534[1], a0[0], a0[1], a0[2], a0[3]);
								v614 = v501;
								v615 = and_r(v534, v614);
								v616 = bic_r(v534, v614);
								v617 = any(&v615);
								if v617 {
									v620 = bic_r(v615, v505);
									v621 = any(&v620);
									if v621 {
										'b103: {
											v627 = fla((fp as u64).wrapping_add(43264), 80);
											v628 = (l64(a0)[first(&v620) & 7] as u64);
											v630 = eq64(a0, splat64(v628 as u64));
											v631 = bic_r(v620, v630);
											v632 = any(&v631);
											if v632 {
												i12cad7b607542d85(cx, fp.wrapping_add(46592), v620[0], v620[1], a0[0], a0[1], a0[2], a0[3], v473[0], v473[1]);
												v636 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											} else {
												i4ef657b8f2763438(cx, fp.wrapping_add(46592), v620[0], v620[1], v628, v473[0], v473[1]);
												v640 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											}
										}
										v644 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v645 = bsl_r(v620, v644, splat(0u32 as u32));
										v624 = v645;
										break 'b85;
									} else {
										v624 = splat(0u32 as u32);
										break 'b85;
									}
								} else {
									v624 = splat(v15 as u32);
									break 'b85;
								}
							}
							v625 = bsl_r(v616, v488, v624);
							(v647, v648, v649, v650, v651) = (v534, v488, v531, v532, v533);
							'l94: loop {
								'b114: {
									v652 = any(&v647);
									if v652 {
										v661 = clt_r(v648, v625);
										v662 = and_r(v647, v661);
										v663 = any(&v662);
										if v663 {
											'b129: {
												v667 = ne64(v613, splat64(0u64 as u64));
												v668 = and_r(v662, v667);
												v669 = any(&v668);
												if v669 {
													{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v668); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v676 = ic8c7f06f45bb23d9(cx, fp.wrapping_add(37376), v662[0], v662[1], a0[0], a0[1], a0[2], a0[3], v473[0], v473[1], v648[0], v648[1]);
												v677 = ceq_r(v676, R([vdupq_n_u32(0); 2]));
												v678 = v677;
												v679 = bic_r(v662, v678);
												v680 = any(&v679);
												if v680 {
													v682 = i8e99bea60e4bc6c4(cx, fp.wrapping_add(37376), v679[0], v679[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v473[0], v473[1], v648[0], v648[1]);
													v684 = bsl_r(v679, ceq_r(v682, R([vdupq_n_u32(0); 2])), v677);
													v687 = v684;
													break 'b143;
												} else {
													v687 = v677;
													break 'b143;
												}
											}
											'b153: {
												v688 = v687;
												v689 = bic_r(v662, v688);
												v690 = any(&v689);
												if v690 {
													v692 = i59b32232ab4d711e(cx, fp.wrapping_add(37376), v689[0], v689[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v648[0], v648[1], (1i64 as i32));
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 2])), v687);
													v697 = v694;
													break 'b153;
												} else {
													v697 = v687;
													break 'b153;
												}
											}
											'b165: {
												v698 = v697;
												v699 = and_r(v662, v698);
												v700 = bic_r(v662, v699);
												v701 = bic_r(v700, v649);
												v702 = any(&v701);
												if v702 {
													v704 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v701[0], v701[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v648[0], v648[1], v500[0], v500[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v650[0], v650[1]) };
													v705 = bsl_r(v701, v704, v650);
													if a3 {
														v714 = bsl_r(v701, v704, v651);
														v715 = orr_r(v649, v701);
														(v708, v709, v710) = (v715, v705, v714);
														break 'b165;
													} else {
														(v708, v709, v710) = (v649, v705, v651);
														break 'b165;
													}
												} else {
													(v708, v709, v710) = (v649, v650, v651);
													break 'b165;
												}
											}
											v711 = bic_r(v662, v708);
											v712 = any(&v711);
											if v712 {
												v718 = add_r(v648, splat(1u32 as u32));
												(v647, v648, v649, v650, v651) = (v711, v718, v708, v709, v710);
												continue 'l94;
											} else {
												(v654, v655, v656) = (v708, v709, v710);
												break 'b114;
											}
										} else {
											(v654, v655, v656) = (v649, v650, v651);
											break 'b114;
										}
									} else {
										(v654, v655, v656) = (v649, v650, v651);
										break 'b114;
									}
								}
								v657 = bic_r(v534, v654);
								v658 = any(&v657);
								if v658 {
									v723 = orr_r(v474, ceq_r(v503, R([vdupq_n_u32(0); 2])));
									v724 = and_r(v657, v723);
									v725 = bsl_r(v724, v655, v656);
									v726 = orr_r(v654, v724);
									v727 = bic_r(v657, v726);
									v728 = any(&v727);
									if v728 {
										(v733, v734) = (v727, v473);
										'l138: loop {
											'b152: {
												v735 = any(&v733);
												if v735 {
													v742 = cne_r(v734, splat(4294967295u32 as u32));
													v745 = and_r(v742, cne_r(v734, v466));
													v746 = and_r(v733, v745);
													v747 = any(&v746);
													if v747 {
														'b160: {
															v750 = fla((fp as u64).wrapping_add(13312), 80);
															v751 = (l64(a0)[first(&v746) & 7] as u64);
															v753 = eq64(a0, splat64(v751 as u64));
															v754 = bic_r(v746, v753);
															v755 = any(&v754);
															if v755 {
																i12cad7b607542d85(cx, fp.wrapping_add(37376), v746[0], v746[1], a0[0], a0[1], a0[2], a0[3], v734[0], v734[1]);
																v759 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															} else {
																i4ef657b8f2763438(cx, fp.wrapping_add(37376), v746[0], v746[1], v751, v734[0], v734[1]);
																v763 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															}
														}
														v767 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v768 = bsl_r(v746, v767, v734);
														v769 = bic_r(v746, v726);
														(v733, v734) = (v769, v768);
														continue 'l138;
													} else {
														break 'b152;
													}
												} else {
													break 'b152;
												}
											}
											'b162: {
												v738 = ceq_r(v734, v466);
												v739 = and_r(v727, v738);
												v740 = any(&v739);
												if v740 {
													v771 = bsl_r(v739, v473, v734);
													(v780, v781, v782, v783, v784, v785) = (v739, v771, splat(v15 as u32), v726, v655, v725);
													'l161: loop {
														'b174: {
															v786 = any(&v780);
															if v786 {
																v793 = cne_r(v781, v466);
																v794 = and_r(v780, v793);
																v795 = any(&v794);
																if v795 {
																	'b180: {
																		v798 = fla((fp as u64).wrapping_add(13312), 80);
																		v799 = fla((fp as u64).wrapping_add(15872), 80);
																		v800 = (l64(a0)[first(&v794) & 7] as u64);
																		v802 = eq64(a0, splat64(v800 as u64));
																		v803 = bic_r(v794, v802);
																		v804 = any(&v803);
																		if v804 {
																			i12cad7b607542d85(cx, fp.wrapping_add(37376), v794[0], v794[1], a0[0], a0[1], a0[2], a0[3], v781[0], v781[1]);
																			v808 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		} else {
																			i4ef657b8f2763438(cx, fp.wrapping_add(37376), v794[0], v794[1], v800, v781[0], v781[1]);
																			v812 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v794, 80);
																	v817 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v818 = bsl_r(v794, v817, v782);
																	v819 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v794[0], v794[1], v798[0], v798[1], v798[2], v798[3]);
																	(v821, v822, v823, v824, v825) = (v794, 0u32, v783, v784, v785);
																	'l184: loop {
																		'b192: {
																			v826 = any(&v821);
																			if v826 {
																				v835 = clt_r(splat(v822 as u32), v819);
																				v836 = and_r(v821, v835);
																				v837 = any(&v836);
																				if v837 {
																					'b198: {
																						v841 = ne64(v613, splat64(0u64 as u64));
																						v842 = and_r(v836, v841);
																						v843 = any(&v842);
																						if v843 {
																							{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v842); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v850 = { let c0: R<2> = splat(v822 as u32); i27a832482efbf7e2(cx, fp.wrapping_add(37376), v836[0], v836[1], a0[0], a0[1], a0[2], a0[3], v798[0], v798[1], v798[2], v798[3], c0[0], c0[1]) };
																						v851 = ceq_r(v850, splat(4294967295u32 as u32));
																						v853 = orr_r(v851, cge_r(v850, v488));
																						v854 = v853;
																						v855 = bic_r(v836, v854);
																						v856 = any(&v855);
																						if v856 {
																							v858 = ic8c7f06f45bb23d9(cx, fp.wrapping_add(37376), v855[0], v855[1], a0[0], a0[1], a0[2], a0[3], v818[0], v818[1], v850[0], v850[1]);
																							v860 = bsl_r(v855, ceq_r(v858, R([vdupq_n_u32(0); 2])), v853);
																							v863 = v860;
																							break 'b204;
																						} else {
																							v863 = v853;
																							break 'b204;
																						}
																					}
																					'b210: {
																						v864 = v863;
																						v865 = bic_r(v836, v864);
																						v866 = any(&v865);
																						if v866 {
																							v868 = i8e99bea60e4bc6c4(cx, fp.wrapping_add(37376), v865[0], v865[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v466[0], v466[1], v850[0], v850[1]);
																							v870 = bsl_r(v865, ceq_r(v868, R([vdupq_n_u32(0); 2])), v863);
																							v873 = v870;
																							break 'b210;
																						} else {
																							v873 = v863;
																							break 'b210;
																						}
																					}
																					'b218: {
																						v874 = v873;
																						v875 = bic_r(v836, v874);
																						v876 = any(&v875);
																						if v876 {
																							v878 = i59b32232ab4d711e(cx, fp.wrapping_add(37376), v875[0], v875[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v850[0], v850[1], (-1i64 as i32));
																							v880 = bsl_r(v875, ceq_r(v878, R([vdupq_n_u32(0); 2])), v873);
																							v883 = v880;
																							break 'b218;
																						} else {
																							v883 = v873;
																							break 'b218;
																						}
																					}
																					'b225: {
																						v884 = v883;
																						v885 = and_r(v836, v884);
																						v886 = bic_r(v836, v885);
																						v887 = bic_r(v886, v823);
																						v888 = any(&v887);
																						if v888 {
																							v890 = { let c0: R<4> = splat64(a4 as u64); let c1: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v887[0], v887[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v850[0], v850[1], v502[0], v502[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v824[0], v824[1]) };
																							v891 = bsl_r(v887, v890, v824);
																							if a3 {
																								v900 = bsl_r(v887, v890, v825);
																								v901 = orr_r(v823, v887);
																								(v894, v895, v896) = (v901, v891, v900);
																								break 'b225;
																							} else {
																								(v894, v895, v896) = (v823, v891, v825);
																								break 'b225;
																							}
																						} else {
																							(v894, v895, v896) = (v823, v824, v825);
																							break 'b225;
																						}
																					}
																					v897 = bic_r(v836, v894);
																					v898 = any(&v897);
																					if v898 {
																						v904 = v822.wrapping_add(1u32);
																						(v821, v822, v823, v824, v825) = (v897, v904, v894, v895, v896);
																						continue 'l184;
																					} else {
																						(v828, v829, v830) = (v894, v895, v896);
																						break 'b192;
																					}
																				} else {
																					(v828, v829, v830) = (v823, v824, v825);
																					break 'b192;
																				}
																			} else {
																				(v828, v829, v830) = (v823, v824, v825);
																				break 'b192;
																			}
																		}
																		v831 = bic_r(v794, v828);
																		v832 = bsl_r(v831, v818, v781);
																		(v780, v781, v782, v783, v784, v785) = (v831, v832, v818, v828, v829, v830);
																		continue 'l161;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														}
														v788 = bic_r(v739, v783);
														v789 = bsl_r(v788, v784, v785);
														v790 = orr_r(v783, v788);
														(v774, v775, v776) = (v790, v784, v789);
														break 'b162;
													}
												} else {
													(v774, v775, v776) = (v726, v655, v725);
													break 'b162;
												}
											}
											v777 = bic_r(v727, v774);
											v778 = any(&v777);
											if v778 {
												(v909, v910, v911, v912, v913) = (v777, 0u32, v774, v775, v776);
												'l175: loop {
													'b183: {
														v914 = any(&v909);
														if v914 {
															v923 = clt_r(splat(v910 as u32), v488);
															v924 = and_r(v909, v923);
															v925 = any(&v924);
															if v925 {
																'b189: {
																	v929 = ne64(v613, splat64(0u64 as u64));
																	v930 = and_r(v924, v929);
																	v931 = any(&v930);
																	if v931 {
																		{ let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v930); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v938 = { let c0: R<2> = splat(v910 as u32); ic8c7f06f45bb23d9(cx, fp.wrapping_add(37376), v924[0], v924[1], a0[0], a0[1], a0[2], a0[3], v466[0], v466[1], c0[0], c0[1]) };
																	v939 = ceq_r(v938, R([vdupq_n_u32(0); 2]));
																	v940 = v939;
																	v941 = bic_r(v924, v940);
																	v942 = any(&v941);
																	if v942 {
																		v944 = { let c0: R<2> = splat(v910 as u32); ic8c7f06f45bb23d9(cx, fp.wrapping_add(37376), v941[0], v941[1], a0[0], a0[1], a0[2], a0[3], v473[0], v473[1], c0[0], c0[1]) };
																		v945 = bsl_r(v941, v944, v939);
																		v948 = v945;
																		break 'b197;
																	} else {
																		v948 = v939;
																		break 'b197;
																	}
																}
																'b203: {
																	v949 = v948;
																	v950 = bic_r(v924, v949);
																	v951 = any(&v950);
																	if v951 {
																		v953 = { let c0: R<2> = splat(v910 as u32); i8e99bea60e4bc6c4(cx, fp.wrapping_add(37376), v950[0], v950[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v466[0], v466[1], c0[0], c0[1]) };
																		v955 = bsl_r(v950, ceq_r(v953, R([vdupq_n_u32(0); 2])), v948);
																		v958 = v955;
																		break 'b203;
																	} else {
																		v958 = v948;
																		break 'b203;
																	}
																}
																'b209: {
																	v959 = v958;
																	v960 = bic_r(v924, v959);
																	v961 = any(&v960);
																	if v961 {
																		v963 = { let c0: R<2> = splat(v910 as u32); i59b32232ab4d711e(cx, fp.wrapping_add(37376), v960[0], v960[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], c0[0], c0[1], (-1i64 as i32)) };
																		v965 = bsl_r(v960, ceq_r(v963, R([vdupq_n_u32(0); 2])), v958);
																		v968 = v965;
																		break 'b209;
																	} else {
																		v968 = v958;
																		break 'b209;
																	}
																}
																'b217: {
																	v969 = v968;
																	v970 = and_r(v924, v969);
																	v971 = bic_r(v924, v970);
																	v972 = bic_r(v971, v911);
																	v973 = any(&v972);
																	if v973 {
																		v975 = { let c0: R<2> = splat(v910 as u32); let c1: R<4> = splat64(a4 as u64); let c2: R<2> = splat(a5 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v972[0], v972[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], v502[0], v502[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v912[0], v912[1]) };
																		v976 = bsl_r(v972, v975, v912);
																		if a3 {
																			v985 = bsl_r(v972, v975, v913);
																			v986 = orr_r(v911, v972);
																			(v979, v980, v981) = (v986, v976, v985);
																			break 'b217;
																		} else {
																			(v979, v980, v981) = (v911, v976, v913);
																			break 'b217;
																		}
																	} else {
																		(v979, v980, v981) = (v911, v912, v913);
																		break 'b217;
																	}
																}
																v982 = bic_r(v924, v979);
																v983 = any(&v982);
																if v983 {
																	v989 = v910.wrapping_add(1u32);
																	(v909, v910, v911, v912, v913) = (v982, v989, v979, v980, v981);
																	continue 'l175;
																} else {
																	(v916, v917, v918) = (v979, v980, v981);
																	break 'b183;
																}
															} else {
																(v916, v917, v918) = (v911, v912, v913);
																break 'b183;
															}
														} else {
															(v916, v917, v918) = (v911, v912, v913);
															break 'b183;
														}
													}
													v919 = bic_r(v777, v916);
													v920 = bsl_r(v919, v917, v918);
													v60 = v920;
													break 'b5;
												}
											} else {
												v60 = v776;
												break 'b5;
											}
										}
									} else {
										v60 = v725;
										break 'b5;
									}
								} else {
									v60 = v656;
									break 'b5;
								}
							}
						} else {
							v60 = v533;
							break 'b5;
						}
					} else {
						v60 = v453;
						break 'b5;
					}
				} else {
					v60 = v357;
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

/// `member_kills_n`, called.
pub(super) unsafe extern "C" fn ibdef143e38c1715e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i7979ce97031ebdec(cx, fp.wrapping_add(3072), v17[0], v17[1], v30[0], v30[1], v30[2], v30[3]);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32_o(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i11ae7b3ae876ad0d(cx, fp.wrapping_add(0), v1[0], v1[1], v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `clif_f17_side`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibdfec9902d14ba94(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u32;
	let mut v35: u32;
	let mut v37: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v69: u32;
	let mut v51: bool;
	let mut v65: u64;
	let mut v66: u32;
	'b4: {
		v1 = k;
		v16 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = v16.wrapping_add(8u32.wrapping_mul(a3));
		v19 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v18, 0u32, 4u32);
		v20 = (v19 as u32);
		v21 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v18, 4u32, 4u32);
		v22 = (v21 as u32);
		v24 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
		v25 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v20, v24, 4u32);
		v26 = (v25 as u32);
		v28 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v20, v24.wrapping_add(4u32), 4u32);
		v29 = (v28 as u32);
		if ((v26 < v29)) {
			(v32, v33) = (v26, v29);
			'l3: loop {
				'b9: {
					v35 = v32.wrapping_add(v33).wrapping_shr(1u32 as u32);
					v37 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v22, 8u32.wrapping_mul(v35), 4u32);
					if ((((v37 as u32)) < a4)) {
						v46 = v35.wrapping_add(1u32);
						(v49, v50) = (v46, v33);
						break 'b9;
					} else {
						(v49, v50) = (v32, v35);
						break 'b9;
					}
				}
				v51 = any(&v1);
				if v51 {
					if ((v49 < v50)) {
						(v32, v33) = (v49, v50);
						continue 'l3;
					} else {
						v41 = v49;
						break 'b4;
					}
				} else {
					v41 = v49;
					break 'b4;
				}
			}
		} else {
			v41 = v26;
			break 'b4;
		}
	}
	'b12: {
		if ((v41 < v29)) {
			v58 = 8u32.wrapping_mul(v41);
			v59 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v22, v58, 4u32);
			if ((((v59 as u32)) == a4)) {
				v65 = ia8e0026196548ce1(cx, fp.wrapping_add(4096), v1[0], v1[1], a0, v22, v58.wrapping_add(4u32), 4u32);
				v66 = (v65 as u32);
				v69 = v66;
				break 'b12;
			} else {
				v69 = 0u32;
				break 'b12;
			}
		} else {
			v69 = 0u32;
			break 'b12;
		}
	}
	return v69;
}

/// `wave_retract_write_items_inner`, called.
pub(super) unsafe extern "C" fn ibe168f279ff7b95a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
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
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v7[0], v7[1]);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i8de33ad058794304(cx, fp.wrapping_add(27136), v57[0], v57[1], v63);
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
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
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
								v140 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v108[0], v108[1], v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v57[0], v57[1], v85, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v57[0], v57[1]);
		return ;
	} else {
		return ;
	}
}

/// `delta_start`, called.
pub(super) unsafe extern "C" fn ibe2633ba4b0080d2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = i6da35f13e2c95b6a(cx, fp.wrapping_add(7168), v28[0], v28[1], a0, v17[0], v17[1]);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i53756064951ef786(cx, fp.wrapping_add(7168), v38[0], v38[1], v32[0], v32[1], v32[2], v32[3]);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `clif_bloom_may`, called.
pub(super) unsafe extern "C" fn ibe3a7931af99a0cf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i9305318ad65b0a5d(cx, fp.wrapping_add(7680), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i13db5915d19ba1dd(cx, fp.wrapping_add(0), v4[0], v4[1], v14, a1[0], a1[1], a2[0], a2[1], a2[2], a2[3]);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `plan_order_order_inner`, called.
pub(super) unsafe extern "C" fn ibe665aab5364c7ab(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(28672), v10[0], v10[1]);
	v60 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(28672), v10[0], v10[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(28672), v10[0], v10[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v110 = (((v71.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v111 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v110);
					v113 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v114 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v113);
					v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v118 = (((v74.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
					if ((v118 != 0u64)) {
						v123 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
						v125 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), v97));
						v128 = ldg_u32_o((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v106, v125), 1);
						v131 = v128;
						break 'b12;
					} else {
						v131 = v97;
						break 'b12;
					}
				}
				v132 = (fp as u64).wrapping_add(20992);
				i1d027c9476762381(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v74);
				v134 = (fp as u64).wrapping_add(44032);
				core::ptr::copy((v134 as u64) as *const u8, (v132 as u64) as *mut u8, 216);
				v137 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v137);
				v140 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v140);
				v143 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				i6e4b9c96987694f5(cx, fp.wrapping_add(28672), v106[0], v106[1], v132, v111, v114, v138, v141, v131[0], v131[1], v143);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_size`, called.
pub(super) unsafe extern "C" fn ibe7c9ed55d7adbe4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ic6b12538bab7b8f2(cx, fp.wrapping_add(3584), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 0u32, a3[0], a3[1]);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<2, 4>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = id053fcb5fe818c0b(cx, fp.wrapping_add(0), v2[0], v2[1], v9, v13, v18, a3[0], a3[1]);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `rr_counted`, called.
pub(super) unsafe extern "C" fn ibe94f0c4454a62c1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = ic15110963b0b8d5a(cx, fp.wrapping_add(2048), v0[0], v0[1], a0, a1[0], a1[1]);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = ic15110963b0b8d5a(cx, fp.wrapping_add(2048), v12[0], v12[1], a0, a1[0], a1[1]);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `enc_region`, called.
pub(super) unsafe extern "C" fn ibebdc40060ddddf4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `k0_relation`, called.
pub(super) unsafe extern "C" fn ibec3f53034f12c34(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i07893af8a51f01f5(cx, fp.wrapping_add(2048), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(2048), v21[0], v21[1], a0[0], a0[1], a0[2], a0[3], v10[0], v10[1]);
			{ let v: R<4> = v24; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `wave_filter_scan_inner`, called.
pub(super) unsafe extern "C" fn ibecc4783f48f9f8f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v12: R<2>;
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
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v152: u32;
	let mut v159: u32;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v189: u32;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v200: u32;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v185: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v211: u64;
	let mut v212: bool;
	let mut v221: u64;
	let mut v222: bool;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: R<2>;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v257: u64;
	let mut v258: u32;
	let mut v265: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: u32;
	let mut v289: u64;
	let mut v294: R<2>;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v309: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(25088), v12[0], v12[1]);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v12[0], v12[1], a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v12[0], v12[1], v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v12, v109);
			v111 = bic_r(v12, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v140 = any(&v136);
							if v140 {
								v146 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v147 = and_r(v136, v146);
								v148 = any(&v147);
								if v148 {
									'b24: {
										v152 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v159 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v152.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v162 = splat(if ((v159.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
										v163 = and_r(v147, v162);
										v164 = bic_r(v147, v163);
										v165 = bic_r(v164, v117);
										v166 = any(&v165);
										if v166 {
											v169 = icd8ea561c97f5fc5(cx, fp.wrapping_add(25088), v165[0], v165[1], v124, v127, v137, v133);
											if v169 {
												v179 = bsl_r(v165, add_r(v138, splat(((v159 & 268435455u32)) as u32)), v138);
												(v172, v173) = (v179, v139);
												break 'b24;
											} else {
												v183 = bsl_r(v165, add_r(v139, splat(((v159 & 268435455u32)) as u32)), v139);
												(v172, v173) = (v138, v183);
												break 'b24;
											}
										} else {
											(v172, v173) = (v138, v139);
											break 'b24;
										}
									}
									v174 = bic_r(v147, v117);
									v175 = any(&v174);
									if v175 {
										v185 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139) = (v174, v185, v172, v173);
										continue 'l12;
									} else {
										(v142, v143) = (v173, v172);
										break 'b17;
									}
								} else {
									(v142, v143) = (v139, v138);
									break 'b17;
								}
							} else {
								(v142, v143) = (v139, v138);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v189 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v189 != 0u32)) {
									v200 = 0u32;
									break 'b29;
								} else {
									v195 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v196 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v195);
									v198 = (((v196.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v200 = v198;
									break 'b29;
								}
							}
							v201 = v76.wrapping_add(28u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v202);
							v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v206 = 4u32.wrapping_mul(v132);
							v211 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v206 as u32), add_r(splat(v200 as u32), v142))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
							v212 = id7eb99bc5f9c8526(cx, fp.wrapping_add(25088), v118[0], v118[1], v87, 4u32, v211);
							if ((!v212)) {
								return ;
							} else {
								if v119 {
									v221 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v206 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
									v222 = id7eb99bc5f9c8526(cx, fp.wrapping_add(25088), v118[0], v118[1], v87, 7u32, v221);
									if ((!v222)) {
										return ;
									} else {
										if v119 {
											v229 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v230 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v229);
											id06a4bd889818a81(cx, fp.wrapping_add(25088), v118[0], v118[1], v124, v127, v230, v129, v133, 5u32);
											v233 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v234 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v233);
											v235 = (((v201 as u64)) as *const u32).read_unaligned();
											v236 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v235);
											v238 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v239 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v118[0], v118[1], v62, v238);
											(v242, v243, v244, v245) = (v118, 0u32, splat(v205 as u32), splat(v200 as u32));
											'l38: loop {
												'b43: {
													v246 = any(&v242);
													if v246 {
														v252 = splat(if ((v243 < v129)) { u32::MAX } else { 0 });
														v253 = and_r(v242, v252);
														v254 = any(&v253);
														if v254 {
															'b50: {
																v257 = v127.wrapping_add(324u64);
																v258 = (((v257 as u64)) as *const u32).read_unaligned();
																v265 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v258.wrapping_mul(v243).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v268 = splat(if ((v265.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
																v269 = and_r(v253, v268);
																v270 = bic_r(v253, v269);
																v271 = bic_r(v270, v117);
																v272 = any(&v271);
																if v272 {
																	v275 = icd8ea561c97f5fc5(cx, fp.wrapping_add(25088), v271[0], v271[1], v124, v127, v243, v133);
																	if v275 {
																		v283 = (((v257 as u64)) as *const u32).read_unaligned();
																		v289 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v283.wrapping_mul(v243).wrapping_add(3u32))) as u64)));
																		(((v289 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v244))[last(&v271)] as u32));
																		v294 = bsl_r(v271, add_r(v244, splat(((v265 & 268435455u32)) as u32)), v244);
																		(v278, v279) = (v294, v245);
																		break 'b50;
																	} else {
																		v296 = (((v257 as u64)) as *const u32).read_unaligned();
																		v302 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v243).wrapping_add(3u32))) as u64)));
																		(((v302 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v245))[last(&v271)] as u32));
																		v307 = bsl_r(v271, add_r(v245, splat(((v265 & 268435455u32)) as u32)), v245);
																		(v278, v279) = (v244, v307);
																		break 'b50;
																	}
																} else {
																	(v278, v279) = (v244, v245);
																	break 'b50;
																}
															}
															v280 = bic_r(v253, v117);
															v281 = any(&v280);
															if v281 {
																v309 = v243.wrapping_add(1u32);
																(v242, v243, v244, v245) = (v280, v309, v278, v279);
																continue 'l38;
															} else {
																(v248, v249) = (v279, v278);
																break 'b43;
															}
														} else {
															(v248, v249) = (v245, v244);
															break 'b43;
														}
													} else {
														(v248, v249) = (v245, v244);
														break 'b43;
													}
												}
												if v119 {
													(((v234.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v248)[last(&v118)] as u32));
													(((v234.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v249)[last(&v118)] as u32));
													(((v236.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
							}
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
}

/// `replace_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn ibecdf06f0c19525b(cx: Cx) {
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
	iecd7887a2a5ed922(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `consolidate_encplan_inner`, called.
pub(super) unsafe extern "C" fn ibed5eedf8f9d93c9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u64;
	let mut v141: u64;
	let mut v143: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(56832), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v5[0], v5[1], v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = cne_r(v88, splat(0u32 as u32));
				v102 = and_r(v97, v101);
				v103 = orr_r(v96, v102);
				v104 = bic_r(v97, v103);
				v105 = any(&v104);
				if v105 {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26880);
					i5aa7c7ab235f9096(cx, fp.wrapping_add(56832), v104[0], v104[1], v48, v62, v65, true);
					v111 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					core::ptr::copy((v111 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
					v115 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v116 = (fp as u64).wrapping_add(33792);
					v117 = v62.wrapping_add(4u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					v119 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v104[0], v104[1], v48, v118);
					v120 = (fp as u64).wrapping_add(35840);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(56832), v104[0], v104[1], v119, v115);
					v122 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v122 as u64) as *const u8, (v116 as u64) as *mut u8, 64);
					v125 = (((v117 as u64)) as *const u32).read_unaligned();
					v126 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v104[0], v104[1], v48, v125);
					v127 = (fp as u64).wrapping_add(38144);
					v129 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v104[0], v104[1], v48, v129);
					v131 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v116 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v133 = (((v131 as u64)) as *const u64).read_unaligned();
					v135 = (((v133.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v136 = (fp as u64).wrapping_add(41472);
					ieb1dad3b55a1a739(cx, fp.wrapping_add(56832), v104[0], v104[1], v130, v108, v135);
					v138 = (fp as u64).wrapping_add(82944);
					core::ptr::copy((v138 as u64) as *const u8, (v127 as u64) as *mut u8, 104);
					v141 = (fp as u64).wrapping_add(44800);
					ief6abc426847178a(cx, fp.wrapping_add(56832), v104[0], v104[1], v108, v116, v126, v127);
					v143 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v143 as u64) as *const u8, (v141 as u64) as *mut u8, 360);
					i4ddff86df85d0554(cx, fp.wrapping_add(56832), v104[0], v104[1], v141, v126, v73);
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

