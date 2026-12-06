//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibf4ecd965f6fc163(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>) -> R<2> {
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
		v40 = i7baeab61bf5819cd(cx, fp.wrapping_add(37376), v3, v33, v39);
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
						v80 = i3cd481cea045583a(cx, fp.wrapping_add(37376), v56, a0, a1, v40, v66, v78);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(37376), v56, v81, v82, v40);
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
									v108 = i714fe9d6eed6c894(cx, fp.wrapping_add(37376), v98, a0, a1, a2, v83, a3, splat64(a4 as u64), a5, splat(0u32 as u32));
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
												i076be9ed149cb9ff(cx, fp.wrapping_add(46592), v147, a0, v129);
												v174 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v147, 80);
												break 'b45;
											} else {
												ib456cca0e4dcbdbf(cx, fp.wrapping_add(46592), v147, v166, v129);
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
								v154 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(37376), v136, v153, v82, v40);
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
									ib31d18ca4983dfb0(cx, fp.wrapping_add(37376), v136, a0, a1, a2, v40, v80);
									v211 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								} else {
									i2b6b05682101c6ae(cx, fp.wrapping_add(37376), v136, v204, a1, a2, v40, v80);
									v215 = fla((fp as u64).wrapping_add(72192), 368);
									cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v136, 368);
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							i2ac4c42211cf9d7d(cx, fp.wrapping_add(37376), v136, a0, a1, v202, v40, v154);
							v220 = i3d6b1032ff353a66(cx, fp.wrapping_add(37376), v136, v202);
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
															v258 = if57d43a83d6977b7(cx, fp.wrapping_add(37376), v247, a0, v129, v223);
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
													v266 = i91e92ff8632646fc(cx, fp.wrapping_add(37376), v255, a0, a1, a2, v40, v80, v223);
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
																v289 = i37a03c196296503c(cx, fp.wrapping_add(37376), v284, a0, v288, v82, v40, v154, v80, v223, v201);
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
															v302 = ib3e50f19ae67a6cd(cx, fp.wrapping_add(37376), v299, a0, a1, a2, v223, splat((1i64 as i32) as u32), splat64(a4 as u64), a5, v225);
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
												v310 = i3d6b1032ff353a66(cx, fp.wrapping_add(37376), v279, v202);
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
											v320 = i714fe9d6eed6c894(cx, fp.wrapping_add(37376), v315, a0, a1, a2, v154, a3, splat64(a4 as u64), a5, v230);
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
					v330 = i5ca7bb0157efcb52(cx, fp.wrapping_add(37376), v93, v328, v329, v40);
					v332 = cne_r(v330, splat(4294967295u32 as u32));
					v333 = and_r(v93, v332);
					v334 = any(&v333);
					if v334 {
						v337 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v329), &v333, 56);
						v339 = fla((fp as u64).wrapping_add(37384), 56);
						v340 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v345 = lda_u32_o(add64(v340, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v330)), R([vdupq_n_u32(0); 2]))), v333);
						v346 = if82829e9d6bfe3d1(cx, fp.wrapping_add(37376), v333, v329, v330);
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
							v372 = if7c502eb9662b5bd(cx, fp.wrapping_add(45568), v352, a0, v371);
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
												v395 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(37376), v391, a0);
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
												v406 = ic0110ab1eaed4201(cx, fp.wrapping_add(37376), v391, a0, a1, a2, v372, v376);
												v408 = ceq_r(v406, R([vdupq_n_u32(0); 2]));
												v409 = and_r(v391, v408);
												v410 = bic_r(v391, v409);
												v411 = bic_r(v410, v377);
												v412 = any(&v411);
												if v412 {
													v415 = lda_u64(add64(v372, splat64(600u64 as u64)), v411);
													v421 = lda_u32(add64(v372, add64(v415, cat_w(mul_r(splat(4u32 as u32), v376), R([vdupq_n_u32(0); 2])))), v411);
													v422 = ib3e50f19ae67a6cd(cx, fp.wrapping_add(37376), v411, a0, a1, a2, v376, v421, splat64(a4 as u64), a5, v378);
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
										i076be9ed149cb9ff(cx, fp.wrapping_add(46592), v476, a0, v466);
										v510 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v476, 80);
										break 'b55;
									} else {
										ib456cca0e4dcbdbf(cx, fp.wrapping_add(46592), v476, v481, v466);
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
							v499 = i199fcb7e537e1262(cx, fp.wrapping_add(37376), v455, a0, a1);
							v500 = v498;
							v501 = i8f160848b343db11(cx, fp.wrapping_add(37376), v455, v329, v500, v499);
							v502 = sub_r(R([vdupq_n_u32(0); 2]), v500);
							v503 = i8f160848b343db11(cx, fp.wrapping_add(37376), v455, v329, v502, v499);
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
											i86b2e97bcd0a1571(cx, fp.wrapping_add(37376), v527, a0, v466);
											v547 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										} else {
											i132e64be3254b9d7(cx, fp.wrapping_add(37376), v527, v539, v466);
											v551 = fla((fp as u64).wrapping_add(55296), 368);
											cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v527, 368);
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v527, 368);
									v555 = i3d6b1032ff353a66(cx, fp.wrapping_add(37376), v527, v537);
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
														v577 = i91e92ff8632646fc(cx, fp.wrapping_add(37376), v573, a0, a1, a2, v40, v466, v558);
														v578 = ceq_r(v577, R([vdupq_n_u32(0); 2]));
														v579 = v578;
														v580 = bic_r(v573, v579);
														v581 = any(&v580);
														if v581 {
															v584 = ic24c2aa7a6e57b04(cx, fp.wrapping_add(37376), v580, a0, a1, a2, v40, v558, (-1i64 as i32));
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
															v596 = ib3e50f19ae67a6cd(cx, fp.wrapping_add(37376), v593, a0, a1, a2, v558, v502, splat64(a4 as u64), a5, v560);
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
														v610 = i3d6b1032ff353a66(cx, fp.wrapping_add(37376), v603, v537);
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
								v613 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(37376), v534, a0);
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
												i076be9ed149cb9ff(cx, fp.wrapping_add(46592), v620, a0, v473);
												v636 = fla((fp as u64).wrapping_add(55296), 80);
												cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v620, 80);
												break 'b103;
											} else {
												ib456cca0e4dcbdbf(cx, fp.wrapping_add(46592), v620, v628, v473);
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
												v676 = if57d43a83d6977b7(cx, fp.wrapping_add(37376), v662, a0, v473, v648);
												v677 = ceq_r(v676, R([vdupq_n_u32(0); 2]));
												v678 = v677;
												v679 = bic_r(v662, v678);
												v680 = any(&v679);
												if v680 {
													v682 = i91e92ff8632646fc(cx, fp.wrapping_add(37376), v679, a0, a1, a2, v40, v473, v648);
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
													v692 = ic24c2aa7a6e57b04(cx, fp.wrapping_add(37376), v689, a0, a1, a2, v40, v648, (1i64 as i32));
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
													v704 = ib3e50f19ae67a6cd(cx, fp.wrapping_add(37376), v701, a0, a1, a2, v648, v500, splat64(a4 as u64), a5, v650);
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
																i076be9ed149cb9ff(cx, fp.wrapping_add(37376), v746, a0, v734);
																v759 = fla((fp as u64).wrapping_add(46080), 80);
																cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v746, 80);
																break 'b160;
															} else {
																ib456cca0e4dcbdbf(cx, fp.wrapping_add(37376), v746, v751, v734);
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
																			i076be9ed149cb9ff(cx, fp.wrapping_add(37376), v794, a0, v781);
																			v808 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		} else {
																			ib456cca0e4dcbdbf(cx, fp.wrapping_add(37376), v794, v800, v781);
																			v812 = fla((fp as u64).wrapping_add(46080), 80);
																			cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v794, 80);
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v794, 80);
																	v817 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v818 = bsl_r(v794, v817, v782);
																	v819 = ib43c08829b080cd1(cx, fp.wrapping_add(37376), v794, v798);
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
																						v850 = ia3f811b82ead49cc(cx, fp.wrapping_add(37376), v836, a0, v798, splat(v822 as u32));
																						v851 = ceq_r(v850, splat(4294967295u32 as u32));
																						v853 = orr_r(v851, cge_r(v850, v488));
																						v854 = v853;
																						v855 = bic_r(v836, v854);
																						v856 = any(&v855);
																						if v856 {
																							v858 = if57d43a83d6977b7(cx, fp.wrapping_add(37376), v855, a0, v818, v850);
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
																							v868 = i91e92ff8632646fc(cx, fp.wrapping_add(37376), v865, a0, a1, a2, v40, v466, v850);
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
																							v878 = ic24c2aa7a6e57b04(cx, fp.wrapping_add(37376), v875, a0, a1, a2, v40, v850, (-1i64 as i32));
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
																							v890 = ib3e50f19ae67a6cd(cx, fp.wrapping_add(37376), v887, a0, a1, a2, v850, v502, splat64(a4 as u64), a5, v824);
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
																	v938 = if57d43a83d6977b7(cx, fp.wrapping_add(37376), v924, a0, v466, splat(v910 as u32));
																	v939 = ceq_r(v938, R([vdupq_n_u32(0); 2]));
																	v940 = v939;
																	v941 = bic_r(v924, v940);
																	v942 = any(&v941);
																	if v942 {
																		v944 = if57d43a83d6977b7(cx, fp.wrapping_add(37376), v941, a0, v473, splat(v910 as u32));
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
																		v953 = i91e92ff8632646fc(cx, fp.wrapping_add(37376), v950, a0, a1, a2, v40, v466, splat(v910 as u32));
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
																		v963 = ic24c2aa7a6e57b04(cx, fp.wrapping_add(37376), v960, a0, a1, a2, v40, splat(v910 as u32), (-1i64 as i32));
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
																		v975 = ib3e50f19ae67a6cd(cx, fp.wrapping_add(37376), v972, a0, a1, a2, splat(v910 as u32), v502, splat64(a4 as u64), a5, v912);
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

/// `runs_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibfa295506b7b899e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let _ix = words2(v19); let _ab: u64 = 0u64.wrapping_add((v11 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `consolidate_place_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibfac061bc55e9cff(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(39936), v6);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(39936), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(39936), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			ibe8b6f02b109bb1b(cx, fp.wrapping_add(39936), v6, v51, v65, v68, true);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(59904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 4);
			i21153c6e1143428c(cx, fp.wrapping_add(39936), v6, v131, v127);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(43008), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v137);
			ic61aa3a7f9e4a95c(cx, fp.wrapping_add(39936), v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `merge_passes_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibff23bcdf37a8a45(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v33: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		iad9e486a0ca9127d(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(26112), v2, v18, v15);
		v21 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v24 = (((v19.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v25);
		v28 = (((v24.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v28 < v15)) {
			v33 = v15;
			break 'b3;
		} else {
			v33 = 0u32;
			break 'b3;
		}
	}
	return v33;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic0064f8718000b2d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: bool, a5: u64, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v59: R<2>;
	let mut v50: R<4>;
	let mut v191: u64;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v126: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	'b3: {
		v3 = k;
		v25 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v28 = a0.wrapping_add(200u64);
		v29 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
		v31 = (fp as u64).wrapping_add(13876);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 2u32);
		if v33 {
			v35 = (fp as u64).wrapping_add(13868);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 1u32);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v33;
			break 'b3;
		}
	}
	'b6: {
		if v40 {
			v42 = (fp as u64).wrapping_add(13864);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (v43 != 0u32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v59 = a7;
			break 'b9;
		} else {
			v50 = fla((fp as u64).wrapping_add(10752), 4);
			v191 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v52 = ic4a88f649aa8b50b(cx, fp.wrapping_add(13824), v3, splat64(a0 as u64), a1, a2, a3, v191);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v3, v54);
			v56 = bic_r(v3, v55);
			v57 = any(&v56);
			if v57 {
				v61 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v28 as u64) as *const u8, (v61 as u64) as *mut u8, 56);
				v63 = (((v61 as u64)) as *const u64).read_unaligned();
				v64 = (fp as u64).wrapping_add(19488);
				v65 = (((v64 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(v65 as u32), a3);
				v70 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v63 as u64))) as *const u32, v66.0[r], v56.0[r]); r += 1; } R(_o) };
				v71 = ie57194e366189d18(cx, fp.wrapping_add(22016), v56, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v56);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = ia238f23fa9a9e89a(cx, fp.wrapping_add(13824), v56, a0);
				v78 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v56, v52), 1);
				(v81, v82, v83, v84, v85) = (v56, v78, v55, a7, a7);
				'l12: loop {
					'b17: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b22: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i966efd7b06d1e6d0(cx, fp.wrapping_add(13824), v96, splat64(a0 as u64), a1, a2, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										if ((v75 != 0u64)) {
											{ let b = bits(&v103); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v75.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v111 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v112 = mul_r(splat(4u32 as u32), v100);
									v117 = lda_u32(add64(v71, add64(v111, cat_w(v112, R([vdupq_n_u32(0); 2])))), v96);
									v119 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v117.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v120 = and_r(v96, v119);
									v121 = bic_r(v96, v120);
									v122 = bic_r(v121, v83);
									v123 = any(&v122);
									if v123 {
										'b28: {
											core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
											v130 = (((v31 as u64)) as *const u32).read_unaligned();
											v131 = (v130 == 4u32);
											if v131 {
												v140 = (fp as u64).wrapping_add(13868);
												v141 = (((v140 as u64)) as *const u32).read_unaligned();
												v143 = bsl_r(v122, splat(if ((v141 == 1u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
												v146 = v143;
												break 'b28;
											} else {
												v146 = splat(if v131 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v147 = v146;
											v148 = and_r(v122, v147);
											v149 = any(&v148);
											if v149 {
												v151 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v148, v71, v100, v74);
												v154 = bsl_r(v148, lt64s(splat64(((v27 as i64)) as u64), v151), v146);
												v157 = v154;
												break 'b33;
											} else {
												v157 = v146;
												break 'b33;
											}
										}
										v158 = v157;
										v159 = and_r(v122, v158);
										v160 = orr_r(v120, v159);
										v161 = bic_r(v122, v160);
										v162 = bic_r(v161, v83);
										v163 = any(&v162);
										if v163 {
											v165 = ic0110ab1eaed4201(cx, fp.wrapping_add(13824), v162, splat64(a0 as u64), a1, a2, v71, v100);
											v167 = ceq_r(v165, R([vdupq_n_u32(0); 2]));
											v168 = and_r(v162, v167);
											v169 = orr_r(v160, v168);
											v170 = bic_r(v162, v169);
											v171 = bic_r(v170, v83);
											v172 = any(&v171);
											if v172 {
												v176 = ide5dc4b12b2f223c(cx, fp.wrapping_add(13824), v171, a0, a1, a2, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v84);
												v177 = bsl_r(v171, v176, v84);
												if a4 {
													v180 = bsl_r(v171, v176, v85);
													v181 = orr_r(v83, v171);
													(v134, v135, v136) = (v181, v177, v180);
													break 'b27;
												} else {
													(v134, v135, v136) = (v83, v177, v85);
													break 'b27;
												}
											} else {
												(v134, v135, v136) = (v83, v84, v85);
												break 'b27;
											}
										} else {
											(v134, v135, v136) = (v83, v84, v85);
											break 'b27;
										}
									} else {
										(v134, v135, v136) = (v83, v84, v85);
										break 'b27;
									}
								}
								v137 = bic_r(v96, v134);
								v138 = any(&v137);
								if v138 {
									v184 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v185 = add_r(v184, v112);
									v188 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v137, v185), 1);
									(v81, v82, v83, v84, v85) = (v137, v188, v134, v135, v136);
									continue 'l12;
								} else {
									(v88, v89, v90) = (v134, v135, v136);
									break 'b17;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b17;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b17;
						}
					}
					v91 = bic_r(v56, v88);
					v92 = bsl_r(v91, v89, v90);
					v59 = v92;
					break 'b9;
				}
			} else {
				v59 = a7;
				break 'b9;
			}
		}
	}
	return v59;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic0090656dffa3a77(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: u64;
	let mut v156: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v168: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(38912), v8);
	v56 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(38912), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = v78.wrapping_add(360u64);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				v106 = cne_r(v93, splat(0u32 as u32));
				v107 = and_r(v102, v106);
				v108 = orr_r(v101, v107);
				v109 = bic_r(v102, v108);
				v110 = any(&v109);
				if v110 {
					'b14: {
						v113 = (fp as u64).wrapping_add(19968);
						v114 = (fp as u64).wrapping_add(26880);
						iad9e486a0ca9127d(cx, fp.wrapping_add(38912), v109, v53, v67, v70, false);
						v116 = (fp as u64).wrapping_add(58880);
						core::ptr::copy((v116 as u64) as *const u8, (v114 as u64) as *mut u8, 216);
						core::ptr::copy((v116 as u64) as *const u8, (v113 as u64) as *mut u8, 216);
						v120 = (((v114.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v121 = (fp as u64).wrapping_add(33792);
						v122 = v67.wrapping_add(4u64);
						v123 = (((v122 as u64)) as *const u32).read_unaligned();
						v124 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v109, v53, v123);
						v125 = (fp as u64).wrapping_add(35840);
						ieb18acef1b9e67bd(cx, fp.wrapping_add(38912), v109, v124, v120);
						v127 = (fp as u64).wrapping_add(41984);
						core::ptr::copy((v127 as u64) as *const u8, (v125 as u64) as *mut u8, 64);
						core::ptr::copy((v127 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
						v131 = (((v125.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v132 = (((v122 as u64)) as *const u32).read_unaligned();
						v133 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v109, v53, v132);
						v134 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v136 = (((v134 as u64)) as *const u64).read_unaligned();
						v138 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v138 != 0u32)))) {
							i1ef3a793db30804e(cx, fp.wrapping_add(38912), v109, v113, v133);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						i21172accf3233578(cx, fp.wrapping_add(38912), v109, v113, v121, v133, 0u64);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v148 = (((v134 as u64)) as *const u64).read_unaligned();
						v150 = (((v148.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v150 != 0u32)))) {
							v154 = v78.wrapping_add(372u64);
							v156 = (((v133.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v154 as u64)) as *mut u32).write_unaligned(((v156 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
					v162 = (((v134 as u64)) as *const u64).read_unaligned();
					v164 = (((v162.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v164 != 0u32)) {
						v168 = (((v131.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v79 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v168)));
						return ;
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
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic0110ab1eaed4201(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v40: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: u32;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v20 = (l64(a0)[first(&v2) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = (l64(a3)[first(&v2) & 7] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			(v36, v37, v38, v39) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v40 = any(&v36);
					if v40 {
						v47 = add64(a0, splat64(176u64 as u64));
						v48 = lda_u64(v47, v36);
						v52 = lda_u32(add64(v48, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
						v54 = clt_r(splat(v37 as u32), v52);
						v55 = and_r(v36, v54);
						v56 = any(&v55);
						if v56 {
							'b12: {
								v62 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v37))) as u32));
								v63 = lda_u64(v47, v55);
								v64 = cat_w(v62, R([vdupq_n_u32(0); 2]));
								v66 = lda_u32(add64(v63, v64), v55);
								v68 = ceq_r(v66, splat(3u32 as u32));
								v69 = and_r(v55, v68);
								v70 = bic_r(v55, v68);
								v71 = any(&v69);
								if v71 {
									v74 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v69, a3, a4, splat(v37 as u32));
									v75 = lda_u64(v47, v69);
									v79 = lda_u32(add64(v75, cat_w(add_r(v62, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v69);
									v82 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v69, a3, a4, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v79.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
									v84 = ne64(v74, v82);
									v85 = and_r(v69, v84);
									v86 = bsl_r(v85, splat(if false { u32::MAX } else { 0 }), v38);
									v87 = orr_r(v39, v85);
									(v90, v91) = (v86, v87);
									break 'b12;
								} else {
									(v90, v91) = (v38, v39);
									break 'b12;
								}
							}
							'b17: {
								v92 = any(&v70);
								if v92 {
									'b18: {
										v94 = lda_u64(v47, v70);
										v96 = lda_u32(add64(v94, v64), v70);
										v97 = ceq_r(v96, splat(2u32 as u32));
										v99 = orr_r(v97, ceq_r(v96, splat(4u32 as u32)));
										v101 = orr_r(v99, ceq_r(v96, splat(5u32 as u32)));
										v102 = v101;
										v103 = and_r(v70, v102);
										v104 = any(&v103);
										if v104 {
											v112 = i76a67fe81132699f(cx, fp.wrapping_add(11264), v103, a3, a4, splat(v37 as u32));
											v113 = ia1fa8d1e7eb735fa(cx, fp.wrapping_add(11264), v103, a0, a1, v62);
											v115 = bsl_r(v103, ne64(v112, v113), v101);
											v118 = v115;
											break 'b18;
										} else {
											v118 = v101;
											break 'b18;
										}
									}
									v119 = v118;
									v120 = and_r(v70, v119);
									v121 = bsl_r(v120, splat(if false { u32::MAX } else { 0 }), v90);
									v122 = orr_r(v91, v120);
									(v107, v108) = (v122, v121);
									break 'b17;
								} else {
									(v107, v108) = (v91, v90);
									break 'b17;
								}
							}
							v109 = bic_r(v55, v107);
							v110 = any(&v109);
							if v110 {
								v124 = v37.wrapping_add(1u32);
								(v36, v37, v38, v39) = (v109, v124, v108, v107);
								continue 'l3;
							} else {
								(v42, v43) = (v107, v108);
								break 'b9;
							}
						} else {
							(v42, v43) = (v39, v38);
							break 'b9;
						}
					} else {
						(v42, v43) = (v39, v38);
						break 'b9;
					}
				}
				v44 = bic_r(v2, v42);
				v45 = bsl_r(v44, splat(if true { u32::MAX } else { 0 }), v43);
				v34 = v45;
				break 'b4;
			}
		} else {
			v32 = i7c3791c59e752a03(cx, fp.wrapping_add(0), v2, v20, a1, a2, v24, a4);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `wv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic0353306f49f35dc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `po_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic078ef3fd0129d0c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v16: i64;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v3 = k;
		v12 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v16 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = ia91919a441b6e3d4(cx, fp.wrapping_add(19968), v3, a0, v14, v16, a2);
		v19 = i299e36266d815bf7(cx, fp.wrapping_add(19968), v3, a0, v12, v18, 4u32);
		v21 = (((v17.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v23 = ne64(v19, splat64(((v21 as i64)) as u64));
		v24 = v23;
		v25 = and_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			v29 = (((v17.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v32 = bsl_r(v25, ne64(v19, splat64(((v29 as i64)) as u64)), v23);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v23;
			break 'b3;
		}
	}
	'b6: {
		v36 = v35;
		v37 = and_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v41 = (((v17.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v44 = bsl_r(v37, ne64(v19, splat64(((v41 as i64)) as u64)), v35);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v35;
			break 'b6;
		}
	}
	return v47;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic087f906c3459a4d(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v118: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<2>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v144: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(13312);
	i84ff4e8c3e9a77b1(cx, fp.wrapping_add(20480), v6);
	v50 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
				v64 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v56, v62);
				if ((v64 != 0u64)) {
					(((v64.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v56, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v56, ceq_r(v116, R([vdupq_n_u32(0); 2])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v56, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v129 = bic_r(v56, v106);
							if v108 {
								v133 = a2.wrapping_add(((v77.wrapping_mul(v46) as u64)));
								v134 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
								v136 = iec780672dc8ebec8(cx, fp.wrapping_add(28672), v107, v134, v133);
								v139 = v136;
								break 'b25;
							} else {
								v139 = v41;
								break 'b25;
							}
						}
						v141 = (words2(bsl_r(v129, splat(0u32 as u32), splat(v139 as u32)))[first(&v56) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v56, v84, v141);
						if v57 {
							v144 = v77.wrapping_add(1u32);
							if v57 {
								if ((v144 < v44)) {
									v77 = v144;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v56);
		return ;
	} else {
		return ;
	}
}

/// `src_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic134396061343dba(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: i64;
	let mut v30: u32;
	let mut v31: i64;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = i2b0e86c58884f0fd(cx, fp.wrapping_add(13824), v1, v8, a1, a2);
			v25 = v13;
			break 'b3;
		} else {
			v15 = (fp as u64).wrapping_add(7936);
			v16 = (fp as u64).wrapping_add(7424);
			v17 = (fp as u64).wrapping_add(7680);
			v18 = (fp as u64).wrapping_add(10496);
			i26caa9986e9fbc82(cx, fp.wrapping_add(13824), v1, a0, a1, v16, v17);
			v20 = (fp as u64).wrapping_add(30208);
			core::ptr::copy((v20 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = i8e58c4c3c63394b6(cx, fp.wrapping_add(13824), v1, a0, v10, v27, a2);
				v25 = v28;
				break 'b3;
			} else {
				v30 = (((v16 as u64)) as *const u32).read_unaligned();
				v31 = i8c350adb5bcbacc3(cx, fp.wrapping_add(13824), v1, v15, v30, a2);
				v25 = v31;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `ix_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic159582c52ee08dd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(7168), 480);
		v14 = fla((fp as u64).wrapping_add(22528), 216);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			i9a10bee460ee146e(cx, fp.wrapping_add(52736), v1, a0);
			v22 = fla((fp as u64).wrapping_add(68608), 216);
			cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			i1b68d08d2b79bcba(cx, fp.wrapping_add(52736), v1, v15);
			v26 = fla((fp as u64).wrapping_add(68608), 216);
			cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v31 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v32 = lo::<2, 4>(v31);
		v33 = add64(v13, splat64(232u64 as u64));
		v34 = fla((fp as u64).wrapping_add(29440), 248);
		v35 = (l64(a1)[first(&v1) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v18, v38);
		v40 = any(&v39);
		if v40 {
			i16438f8132660893(cx, fp.wrapping_add(52736), v1, a0, a1);
			v43 = fla((fp as u64).wrapping_add(70144), 248);
			cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			i179d596bd248c2d8(cx, fp.wrapping_add(52736), v1, v15, v35);
			v47 = (fp as u64).wrapping_add(70144);
			cpy(at((fp as u64).wrapping_add(29440), iota(0), 248), [(v47 as u64); 8], &v1, 248);
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v51 = ic6d553f23443df54(cx, fp.wrapping_add(52736), v1, v33);
	v55 = lda_u32_o(add64(a1, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	(v57, v58) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v59 = any(&v57);
			if v59 {
				v77 = clt_r(v58, v51);
				v78 = and_r(v57, v77);
				v79 = any(&v78);
				if v79 {
					v83 = bsl_r(v78, mul_r(v58, splat(2u32 as u32)), v58);
					(v57, v58) = (v78, v83);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v61 = fla((fp as u64).wrapping_add(37376), 480);
		v62 = add64(v61, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, v32, |j| (((fp as u64).wrapping_add(37376).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(37376).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v55, |j| (((fp as u64).wrapping_add(37376).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v58, |j| (((fp as u64).wrapping_add(37376).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

