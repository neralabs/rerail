//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic163821b40ff6953(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: R<4>, a5: R<2>) -> R<2> {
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
		v40 = i8096fd2ab1584026(cx, fp.wrapping_add(37376), v3, v33, v39);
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
						v80 = i8a1bacc1ddd2b410(cx, fp.wrapping_add(37376), v56, a0, a1, v40, v66, v78);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = i38e8d9c44228eb5b(cx, fp.wrapping_add(37376), v56, v81, v82, v40);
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
									v108 = i65703b795ab6991b(cx, fp.wrapping_add(37376), v98, a0, a1, a2, v83, a3, a4, a5, splat(0u32 as u32));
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
												i57589ced2cde0dff(cx, fp.wrapping_add(46592), v147, a0, v129);
												v174 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											} else {
												ie57d6f7279e52dbe(cx, fp.wrapping_add(46592), v147, v166, v129);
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
								v154 = i38e8d9c44228eb5b(cx, fp.wrapping_add(37376), v136, v153, v82, v40);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v185 = lda_u64(v67, v162);
									v186 = lda_u64(v67, v162);
									v188 = lda_u32_o(add64(v186, splat64(324u64 as u64)), v162);
									v195 = lda_u32_o(add64(v185, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v188, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v162);
									v198 = bsl_r(v162, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v195.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v160);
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
									iafa52f72c0e2f169(cx, fp.wrapping_add(37376), v136, a0, a1, a2, v40, v80);
									v211 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								} else {
									i3dc9682252407c73(cx, fp.wrapping_add(37376), v136, v204, a1, a2, v40, v80);
									v215 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							id2e2e50250340105(cx, fp.wrapping_add(37376), v136, a0, a1, v202, v40, v154);
							v220 = i360cee4bbb17807a(cx, fp.wrapping_add(37376), v136, v202);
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
															v258 = if6a649ba5bd9c485(cx, fp.wrapping_add(37376), v247, a0, v129, v223);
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
													v266 = i3d7e669b495db321(cx, fp.wrapping_add(37376), v255, a0, a1, a2, v40, v80, v223);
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
																v289 = i9490c9cccdfbe091(cx, fp.wrapping_add(37376), v284, a0, v288, v82, v40, v154, v80, v223, v201);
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
															v302 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v299, a0, a1, a2, v223, splat((1i64 as i32) as u32), a4, a5, v225);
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
												v310 = i360cee4bbb17807a(cx, fp.wrapping_add(37376), v279, v202);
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
											v320 = i65703b795ab6991b(cx, fp.wrapping_add(37376), v315, a0, a1, a2, v154, a3, a4, a5, v230);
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
					v330 = i270af7355fdaf75b(cx, fp.wrapping_add(37376), v93, v328, v329, v40);
					v332 = cne_r(v330, splat(4294967295u32 as u32));
					v333 = and_r(v93, v332);
					v334 = any(&v333);
					if v334 {
						v337 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v333, 56);
						v339 = fla((fp as u64).wrapping_add(37384), 56);
						v340 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v345 = lda_u32_o(add64(v340, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v330)), R([vdupq_n_u32(0); 2]))), v333);
						v346 = ibf9e1b598925b944(cx, fp.wrapping_add(37376), v333, v329, v330);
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
							v372 = i3156f28262064e8b(cx, fp.wrapping_add(45568), v352, a0, v371);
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
												v395 = i28bff93f3d188b52(cx, fp.wrapping_add(37376), v391, a0);
												v397 = ne64(v395, splat64(0u64 as u64));
												v398 = and_r(v391, v397);
												v399 = any(&v398);
												if v399 {
													{ let mut b = bits(&v398); if b != 0 { let a = l64(add64(v395, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v406 = iad6ab7358b5c5d09(cx, fp.wrapping_add(37376), v391, a0, a1, a2, v372, v376);
												v408 = ceq_r(v406, R([vdupq_n_u32(0); 2]));
												v409 = and_r(v391, v408);
												v410 = bic_r(v391, v409);
												v411 = bic_r(v410, v377);
												v412 = any(&v411);
												if v412 {
													v415 = lda_u64(add64(v372, splat64(600u64 as u64)), v411);
													v421 = lda_u32(add64(v372, add64(v415, cat_w(mul_r(splat(4u32 as u32), v376), R([vdupq_n_u32(0); 2])))), v411);
													v422 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v411, a0, a1, a2, v376, v421, a4, a5, v378);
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
										i57589ced2cde0dff(cx, fp.wrapping_add(46592), v476, a0, v466);
										v510 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									} else {
										ie57d6f7279e52dbe(cx, fp.wrapping_add(46592), v476, v481, v466);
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
							v495 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v491.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v496 = bic_r(v455, v495);
							v498 = bsl_r(v496, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v499 = ide62d0842c1e6181(cx, fp.wrapping_add(37376), v455, a0, a1);
							v500 = v498;
							v501 = i41afd33f8005fa48(cx, fp.wrapping_add(37376), v455, v329, v500, v499);
							v502 = sub_r(R([vdupq_n_u32(0); 2]), v500);
							v503 = i41afd33f8005fa48(cx, fp.wrapping_add(37376), v455, v329, v502, v499);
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
											i79349e94a97c2771(cx, fp.wrapping_add(37376), v527, a0, v466);
											v547 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										} else {
											ic7fee0b885b36bd7(cx, fp.wrapping_add(37376), v527, v539, v466);
											v551 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v527, 368);
									v555 = i360cee4bbb17807a(cx, fp.wrapping_add(37376), v527, v537);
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
														v577 = i3d7e669b495db321(cx, fp.wrapping_add(37376), v573, a0, a1, a2, v40, v466, v558);
														v578 = ceq_r(v577, R([vdupq_n_u32(0); 2]));
														v579 = v578;
														v580 = bic_r(v573, v579);
														v581 = any(&v580);
														if v581 {
															v584 = i9fdc4175937e5d69(cx, fp.wrapping_add(37376), v580, a0, a1, a2, v40, v558, (-1i64 as i32));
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
															v596 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v593, a0, a1, a2, v558, v502, a4, a5, v560);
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
														v610 = i360cee4bbb17807a(cx, fp.wrapping_add(37376), v603, v537);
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
								v613 = i28bff93f3d188b52(cx, fp.wrapping_add(37376), v534, a0);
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
												i57589ced2cde0dff(cx, fp.wrapping_add(46592), v620, a0, v473);
												v636 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											} else {
												ie57d6f7279e52dbe(cx, fp.wrapping_add(46592), v620, v628, v473);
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
													{ let mut b = bits(&v668); if b != 0 { let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v676 = if6a649ba5bd9c485(cx, fp.wrapping_add(37376), v662, a0, v473, v648);
												v677 = ceq_r(v676, R([vdupq_n_u32(0); 2]));
												v678 = v677;
												v679 = bic_r(v662, v678);
												v680 = any(&v679);
												if v680 {
													v682 = i3d7e669b495db321(cx, fp.wrapping_add(37376), v679, a0, a1, a2, v40, v473, v648);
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
													v692 = i9fdc4175937e5d69(cx, fp.wrapping_add(37376), v689, a0, a1, a2, v40, v648, (1i64 as i32));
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
													v704 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v701, a0, a1, a2, v648, v500, a4, a5, v650);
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
																i57589ced2cde0dff(cx, fp.wrapping_add(37376), v746, a0, v734);
																v759 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															} else {
																ie57d6f7279e52dbe(cx, fp.wrapping_add(37376), v746, v751, v734);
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
																			i57589ced2cde0dff(cx, fp.wrapping_add(37376), v794, a0, v781);
																			v808 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		} else {
																			ie57d6f7279e52dbe(cx, fp.wrapping_add(37376), v794, v800, v781);
																			v812 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v794, 80);
																	v817 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v818 = bsl_r(v794, v817, v782);
																	v819 = i19b045b2055f7c62(cx, fp.wrapping_add(37376), v794, v798);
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
																							{ let mut b = bits(&v842); if b != 0 { let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v850 = i03843da9d59897e0(cx, fp.wrapping_add(37376), v836, a0, v798, splat(v822 as u32));
																						v851 = ceq_r(v850, splat(4294967295u32 as u32));
																						v853 = orr_r(v851, cge_r(v850, v488));
																						v854 = v853;
																						v855 = bic_r(v836, v854);
																						v856 = any(&v855);
																						if v856 {
																							v858 = if6a649ba5bd9c485(cx, fp.wrapping_add(37376), v855, a0, v818, v850);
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
																							v868 = i3d7e669b495db321(cx, fp.wrapping_add(37376), v865, a0, a1, a2, v40, v466, v850);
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
																							v878 = i9fdc4175937e5d69(cx, fp.wrapping_add(37376), v875, a0, a1, a2, v40, v850, (-1i64 as i32));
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
																							v890 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v887, a0, a1, a2, v850, v502, a4, a5, v824);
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
																		{ let mut b = bits(&v930); if b != 0 { let a = l64(add64(v613, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v938 = if6a649ba5bd9c485(cx, fp.wrapping_add(37376), v924, a0, v466, splat(v910 as u32));
																	v939 = ceq_r(v938, R([vdupq_n_u32(0); 2]));
																	v940 = v939;
																	v941 = bic_r(v924, v940);
																	v942 = any(&v941);
																	if v942 {
																		v944 = if6a649ba5bd9c485(cx, fp.wrapping_add(37376), v941, a0, v473, splat(v910 as u32));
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
																		v953 = i3d7e669b495db321(cx, fp.wrapping_add(37376), v950, a0, a1, a2, v40, v466, splat(v910 as u32));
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
																		v963 = i9fdc4175937e5d69(cx, fp.wrapping_add(37376), v960, a0, a1, a2, v40, splat(v910 as u32), (-1i64 as i32));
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
																		v975 = i1471d0c933265d52(cx, fp.wrapping_add(37376), v972, a0, a1, a2, splat(v910 as u32), v502, a4, a5, v912);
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

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic171dbce8d2854ff(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i5092518686e3abc2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic17a712a4daf8197(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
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
					v36 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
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
												v75 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v61)), R([vdupq_n_u32(0); 2]))), v67);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = lda_u32(add64(a0, cat_w(v89, R([vdupq_n_u32(0); 2]))), v78);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v97 = lda_u32(add64(a0, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v78);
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

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1b78214dab38b59(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i5125f1878ad35adf(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1df624804cf9ed4(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic1ec91341d69ac82(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	v0 = k;
	v6 = ia0d3411b2465e453(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v7 = i4ea9f200b04bb09c(cx, fp.wrapping_add(3072), v0, a0, a1, a2, 2u32, a3);
	return v6.wrapping_add(((v7 as u32)));
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic23425dfdb627ff7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v13: R<2>;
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
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v194: u32;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: u64;
	let mut v217: bool;
	let mut v226: u64;
	let mut v227: bool;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v270: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v325: u64;
	let mut v326: R<4>;
	let mut v327: u64;
	let mut v288: u32;
	let mut v294: u64;
	let mut v299: R<2>;
	let mut v301: u32;
	let mut v307: u64;
	let mut v312: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v314: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(25088), v13);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25088), v13, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25088), v13, v68);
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
			v110 = and_r(v13, v109);
			v111 = bic_r(v13, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139, v140) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v136);
							if v141 {
								v148 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v149 = and_r(v136, v148);
								v150 = any(&v149);
								if v150 {
									'b24: {
										v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v161 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v164 = splat(if ((v161.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
										v165 = and_r(v149, v164);
										v166 = bic_r(v149, v165);
										v167 = bic_r(v166, v117);
										v168 = any(&v167);
										if v168 {
											v171 = i0c2b0ca9b5068e7c(cx, fp.wrapping_add(25088), v167, v124, v127, v137, v133);
											if v171 {
												v182 = bsl_r(v167, add_r(v138, splat(((v161 & 268435455u32)) as u32)), v138);
												(v174, v175, v176) = (v182, v139, v140);
												break 'b24;
											} else {
												v186 = bsl_r(v167, add_r(v139, splat(((v161 & 268435455u32)) as u32)), v139);
												v188 = bsl_r(v167, add_r(v140, splat(1u32 as u32)), v140);
												(v174, v175, v176) = (v138, v186, v188);
												break 'b24;
											}
										} else {
											(v174, v175, v176) = (v138, v139, v140);
											break 'b24;
										}
									}
									v177 = bic_r(v149, v117);
									v178 = any(&v177);
									if v178 {
										v190 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139, v140) = (v177, v190, v174, v175, v176);
										continue 'l12;
									} else {
										(v143, v144, v145) = (v175, v174, v176);
										break 'b17;
									}
								} else {
									(v143, v144, v145) = (v139, v138, v140);
									break 'b17;
								}
							} else {
								(v143, v144, v145) = (v139, v138, v140);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v194 != 0u32)) {
									v205 = 0u32;
									break 'b29;
								} else {
									v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v201 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v200);
									v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v205 = v203;
									break 'b29;
								}
							}
							v206 = v76.wrapping_add(28u64);
							v207 = (((v206 as u64)) as *const u32).read_unaligned();
							v208 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v207);
							v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = 4u32.wrapping_mul(v132);
							v216 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
							v217 = ide5e70a0c2d208a8(cx, fp.wrapping_add(25088), v118, v87, 4u32, v216);
							if ((!v217)) {
								return ;
							} else {
								if v119 {
									v226 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
									v227 = ide5e70a0c2d208a8(cx, fp.wrapping_add(25088), v118, v87, 7u32, v226);
									if ((!v227)) {
										return ;
									} else {
										if v119 {
											v234 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v235 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v234);
											ib8141bf3c17ad556(cx, fp.wrapping_add(25088), v118, v124, v127, v235, v129, v133, 3u32);
											v238 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v239 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v238);
											v240 = (((v206 as u64)) as *const u32).read_unaligned();
											v241 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v240);
											v243 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v244 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v118, v62, v243);
											(v247, v248, v249, v250) = (v118, 0u32, splat(v210 as u32), splat(v205 as u32));
											'l38: loop {
												'b43: {
													v251 = any(&v247);
													if v251 {
														v257 = splat(if ((v248 < v129)) { u32::MAX } else { 0 });
														v258 = and_r(v247, v257);
														v259 = any(&v258);
														if v259 {
															'b50: {
																v262 = v127.wrapping_add(324u64);
																v263 = (((v262 as u64)) as *const u32).read_unaligned();
																v270 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v263.wrapping_mul(v248).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v273 = splat(if ((v270.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
																v274 = and_r(v258, v273);
																v275 = bic_r(v258, v274);
																v276 = bic_r(v275, v117);
																v277 = any(&v276);
																if v277 {
																	v280 = i0c2b0ca9b5068e7c(cx, fp.wrapping_add(25088), v276, v124, v127, v248, v133);
																	if v280 {
																		v288 = (((v262 as u64)) as *const u32).read_unaligned();
																		v294 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v288.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v294 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v249))[last(&v276)] as u32));
																		v299 = bsl_r(v276, add_r(v249, splat(((v270 & 268435455u32)) as u32)), v249);
																		(v283, v284) = (v299, v250);
																		break 'b50;
																	} else {
																		v301 = (((v262 as u64)) as *const u32).read_unaligned();
																		v307 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v301.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v307 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(805306368u32 as u32), v250))[last(&v276)] as u32));
																		v312 = bsl_r(v276, add_r(v250, splat(((v270 & 268435455u32)) as u32)), v250);
																		(v283, v284) = (v249, v312);
																		break 'b50;
																	}
																} else {
																	(v283, v284) = (v249, v250);
																	break 'b50;
																}
															}
															v285 = bic_r(v258, v117);
															v286 = any(&v285);
															if v286 {
																v314 = v248.wrapping_add(1u32);
																(v247, v248, v249, v250) = (v285, v314, v283, v284);
																continue 'l38;
															} else {
																(v253, v254) = (v284, v283);
																break 'b43;
															}
														} else {
															(v253, v254) = (v250, v249);
															break 'b43;
														}
													} else {
														(v253, v254) = (v250, v249);
														break 'b43;
													}
												}
												if v119 {
													(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v253)[last(&v118)] as u32));
													(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v118)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													v325 = v244.wrapping_add(336u64);
													v326 = cat_w(v145, R([vdupq_n_u32(0); 2]));
													v327 = (((v325 as u64)) as *const u64).read_unaligned();
													(((v325 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v327 as u64), v326))[last(&v118)] as u64));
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

/// `enc_raw`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic234a83f37dc5c0e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	'b3: {
		v0 = k;
		v172 = fla((fp as u64).wrapping_add(0), 4);
		v173 = (fp as u64).wrapping_add(0);
		v174 = a1.wrapping_sub(v173);
		v175 = add64(v172, splat64(v174 as u64));
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v30 = add_r(v29, a2);
			v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v33 = ic2fd1fb6d8915521(cx, fp.wrapping_add(13312), v25, a0, v30, v32);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(v175, splat64(384u64 as u64));
					v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32_o(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 2]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words2(v67); let w1 = words2(v68); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v73 = i4a784940ba2dc954(cx, fp.wrapping_add(13312), v44, v71, v72);
					v74 = ic2fd1fb6d8915521(cx, fp.wrapping_add(13312), v44, a0, v69, v73);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32_o(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 2]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words2(v108); let w1 = words2(v109); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64_o(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 2]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v174 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32_o(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic284b7d0f97dad70(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `delta_instance`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2c17aa8155b9af3(cx: &Cx, fp: *mut u8, k: R<2>, a2: u32) -> u32 {
	let a0: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2e1a432c3adcae4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i1daff8cd068f0f7a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i1daff8cd068f0f7a(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `phase_stats`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2ef81c650047d30(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v37); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v39); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = ia16a2e87b04ca48e(cx, fp.wrapping_add(16896), v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32_o(add64(v25, v35), v44);
				v84 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = ic2fd1fb6d8915521(cx, fp.wrapping_add(16896), v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i94c1a4be89c9d8db(cx, fp.wrapping_add(18432), v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = i478c5dd99aad977e(cx, fp.wrapping_add(16896), v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = i478c5dd99aad977e(cx, fp.wrapping_add(16896), v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64_o(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 2]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64_o(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `own_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic2fd1fb6d8915521(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32_o(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v15);
			v29 = iffce05abcdedde26(cx, fp.wrapping_add(9216), v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = i94c1a4be89c9d8db(cx, fp.wrapping_add(10752), v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic37ab3f12a8ee771(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ifc6e8bfb6c2158da(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_region`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ic3d2c27e4dec55ea(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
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

